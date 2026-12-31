//! Export vers le format natif `.gtui` de [graph-tui](https://github.com/mixsoulgithub/graph-tui)
//! (document JSON positionné, version 11) : `grit-rs gtui all > graph.gtui` puis
//! `graph-tui graph.gtui`. Les positions viennent du layout en cellules de
//! [`crate::graphviz::layout`] ; les arêtes sont laissées en routage auto
//! (`via` vide), comme après un import `.dot`.

use crate::graphviz::{Box2, layout_capped};
use crate::model::{Graph, GritGraphExt, NodeId, Status, is_date_node};
use std::collections::HashSet;
use std::fmt::Write as _;

/// Label cap for the `.gtui` layout: boxes are sized on the label truncated to
/// this many chars, then long labels are wrapped on several lines (see
/// [`wrap_label`]). Wider than the ASCII view's 42-char cap so long todos stay
/// readable; graph-tui scrolls/zooms anyway.
const GTUI_LABEL_CAP: usize = 60;
/// Max chars per wrapped line (box inner width is `GTUI_LABEL_CAP - 2`).
const GTUI_WRAP_W: usize = 58;
/// Max wrapped lines per box; box height = lines + 2 borders. Rows are spaced
/// by BOX_H + ROW_GAP = 5 cells in the layout, so 3 lines (h = 5) never overlap.
const GTUI_MAX_LINES: usize = 3;

/// Échappement JSON d'une chaîne.
fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out
}

/// Label identique à l'export DOT : `nom (id)` ou `nom (id:alias)` (texte complet,
/// sans troncature : la largeur des boîtes s'adapte via [`layout_capped`]).
fn node_label(g: &Graph, id: NodeId) -> String {
    let n = g.get(id).expect("node présent");
    match &n.alias {
        Some(a) => format!("{} ({}:{})", n.name, n.id, a),
        None => format!("{} ({})", n.name, n.id),
    }
}

/// Word-wrap `s` on lines of at most `GTUI_WRAP_W` chars, at most
/// `GTUI_MAX_LINES` lines; the last line gets a `…` if the label was cut.
fn wrap_label(s: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut cur = String::new();
    for word in s.split(' ') {
        if lines.len() >= GTUI_MAX_LINES {
            break;
        }
        let mut rest: Vec<char> = word.chars().collect();
        while !rest.is_empty() {
            let cur_len = cur.chars().count();
            let sep = usize::from(cur_len > 0);
            let room = GTUI_WRAP_W.saturating_sub(cur_len + sep);
            if room == 0 {
                lines.push(std::mem::take(&mut cur));
                if lines.len() >= GTUI_MAX_LINES {
                    break;
                }
                continue;
            }
            let take = rest.len().min(room);
            if cur_len > 0 {
                cur.push(' ');
            }
            cur.extend(rest.drain(..take));
            if rest.is_empty() {
                break;
            }
            lines.push(std::mem::take(&mut cur));
            if lines.len() >= GTUI_MAX_LINES {
                break;
            }
        }
    }
    if !cur.is_empty() && lines.len() < GTUI_MAX_LINES {
        lines.push(cur);
    }
    finish_truncated(lines, s)
}

/// Append `…` to the last line when the wrapped text does not cover all of `s`.
fn finish_truncated(mut lines: Vec<String>, s: &str) -> Vec<String> {
    let covered: usize = lines.iter().map(|l| l.chars().count() + 1).sum::<usize>();
    if covered <= s.chars().count() && lines.last().is_some_and(|l| !l.ends_with('…')) {
        let last = lines.last_mut().expect("non-empty");
        if last.chars().count() < GTUI_WRAP_W {
            last.push('…');
        } else {
            let mut l: String = last.chars().take(GTUI_WRAP_W - 1).collect();
            l.push('…');
            *last = l;
        }
    }
    lines
}

/// Couleur de remplissage : nœuds date en jaune clair, sinon selon le statut
/// (mêmes couleurs que l'export DOT).
fn node_fill(g: &Graph, id: NodeId) -> Option<&'static str> {
    let _n = g.get(id).expect("node présent");
    if is_date_node(g, id) {
        Some("#ffffe0") // lightyellow
    } else {
        match g.status(id) {
            Status::Completed => Some("#9fd8cb"),
            Status::InProgress => Some("#f5e6a8"),
            Status::Inactive => None,
            // `Status` is `#[non_exhaustive]` in mirt-core 0.6
            _ => None,
        }
    }
}

/// Export `.gtui` de la sous-arborescence enracinée en `root`.
pub fn to_gtui(g: &Graph, root: NodeId) -> String {
    let lay = layout_capped(g, root, GTUI_LABEL_CAP);
    emit(g, &lay.boxes)
}

