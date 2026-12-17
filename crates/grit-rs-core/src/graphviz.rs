//! Layered digraph rendering of a (sub)multitree, left-to-right like the
//! upstream README's `docs/assets/fig2.png`: root on the left, directed edges
//! flowing right, completed nodes filled. Two outputs:
//!
//! - [`layout`] / [`Layout::to_string`]: pure-Rust ASCII/Unicode rendering on
//!   a char grid (used by the CLI `graph` command and the TUI graph view);
//! - [`to_dot`]: Graphviz DOT export (CLI `dot` command, pipe to
//!   `dot -Tpng -o fig.png` for a pixel-perfect fig2-style image).

use std::collections::{HashMap, HashSet};

use crate::model::{Graph, NodeId, Status};

/// Cell mask bit: up connector.
pub const UP: u8 = 1;
/// Cell mask bit: down connector.
pub const DOWN: u8 = 2;
/// Cell mask bit: left connector.
pub const LEFT: u8 = 4;
/// Cell mask bit: right connector.
pub const RIGHT: u8 = 8;

#[derive(Debug, Clone)]
/// One terminal cell of the ASCII layout.
pub struct Cell {
    /// ? (see source).
    pub mask: u8,
    /// ? (see source).
    pub text: char,
    /// ? (see source).
    pub node: Option<NodeId>,
    /// ? (see source).
    pub border: bool,
    /// ? (see source).
    pub arrow: bool,
}

