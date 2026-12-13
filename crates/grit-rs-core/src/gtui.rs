//! Export vers le format natif `.gtui` de [graph-tui](https://github.com/mixsoulgithub/graph-tui)
//! (document JSON positionné, version 11) : `grit-rs gtui all > graph.gtui` puis
//! `graph-tui graph.gtui`. Les positions viennent du layout en cellules de
//! [`crate::graphviz::layout`] ; les arêtes sont laissées en routage auto
//! (`via` vide), comme après un import `.dot`.

use crate::graphviz::{Box2, Layout, layout};
use crate::model::{Graph, NodeId, Status};
use std::collections::HashSet;
use std::fmt::Write as _;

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

/// Label identique à l'export DOT : `nom (id)` ou `nom (id:alias)`.
fn node_label(g: &Graph, id: NodeId) -> String {
    let n = g.get(id).expect("node présent");
    match &n.alias {
        Some(a) => format!("{} ({}:{})", n.name, n.id, a),
        None => format!("{} ({})", n.name, n.id),
    }
}

/// Couleur de remplissage : nœuds date en jaune clair, sinon selon le statut
/// (mêmes couleurs que l'export DOT).
fn node_fill(g: &Graph, id: NodeId) -> Option<&'static str> {
    let n = g.get(id).expect("node présent");
    if n.is_date_node() {
        Some("#ffffe0") // lightyellow
    } else {
        match g.status(id) {
            Status::Completed => Some("#9fd8cb"),
            Status::InProgress => Some("#f5e6a8"),
            Status::Inactive => None,
        }
    }
}

/// Export `.gtui` de la sous-arborescence enracinée en `root`.
pub fn to_gtui(g: &Graph, root: NodeId) -> String {
    let lay = layout(g, root);
    let boxes: Vec<(Box2, usize)> = lay.boxes.iter().map(|b| (*b, 0)).collect();
    emit(g, &boxes)
}

/// Export `.gtui` de toute la base : un layout par racine, empilés verticalement
/// (chaque nœud n'est placé qu'une fois, les arêtes inter-arbres sont
/// référencées par id de boîte et routées automatiquement).
pub fn to_gtui_full(g: &Graph) -> String {
    let mut placed: HashSet<NodeId> = HashSet::new();
    let mut boxes: Vec<(Box2, usize)> = Vec::new();
    let mut roots: Vec<NodeId> = g
        .all_ids()
        .into_iter()
        .filter(|&id| g.get(id).map(|n| n.parents.is_empty()).unwrap_or(false))
        .collect();
    roots.sort_unstable();
    let mut y_off = 0usize;
    for r in roots {
        let lay: Layout = layout(g, r);
        let h = lay.boxes.iter().map(|b| b.y + b.h).max().unwrap_or(0);
        for b in &lay.boxes {
            if placed.insert(b.id) {
                boxes.push((*b, y_off));
            }
        }
        y_off += h + 3; // marge verticale entre les arbres
    }
    emit(g, &boxes)
}

fn emit(g: &Graph, boxes: &[(Box2, usize)]) -> String {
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

    // boxes + texts (un texte par boîte, centré verticalement, comme le layout ASCII)
    out.push_str("  \"boxes\": [\n");
    for (i, (b, y_off)) in boxes.iter().enumerate() {
        let fill = node_fill(g, b.id);
        let fill_json = match fill {
            Some(c) => format!("\"{c}\""),
            None => "null".to_string(),
        };
        let _ = writeln!(
            out,
            "    {{\"id\": \"b{id}\", \"at\": [{x}, {y}], \"size\": [{w}, {h}], \"style\": \"rounded\", \"color\": null, \"fill\": {fill_json}, \"layer\": \"\", \"edge\": null, \"terms\": []}}{comma}\n",
            id = b.id,
            x = b.x,
            y = b.y + y_off,
            w = b.w,
            h = b.h,
            comma = if i + 1 < boxes.len() { "," } else { "" },
        );
    }
    out.push_str("  ],\n");
    out.push_str("  \"texts\": [\n");
    for (i, (b, y_off)) in boxes.iter().enumerate() {
        let label = esc(&node_label(g, b.id));
        let _ = writeln!(
            out,
            "    {{\"id\": \"t{id}\", \"text\": \"{label}\", \"at\": [{x}, {y}], \"box\": \"b{id}\", \"color\": null, \"bg\": null, \"align\": \"left\", \"layer\": \"\"}}{comma}\n",
            id = b.id,
            x = b.x + 1,
            y = b.y + y_off + b.h / 2,
            comma = if i + 1 < boxes.len() { "," } else { "" },
        );
    }
    out.push_str("  ],\n");

    // edges : tous les liens parent -> enfant dont les deux nœuds sont exportés
    let placed: HashSet<NodeId> = boxes.iter().map(|(b, _)| b.id).collect();
    let mut edges: Vec<(NodeId, NodeId)> = Vec::new();
    for (b, _) in boxes {
        if let Some(n) = g.get(b.id) {
            for &c in &n.children {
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

    // view : centré sur la bounding box
    let (x0, y0, x1, y1) = boxes.iter().fold(
        (usize::MAX, usize::MAX, 0usize, 0usize),
        |(x0, y0, x1, y1), (b, y_off)| {
            (
                x0.min(b.x),
                y0.min(b.y + y_off),
                x1.max(b.x + b.w),
                y1.max(b.y + y_off + b.h),
            )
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
#[allow(clippy::unwrap_used)]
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
}