/// Export `.gtui` de toute la base, en **deux colonnes de racines** :
/// - à gauche (x = 0), les racines **sans date**, empilées de haut en bas ;
/// - à droite, les racines **nœuds date**, la plus récente en haut — soit
///   l'ordre chronologique en partant du bas vers le haut.
///
/// Chaque nœud n'est placé qu'une fois ; les arêtes inter-arbres sont
/// référencées par id de boîte et routées automatiquement.
pub fn to_gtui_full(g: &Graph) -> String {
    let mut plain: Vec<NodeId> = Vec::new();
    let mut dates: Vec<NodeId> = Vec::new();
    for id in g.all_ids() {
        let Some(_n) = g.get(id) else { continue };
        if !g.parents(id).is_empty() {
            continue;
        }
        if is_date_node(g, id) {
            dates.push(id);
        } else {
            plain.push(id);
        }
    }
    plain.sort_unstable();
    dates.sort_unstable(); // noms en YYYY-MM-DD : tri lexicographique = chrono

    let mut boxes: Vec<Box2> = Vec::new();
    let mut placed: HashSet<NodeId> = HashSet::new();

    // Colonne de gauche : racines sans date, de haut en bas.
    let mut y_off = 0usize;
    let mut left_w = 0usize;
    for r in &plain {
        let lay = layout_capped(g, *r, GTUI_LABEL_CAP);
        let h = lay.boxes.iter().map(|b| b.y + b.h).max().unwrap_or(0);
        left_w = left_w.max(lay.w);
        for b in &lay.boxes {
            if placed.insert(b.id) {
                boxes.push(Box2 {
                    x: b.x,
                    y: b.y + y_off,
                    ..*b
                });
            }
        }
        y_off += h + 3; // marge verticale entre les arbres
    }

    // Colonne de droite : nœuds date, la plus récente en haut (donc ordre
    // chronologique en partant du bas vers le haut).
    let x_off = if plain.is_empty() { 0 } else { left_w + 6 };
    let mut y_off = 0usize;
    for r in dates.iter().rev() {
        let lay = layout_capped(g, *r, GTUI_LABEL_CAP);
        let h = lay.boxes.iter().map(|b| b.y + b.h).max().unwrap_or(0);
        for b in &lay.boxes {
            if placed.insert(b.id) {
                boxes.push(Box2 {
                    x: b.x + x_off,
                    y: b.y + y_off,
                    ..*b
                });
            }
        }
        y_off += h + 3;
    }
    emit(g, &boxes)
}