impl Cell {
    fn empty() -> Self {
        Cell {
            mask: 0,
            text: ' ',
            node: None,
            border: false,
            arrow: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// A node box in the cell grid.
pub struct Box2 {
    /// ? (see source).
    pub id: NodeId,
    /// ? (see source).
    pub x: usize,
    /// ? (see source).
    pub y: usize,
    /// ? (see source).
    pub w: usize,
    /// ? (see source).
    pub h: usize,
}

impl Box2 {
    /// Horizontal center of the box.
    pub fn cx(&self) -> usize {
        self.x + self.w / 2
    }
    /// Vertical center of the box.
    pub fn cy(&self) -> usize {
        self.y + self.h / 2
    }
}

#[derive(Debug, Clone)]
/// Rendered cell grid of a sub-DAG.
pub struct Layout {
    /// ? (see source).
    pub w: usize,
    /// ? (see source).
    pub h: usize,
    /// ? (see source).
    pub cells: Vec<Cell>, // row-major
    /// ? (see source).
    pub boxes: Vec<Box2>,
}

impl Layout {
    /// Cell at (x, y).
    pub fn at(&self, x: usize, y: usize) -> &Cell {
        &self.cells[y * self.w + x]
    }

    fn at_mut(&mut self, x: usize, y: usize) -> &mut Cell {
        &mut self.cells[y * self.w + x]
    }

    fn add_mask(&mut self, x: usize, y: usize, m: u8) {
        if x < self.w && y < self.h {
            self.at_mut(x, y).mask |= m;
        }
    }

    /// Plain-text rendering of the grid.
    pub fn render(&self) -> String {
        let mut out = String::new();
        for y in 0..self.h {
            for x in 0..self.w {
                let c = self.at(x, y);
                if c.text != ' ' {
                    out.push(c.text);
                } else if c.arrow {
                    out.push('▶');
                } else {
                    out.push(mask_char(c.mask));
                }
            }
            out.push('\n');
        }
        out
    }
}

const VERT: u8 = UP | DOWN;
const HORIZ: u8 = LEFT | RIGHT;
const TL: u8 = DOWN | RIGHT;
const TR: u8 = DOWN | LEFT;
const BL: u8 = UP | RIGHT;
const BR: u8 = UP | LEFT;
const TEE_R: u8 = UP | DOWN | RIGHT;
const TEE_L: u8 = UP | DOWN | LEFT;
const TEE_D: u8 = LEFT | RIGHT | DOWN;
const TEE_U: u8 = LEFT | RIGHT | UP;

/// Maps a 4-bit direction mask to a box-drawing char. Exact corners are
/// rounded (╭╮╰╯) to echo the upstream figure's rounded boxes.
pub fn mask_char(m: u8) -> char {
    match m {
        0 => ' ',
        VERT => '│',
        HORIZ => '─',
        TL => '╭',
        TR => '╮',
        BL => '╰',
        BR => '╯',
        TEE_R => '├',
        TEE_L => '┤',
        TEE_D => '┬',
        TEE_U => '┴',
        _ => '┼',
    }
}

const BOX_H: usize = 3;
const ROW_GAP: usize = 2;
const COL_GAP: usize = 6;
const MAX_LABEL: usize = 42;

/// Computes a left-to-right layered layout of the sub-DAG rooted at `root`.
/// Layers = longest-path depth from the root; order inside a layer is refined
/// with a few barycenter sweeps to reduce edge crossings.
pub fn layout(g: &Graph, root: NodeId) -> Layout {
    layout_capped(g, root, MAX_LABEL)
}

/// Same as [`layout`], but labels are truncated to `max_label` chars (the box
/// width follows the truncated label). Used by the `.gtui` export, which wraps
/// long labels on several lines and needs wider boxes than the ASCII view.
pub fn layout_capped(g: &Graph, root: NodeId, max_label: usize) -> Layout {
    // subgraph = root + descendants
    let mut sub: HashSet<NodeId> = HashSet::from([root]);
    sub.extend(g.descendant_ids(root));
    let sub_nodes: Vec<NodeId> = {
        let mut v: Vec<NodeId> = sub.iter().copied().collect();
        v.sort_unstable();
        v
    };

    // topological order (Kahn) over the subgraph
    let mut indeg: HashMap<NodeId, usize> = HashMap::new();
    for &n in &sub_nodes {
        let d = g
            .get(n)
            .map(|x| x.parents.iter().filter(|p| sub.contains(p)).count())
            .unwrap_or(0);
        indeg.insert(n, d);
    }
    let mut queue: Vec<NodeId> = sub_nodes
        .iter()
        .copied()
        .filter(|n| indeg[n] == 0)
        .collect();
    let mut topo: Vec<NodeId> = Vec::new();
    while let Some(n) = queue.pop() {
        topo.push(n);
        if let Some(node) = g.get(n) {
            for &c in &node.children {
                if sub.contains(&c) {
                    let e = indeg.get_mut(&c).expect("child counted in indeg");
                    *e -= 1;
                    if *e == 0 {
                        queue.push(c);
                    }
                }
            }
        }
    }

    // layer = longest path from root
    let mut layer: HashMap<NodeId, usize> = HashMap::new();
    layer.insert(root, 0);
    for &n in &topo {
        if n == root {
            continue;
        }
        let l = g
            .get(n)
            .map(|x| {
                x.parents
                    .iter()
                    .filter(|p| sub.contains(p))
                    .map(|p| layer.get(p).copied().unwrap_or(0) + 1)
                    .max()
                    .unwrap_or(0)
            })
            .unwrap_or(0);
        layer.insert(n, l);
    }
    let n_layers = layer.values().max().copied().unwrap_or(0) + 1;
    let mut layers: Vec<Vec<NodeId>> = vec![Vec::new(); n_layers];
    for (&n, &l) in &layer {
        layers[l].push(n);
    }
    for l in layers.iter_mut() {
        l.sort_unstable();
    }

    // barycenter ordering sweeps (down then up), 3 rounds
    let pos_of = |layers: &[Vec<NodeId>], n: NodeId| -> usize {
        let l = layer[&n];
        layers[l].iter().position(|&x| x == n).unwrap_or(0)
    };
    for _ in 0..3 {
        // down-sweep: order each layer by average parent position
        for l in 1..n_layers {
            let mut keyed: Vec<(f64, NodeId)> = layers[l]
                .iter()
                .map(|&n| {
                    let ps: Vec<usize> = g
                        .get(n)
                        .map(|x| {
                            x.parents
                                .iter()
                                .filter(|p| sub.contains(p))
                                .map(|p| pos_of(&layers, *p))
                                .collect()
                        })
                        .unwrap_or_default();
                    let avg = if ps.is_empty() {
                        pos_of(&layers, n) as f64
                    } else {
                        ps.iter().sum::<usize>() as f64 / ps.len() as f64
                    };
                    (avg, n)
                })
                .collect();
            keyed.sort_by(|a, b| {
                a.0.partial_cmp(&b.0)
                    .expect("layer key is finite f64")
                    .then(a.1.cmp(&b.1))
            });
            layers[l] = keyed.into_iter().map(|(_, n)| n).collect();
        }
        // up-sweep: order each layer by average child position
        for l in (0..n_layers - 1).rev() {
            let mut keyed: Vec<(f64, NodeId)> = layers[l]
                .iter()
                .map(|&n| {
                    let cs: Vec<usize> = g
                        .get(n)
                        .map(|x| {
                            x.children
                                .iter()
                                .filter(|c| sub.contains(c))
                                .map(|c| pos_of(&layers, *c))
                                .collect()
                        })
                        .unwrap_or_default();
                    let avg = if cs.is_empty() {
                        pos_of(&layers, n) as f64
                    } else {
                        cs.iter().sum::<usize>() as f64 / cs.len() as f64
                    };
                    (avg, n)
                })
                .collect();
            keyed.sort_by(|a, b| {
                a.0.partial_cmp(&b.0)
                    .expect("layer key is finite f64")
                    .then(a.1.cmp(&b.1))
            });
            layers[l] = keyed.into_iter().map(|(_, n)| n).collect();
        }
    }

    // box sizes
    let label_of = |n: NodeId| -> String {
        let node = g.get(n).expect("node id comes from the graph");
        let mut s = match &node.alias {
            Some(a) => format!("{} ({}:{})", node.name, node.id, a),
            None => format!("{} ({})", node.name, node.id),
        };
        if s.chars().count() > max_label {
            s = s.chars().take(max_label - 1).collect::<String>() + "…";
        }
        s
    };
    let box_w_of = |n: NodeId| -> usize { label_of(n).chars().count() + 2 };
    let col_w = sub_nodes.iter().map(|&n| box_w_of(n)).max().unwrap_or(10) + COL_GAP;

    // assign boxes: column per layer, row per position in layer
    let mut boxes: Vec<Box2> = Vec::new();
    let mut box_of: HashMap<NodeId, Box2> = HashMap::new();
    for (l, layer_nodes) in layers.iter().enumerate() {
        let x = l * col_w;
        for (i, &n) in layer_nodes.iter().enumerate() {
            let y = i * (BOX_H + ROW_GAP);
            let b = Box2 {
                id: n,
                x,
                y,
                w: box_w_of(n),
                h: BOX_H,
            };
            box_of.insert(n, b);
            boxes.push(b);
        }
    }
    let w = n_layers * col_w + 2;
    let h = layers
        .iter()
        .map(|l| l.len() * (BOX_H + ROW_GAP))
        .max()
        .unwrap_or(BOX_H)
        + 1;

    let mut lay = Layout {
        w,
        h,
        cells: vec![Cell::empty(); w * h],
        boxes,
    };

    // draw node boxes (edges first, corners assigned last so they stay rounded)
    let boxes_snapshot = lay.boxes.clone();
    for b in &boxes_snapshot {
        for x in b.x + 1..b.x + b.w - 1 {
            lay.add_mask(x, b.y, HORIZ);
            lay.add_mask(x, b.y + b.h - 1, HORIZ);
        }
        for y in b.y + 1..b.y + b.h - 1 {
            lay.add_mask(b.x, y, VERT);
            lay.add_mask(b.x + b.w - 1, y, VERT);
        }
        // label on the middle row
        let label = label_of(b.id);
        let start = b.x + 1 + (b.w - 2).saturating_sub(label.chars().count()) / 2;
        for (i, ch) in label.chars().enumerate() {
            let c = lay.at_mut(start + i, b.y + 1);
            c.text = ch;
            c.node = Some(b.id);
        }
        for y in b.y..b.y + b.h {
            for x in b.x..b.x + b.w {
                let c = lay.at_mut(x, y);
                c.node = Some(b.id);
                if x == b.x || x == b.x + b.w - 1 || y == b.y || y == b.y + b.h - 1 {
                    c.border = true;
                }
            }
        }
    }

    // draw edges parent -> child (orthogonal, left-to-right)
    for b in &boxes_snapshot {
        let Some(node) = g.get(b.id) else { continue };
        for &c in &node.children {
            if !sub.contains(&c) {
                continue;
            }
            let Some(cb) = box_of.get(&c).copied() else {
                continue;
            };
            let (x1, y1) = (b.x + b.w - 1, b.cy()); // parent right border
            let (x2, y2) = (cb.x, cb.cy()); // child left border
            let mid = (x1 + x2) / 2;
            // horizontal out of parent
            for x in x1..=mid {
                lay.add_mask(x, y1, LEFT | RIGHT);
            }
            // vertical at mid
            let (ya, yb) = (y1.min(y2), y1.max(y2));
            for y in ya..=yb {
                lay.add_mask(mid, y, UP | DOWN);
            }
            // horizontal into child
            for x in mid..=x2 {
                lay.add_mask(x, y2, LEFT | RIGHT);
            }
            // arrowhead on the child's left border
            let c = lay.at_mut(x2, y2);
            c.mask |= RIGHT;
            c.arrow = true;
        }
    }

    // corners last, assigned (not OR-ed) so they keep their rounded shape
    for b in &boxes_snapshot {
        lay.at_mut(b.x, b.y).mask = TL;
        lay.at_mut(b.x + b.w - 1, b.y).mask = TR;
        lay.at_mut(b.x, b.y + b.h - 1).mask = BL;
        lay.at_mut(b.x + b.w - 1, b.y + b.h - 1).mask = BR;
    }

    lay
}

/// Graphviz DOT export of the sub-DAG rooted at `root` (pipe to
/// `dot -Tpng -o fig.png` for a fig2-style image).
pub fn to_dot(g: &Graph, root: NodeId) -> String {
    let mut sub: HashSet<NodeId> = HashSet::from([root]);
    sub.extend(g.descendant_ids(root));
    let mut ids: Vec<NodeId> = sub.iter().copied().collect();
    ids.sort_unstable();
    dot_with_ids(g, &ids)
}

/// Graphviz DOT export of the whole graph — every root and its subtree
/// (`grit-rs dot all`), e.g. to open the entire database in graph-tui.
pub fn to_dot_full(g: &Graph) -> String {
    let mut ids: Vec<NodeId> = g.all_ids();
    ids.sort_unstable();
    dot_with_ids(g, &ids)
}

fn dot_with_ids(g: &Graph, ids: &[NodeId]) -> String {
    let sub: HashSet<NodeId> = ids.iter().copied().collect();
    let mut out = String::from("digraph grit {\n  rankdir=LR;\n  node [fontname=\"sans\"];\n");
    for id in ids {
        let Some(n) = g.get(*id) else { continue };
        let label = match &n.alias {
            Some(a) => format!("{} ({}:{})", n.name.replace('"', "\\\""), n.id, a),
            None => format!("{} ({})", n.name.replace('"', "\\\""), n.id),
        };
        let st = g.status(*id);
        let (shape, fill) = if n.is_date_node() {
            ("box", "\"lightyellow\"")
        } else {
            (
                "circle",
                match st {
                    Status::Completed => "\"#9fd8cb\"", // like upstream fig2
                    Status::InProgress => "\"#f5e6a8\"",
                    Status::Inactive => "\"white\"",
                    // `Status` is `#[non_exhaustive]` in mirt-core 0.6
                    _ => "\"white\"",
                },
            )
        };
        let style = if st == Status::Completed || n.is_date_node() {
            "filled"
        } else {
            ""
        };
        out.push_str(&format!(
            "  \"{id}\" [label=\"{label}\", shape={shape}, style=\"rounded{sep}{style}\", fillcolor={fill}];\n",
            sep = if style.is_empty() { "" } else { "," },
        ));
    }
    for id in ids {
        let Some(n) = g.get(*id) else { continue };
        for &c in &n.children {
            if sub.contains(&c) {
                out.push_str(&format!("  \"{id}\" -> \"{c}\";\n"));
            }
        }
    }
    out.push_str("}\n");
    out
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::model::Node;

    fn sample() -> Graph {
        // textbook(1) -> ch1(2) -> read(3), ex(4) -> ex1(5); date(9) -> work(6) -> 3,5; date -> 7
        let mut g = Graph::new();
        for (id, name) in [
            (1, "textbook"),
            (2, "Chapter 1"),
            (3, "Read the chapter"),
            (4, "Solve the exercises"),
            (5, "Solve ex. 1"),
            (6, "Work on ch. 1"),
            (7, "Call Dad"),
            (9, "2020-11-10"),
        ] {
            g.add_node(Node::new(id, name));
        }
        g.link(1, 2).unwrap();
        g.link(2, 3).unwrap();
        g.link(2, 4).unwrap();
        g.link(4, 5).unwrap();
        g.link(9, 6).unwrap();
        g.link(9, 7).unwrap();
        g.link(6, 3).unwrap(); // cross-link: 3 has two parents
        g.link(6, 5).unwrap(); // cross-link: 5 has two parents
        g
    }

    #[test]
    fn layout_layers_and_boxes() {
        let g = sample();
        let lay = layout(&g, 1);
        // root box exists, at column 0
        let rb = lay.boxes.iter().find(|b| b.id == 1).unwrap();
        assert_eq!(rb.x, 0);
        // child of root is in a later column
        let cb = lay.boxes.iter().find(|b| b.id == 2).unwrap();
        assert!(cb.x > rb.x);
        // deeper node further right
        let eb = lay.boxes.iter().find(|b| b.id == 5).unwrap();
        assert!(eb.x > cb.x);
        // no overlapping boxes in the same column
        for (i, a) in lay.boxes.iter().enumerate() {
            for b in &lay.boxes[i + 1..] {
                if a.x == b.x {
                    assert!(
                        a.y + a.h <= b.y || b.y + b.h <= a.y,
                        "overlap {:?} {:?}",
                        a,
                        b
                    );
                }
            }
        }
        // rendering contains labels and arrows
        let s = lay.render();
        assert!(s.contains("textbook (1)"), "{s}");
        assert!(s.contains("Solve ex. 1 (5)"), "{s}");
        assert!(s.contains('▶'), "{s}");
    }

    #[test]
    fn layout_multi_parent_visible() {
        let g = sample();
        // graph of the date node: node 3 has parents 2 and 6 -> two incoming edges
        let lay = layout(&g, 9);
        let s = lay.render();
        assert!(s.contains("Read the chapter (3)"), "{s}");
        // two arrowheads into boxes of layer>=1: count ▶ occurrences >= number of edges
        let arrows = s.chars().filter(|&c| c == '▶').count();
        assert!(arrows >= 3, "edges from 9: {s}");
    }

    #[test]
    fn dot_export() {
        let g = sample();
        let dot = to_dot(&g, 1);
        assert!(dot.starts_with("digraph grit {"), "{dot}");
        assert!(dot.contains("rankdir=LR"));
        assert!(dot.contains("\"1\" -> \"2\";"), "{dot}");
        assert!(dot.contains("\"4\" -> \"5\";"), "{dot}");
        // the cross-link 6->3 appears when exporting from the date root
        let dot9 = to_dot(&g, 9);
        assert!(dot9.contains("\"6\" -> \"3\";"), "{dot9}");
        // exporting from the date root gives a box-shaped root node
        let dot9 = to_dot(&g, 9);
        assert!(
            dot9.contains("\"9\" [label=\"2020-11-10 (9)\", shape=box"),
            "{dot9}"
        );
    }

    #[test]
    fn dot_full_exports_every_node_and_link() {
        let g = sample();
        let dot = to_dot_full(&g);
        assert!(dot.starts_with("digraph grit {"), "{dot}");
        // every node of the graph is present, including both roots
        for id in [1, 2, 3, 4, 5, 6, 7, 9] {
            assert!(dot.contains(&format!("\"{id}\" [")), "{dot}");
        }
        // every link is present, including cross-links outside root 1's subtree
        for edge in ["\"1\" -> \"2\";", "\"6\" -> \"3\";", "\"9\" -> \"7\";"] {
            assert!(dot.contains(edge), "{dot}");
        }
        // a subtree export stays limited to the descendants of its root
        let dot1 = to_dot(&g, 1);
        assert!(!dot1.contains("\"9\" ["), "{dot1}");
        assert!(dot1.contains("\"1\" -> \"2\";"), "{dot1}");
    }
}