fn emit(g: &Graph, boxes: &[Box2]) -> String {
    // Par boîte : label complet wrappé, largeur/hauteur ajustées au texte
    // (graph-tui exige widest + 2 <= w et lines + 2 <= h pour une box rounded).
    let texts: Vec<(String, usize, usize)> = boxes
        .iter()
        .map(|b| {
            let lines = wrap_label(&node_label(g, b.id));
            let widest = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0);
            (lines.join("\n"), widest, lines.len())
        })
        .collect();
    let mut out = String::new();
    out.push_str("{\n");
    out.push_str("  \"type\": \"graph-tui\",\n  \"version\": 11,\n");
    out.push_str(&format!(
        "  \"source\": \"grit-rs {}\",\n",
        env!("CARGO_PKG_VERSION")
    ));
    out.push_str("  \"unit\": \"cell\",\n");
    out.push_str(
        "  \"groups\": [{\"id\": \"g0\", \"label\": \"grit\", \"color\": \"#4c8ef8\"}],\n",
    );
    out.push_str("  \"layers\": [{\"name\": \"\", \"order\": 0}],\n");

    // boxes + texts (un texte par boîte, en haut à gauche de la boîte)
    out.push_str("  \"boxes\": [\n");
    for (i, b) in boxes.iter().enumerate() {
        let fill = node_fill(g, b.id);
        let fill_json = match fill {
            Some(c) => format!("\"{c}\""),
            None => "null".to_string(),
        };
        let (_, widest, nlines) = &texts[i];
        let w = b.w.max(widest + 2);
        let h = b.h.max(nlines + 2);
        let _ = writeln!(
            out,
            "    {{\"id\": \"b{id}\", \"at\": [{x}, {y}], \"size\": [{w}, {h}], \"style\": \"rounded\", \"color\": null, \"fill\": {fill_json}, \"layer\": \"\", \"edge\": null, \"terms\": []}}{comma}\n",
            id = b.id,
            x = b.x,
            y = b.y,
            comma = if i + 1 < boxes.len() { "," } else { "" },
        );
    }
    out.push_str("  ],\n");
    out.push_str("  \"texts\": [\n");
    for (i, b) in boxes.iter().enumerate() {
        let (label, _, _) = &texts[i];
        let label = esc(label);
        let _ = writeln!(
            out,
            "    {{\"id\": \"t{id}\", \"text\": \"{label}\", \"at\": [{x}, {y}], \"box\": \"b{id}\", \"color\": null, \"bg\": null, \"align\": \"left\", \"layer\": \"\"}}{comma}\n",
            id = b.id,
            x = b.x + 1,
            y = b.y + 1,
            comma = if i + 1 < boxes.len() { "," } else { "" },
        );
    }
    out.push_str("  ],\n");

    // edges : tous les liens parent -> enfant dont les deux nœuds sont exportés
    let placed: HashSet<NodeId> = boxes.iter().map(|b| b.id).collect();
    let mut edges: Vec<(NodeId, NodeId)> = Vec::new();
    for b in boxes {
        if let Some(_n) = g.get(b.id) {
            for &c in g.children(b.id) {
                if placed.contains(&c) {
                    edges.push((b.id, c));
                }
            }
        }
    }
    edges.sort_unstable();
    out.push_str("  \"edges\": [\n");
    for (i, (from, to)) in edges.iter().enumerate() {
        let _ = writeln!(
            out,
            "    {{\"id\": \"e{i}\", \"from\": \"b{from}\", \"to\": \"b{to}\", \"dir\": \"forward\", \"group\": \"g0\", \"style\": \"solid\", \"color\": null, \"bg\": null, \"via\": [], \"corner\": \"rounded\", \"layer\": \"\", \"from_side\": null, \"to_side\": null, \"head\": null}}{comma}\n",
            comma = if i + 1 < edges.len() { "," } else { "" },
        );
    }
    out.push_str("  ],\n");

    // view : centré sur la bounding box (avec tailles ajustées au texte)
    let (x0, y0, x1, y1) = boxes.iter().zip(texts.iter()).fold(
        (usize::MAX, usize::MAX, 0usize, 0usize),
        |(x0, y0, x1, y1), (b, (_, widest, nlines))| {
            let w = b.w.max(widest + 2);
            let h = b.h.max(nlines + 2);
            (x0.min(b.x), y0.min(b.y), x1.max(b.x + w), y1.max(b.y + h))
        },
    );
    let (cx, cy) = if boxes.is_empty() {
        (0.0, 0.0)
    } else {
        ((x0 + x1) as f64 / 2.0, (y0 + y1) as f64 / 2.0)
    };
    let _ = writeln!(
        out,
        "  \"view\": {{\"center\": [{cx}, {cy}], \"zoom\": 1.0, \"layout\": \"layered\", \"cursor\": null, \"focus\": [], \"node_labels\": false, \"lang\": \"en\", \"layer\": null, \"side\": 2.0, \"cycle\": null, \"orientation\": \"auto\", \"edge_labels\": true}},\n"
    );
    out.push_str("  \"regions\": []\n}\n");
    out
}

#[cfg(test)]
#[allow(clippy::unwrap_used, deprecated)]
mod tests {
    use super::*;
    use crate::model::Node;

    fn sample() -> Graph {
        // idem graphviz::tests::sample
        let mut g = Graph::new();
        for (id, name) in [
            (1, "textbook"),
            (2, "Chapter 1"),
            (3, "Read the chapter"),
            (9, "2020-11-10"),
            (6, "Work on ch. 1"),
            (7, "Call Dad"),
        ] {
            g.add_node(Node::new(id, name));
        }
        g.link(1, 2).unwrap();
        g.link(2, 3).unwrap();
        g.link(9, 6).unwrap();
        g.link(9, 7).unwrap();
        g.link(6, 3).unwrap(); // lien croisé : 3 a deux parents
        g
    }

    #[test]
    fn gtui_document_is_well_formed() {
        let g = sample();
        let doc = to_gtui_full(&g);
        assert!(doc.contains("\"type\": \"graph-tui\""), "{doc}");
        assert!(doc.contains("\"version\": 11"), "{doc}");
        assert!(doc.contains("\"unit\": \"cell\""), "{doc}");
        // chaque nœud a une boîte et un texte
        for id in [1, 2, 3, 6, 7, 9] {
            assert!(doc.contains(&format!("\"id\": \"b{id}\"")), "{doc}");
            assert!(doc.contains(&format!("\"box\": \"b{id}\"")), "{doc}");
        }
        // nœud date en remplissage jaune
        assert!(doc.contains("\"fill\": \"#ffffe0\""), "{doc}");
        // arêtes, y compris le lien croisé 6 -> 3
        assert!(doc.contains("\"from\": \"b9\", \"to\": \"b7\""), "{doc}");
        assert!(doc.contains("\"from\": \"b6\", \"to\": \"b3\""), "{doc}");
        // échappement JSON des labels
        assert!(esc("a\"b\\c\nd").contains("\\\""), "{}", esc("a\"b"));
    }

    #[test]
    fn gtui_subtree_stays_limited_to_root() {
        let g = sample();
        let doc = to_gtui(&g, 1);
        assert!(doc.contains("\"id\": \"b1\""), "{doc}");
        assert!(!doc.contains("\"id\": \"b9\""), "{doc}");
        assert!(doc.contains("\"from\": \"b1\", \"to\": \"b2\""), "{doc}");
    }

    #[test]
    fn wrap_label_fits_box_constraints() {
        // label long : 3 lignes max, chaque ligne <= GTUI_WRAP_W
        let long = format!("{} (1)", "mot long ".repeat(20));
        let lines = wrap_label(&long);
        assert!(lines.len() <= GTUI_MAX_LINES, "{lines:?}");
        assert!(lines.iter().all(|l| l.chars().count() <= GTUI_WRAP_W));
        assert!(lines.last().is_some_and(|l| l.ends_with('…')), "{lines:?}");
        // label court : une seule ligne, non tronquée
        assert_eq!(wrap_label("Call Dad (7)"), vec!["Call Dad (7)".to_string()]);
    }

    #[test]
    fn gtui_long_label_wraps_and_fits() {
        let mut g = Graph::new();
        let long = "acheter du pain de mie et du fromage pour la semaine prochaine".to_string()
            + " et plein d'autres choses encore à rajouter dans cette tâche très longue";
        g.add_node(Node::new(1, long));
        g.add_node(Node::new(2, "child"));
        g.link(1, 2).unwrap();
        let doc = to_gtui_full(&g);
        // le texte du nœud long est wrappé sur plusieurs lignes (\n échappé en JSON)
        assert!(doc.contains("\\n"), "{doc}");
        // contrainte graph-tui (box rounded) : widest + 2 <= w et lines + 2 <= h
        // label = long + " (1)" tronqué à GTUI_LABEL_CAP pour la largeur de boîte
        assert!(
            doc.contains(&format!(
                "\"id\": \"b1\", \"at\": [0, 0], \"size\": [{}, 5]",
                GTUI_LABEL_CAP + 2
            )),
            "{doc}"
        );
    }

    /// Extrait la position `[x, y]` de la boîte `b{id}` dans le document émis.
    fn box_at(doc: &str, id: u64) -> (usize, usize) {
        let pat = format!("\"id\": \"b{id}\", \"at\": [");
        let start = doc
            .find(&pat)
            .unwrap_or_else(|| panic!("boîte b{id} absente"))
            + pat.len();
        let rest = &doc[start..];
        let end = rest.find(']').unwrap();
        let mut it = rest[..end].split(", ");
        let x: usize = it.next().unwrap().parse().unwrap();
        let y: usize = it.next().unwrap().parse().unwrap();
        (x, y)
    }

    #[test]
    fn gtui_full_two_columns_dates_right_chronological_bottom_up() {
        let mut g = Graph::new();
        for (id, name) in [
            (1, "Projet A"),
            (2, "Projet B"),
            (10, "2026-12-10"),
            (11, "2026-12-13"),
            (12, "2026-12-14"),
            (20, "tâche sous la date"),
        ] {
            g.add_node(Node::new(id, name));
        }
        g.link(10, 20).unwrap();
        g.link(1, 20).unwrap(); // lien croisé inter-arbres
        let doc = to_gtui_full(&g);
        let (x1, _) = box_at(&doc, 1);
        let (x2, _) = box_at(&doc, 2);
        let (x10, y10) = box_at(&doc, 10);
        let (x11, y11) = box_at(&doc, 11);
        let (x12, y12) = box_at(&doc, 12);
        // racines sans date à gauche, nœuds date à droite (même colonne)
        assert!(x10 > x1 && x10 > x2, "{doc}");
        assert_eq!(x10, x11);
        assert_eq!(x11, x12);
        // ordre chronologique en partant du bas vers le haut : le plus ancien en bas
        assert!(y10 > y11 && y11 > y12, "{doc}");
        // arête inter-arbres conservée
        assert!(doc.contains("\"from\": \"b1\", \"to\": \"b20\""), "{doc}");
    }
}
