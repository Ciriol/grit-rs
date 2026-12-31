//! Layered digraph rendering of a (sub)multitree, left-to-right like the
//! upstream README's `docs/assets/fig2.png`: root on the left, directed edges
//! flowing right, completed nodes filled. Two outputs:
//!
//! - [`layout`] / [`Layout::to_string`]: pure-Rust ASCII/Unicode rendering on
//!   a char grid (used by the CLI `graph` command and the TUI graph view);
//! - [`to_dot`]: Graphviz DOT export (CLI `dot` command, pipe to
//!   `dot -Tpng -o fig.png` for a pixel-perfect fig2-style image).

use std::collections::{HashMap, HashSet};

use crate::model::{Graph, GritGraphExt, NodeId, Status, is_date_node};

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
/// Default maximum label length for node boxes in the ASCII layout.
pub const MAX_LABEL: usize = 42;

/// Label style for node boxes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LabelStyle {
    /// Full label: `name (id)` or `name (id:alias)`.
    Full,
    /// Compact label: just `(id)` — small boxes, whole-DB view stays readable.
    IdsOnly,
}

/// Computes a left-to-right layered layout of the sub-DAG rooted at `root`.
/// Layers = longest-path depth from the root; order inside a layer is refined
/// with a few barycenter sweeps to reduce edge crossings.
pub fn layout(g: &Graph, root: NodeId) -> Layout {
    layout_capped(g, root, MAX_LABEL)
}

/// Same as [`layout`], but with compact ID-only labels (`(id)`).
pub fn layout_ids(g: &Graph, root: NodeId) -> Layout {
    layout_styled(g, root, MAX_LABEL, LabelStyle::IdsOnly)
}

/// Same as [`layout`], but labels are truncated to `max_label` chars (the box
/// width follows the truncated label). Used by the `.gtui` export, which wraps
/// long labels on several lines and needs wider boxes than the ASCII view.
pub fn layout_capped(g: &Graph, root: NodeId, max_label: usize) -> Layout {
    layout_styled(g, root, max_label, LabelStyle::Full)
}

/// Same as [`layout_capped`], with an explicit label style.
pub fn layout_styled(g: &Graph, root: NodeId, max_label: usize, style: LabelStyle) -> Layout {
    layout_impl(g, root, max_label, style)
}

/// Computes a layout of the **whole graph** (every root and its subtree), in
/// two columns like [`crate::gtui::to_gtui_full`]:
/// - left column: non-date roots, top to bottom;
/// - right column: date roots, most recent on top.
///
/// Each node is placed only once; cross-tree edges are preserved.
pub fn layout_full(g: &Graph) -> Layout {
    layout_full_styled(g, MAX_LABEL, LabelStyle::Full)
}

/// Same as [`layout_full`], but with compact ID-only labels (`(id)`).
pub fn layout_full_ids(g: &Graph) -> Layout {
    layout_full_styled(g, MAX_LABEL, LabelStyle::IdsOnly)
}

/// Same as [`layout_full`], with explicit label cap and style.
pub fn layout_full_styled(g: &Graph, max_label: usize, style: LabelStyle) -> Layout {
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
    dates.sort_unstable(); // YYYY-MM-DD names: lexicographic = chronological

    // First pass: compute each root's sub-layout and stack them to find the
    // total dimensions and each node's final position.
    struct Placed {
        layout: Layout,
        x_off: usize,
        y_off: usize,
    }
    let mut sub_layouts: Vec<Placed> = Vec::new();
    let mut placed: HashSet<NodeId> = HashSet::new();
    let mut total_w = 0usize;
    let mut total_h = 0usize;

    // Left column: non-date roots, top to bottom.
    let mut y_off = 0usize;
    let mut left_w = 0usize;
    for r in &plain {
        let lay = layout_impl(g, *r, max_label, style);
        let h = lay.boxes.iter().map(|b| b.y + b.h).max().unwrap_or(0);
        left_w = left_w.max(lay.w);
        // Only keep boxes for nodes not already placed (dedup across trees).
        let keep: Vec<Box2> = lay
            .boxes
            .iter()
            .filter(|b| !placed.contains(&b.id))
            .copied()
            .collect();
        for b in &keep {
            placed.insert(b.id);
        }
        sub_layouts.push(Placed {
            layout: lay,
            x_off: 0,
            y_off,
        });
        y_off += h + 3;
    }
    total_w = total_w.max(left_w);
    total_h = total_h.max(y_off);

    // Right column: date roots, most recent on top (chronological bottom-up).
    let x_off = if plain.is_empty() {
        0
    } else {
        left_w + COL_GAP
    };
    let mut y_off = 0usize;
    for r in dates.iter().rev() {
        let lay = layout_impl(g, *r, max_label, style);
        let h = lay.boxes.iter().map(|b| b.y + b.h).max().unwrap_or(0);
        let w = lay.w;
        let keep: Vec<Box2> = lay
            .boxes
            .iter()
            .filter(|b| !placed.contains(&b.id))
            .copied()
            .collect();
        for b in &keep {
            placed.insert(b.id);
        }
        sub_layouts.push(Placed {
            layout: lay,
            x_off,
            y_off,
        });
        y_off += h + 3;
        total_w = total_w.max(x_off + w);
    }
    total_h = total_h.max(y_off);

    if sub_layouts.is_empty() {
        return Layout {
            w: 1,
            h: 1,
            cells: vec![Cell::empty()],
            boxes: Vec::new(),
        };
    }

    // Second pass: allocate the combined grid and copy cells from each sub-
    // layout (only for nodes that were kept = first occurrence).
    let w = total_w + 2;
    let h = total_h + 1;
    let mut combined = Layout {
        w,
        h,
        cells: vec![Cell::empty(); w * h],
        boxes: Vec::new(),
    };

    // Re-track which nodes were kept per sub-layout (same dedup order).
    let mut placed2: HashSet<NodeId> = HashSet::new();
    for p in &sub_layouts {
        for b in &p.layout.boxes {
            if placed2.insert(b.id) {
                // This box is kept: copy its cells and register the box.
                let nb = Box2 {
                    x: b.x + p.x_off,
                    y: b.y + p.y_off,
                    ..*b
                };
                combined.boxes.push(nb);
                // Copy all cells of this box from the sub-layout.
                for dy in 0..b.h {
                    for dx in 0..b.w {
                        let src = p.layout.at(b.x + dx, b.y + dy);
                        let dst = combined.at_mut(b.x + dx + p.x_off, b.y + dy + p.y_off);
                        *dst = src.clone();
                    }
                }
            }
        }
        // Also copy edge cells (non-box cells with masks/arrows) that belong
        // to this sub-layout's intra-tree edges. We copy any cell that has a
        // mask or arrow and is not part of an already-copied box.
        for y in 0..p.layout.h {
            for x in 0..p.layout.w {
                let src = p.layout.at(x, y);
                if src.mask == 0 && !src.arrow && src.text == ' ' {
                    continue;
                }
                // Skip cells already covered by a kept box (copied above).
                let gx = x + p.x_off;
                let gy = y + p.y_off;
                if gx >= combined.w || gy >= combined.h {
                    continue;
                }
                let dst = combined.at_mut(gx, gy);
                // Only copy if the destination is still empty (don't overwrite
                // box cells from earlier sub-layouts).
                if dst.mask == 0 && !dst.arrow && dst.text == ' ' && dst.node.is_none() {
                    *dst = src.clone();
                }
            }
        }
    }

    // Third pass: draw cross-tree edges (edges where parent and child are in
    // different sub-layouts). These weren't drawn by any layout_impl call.
    let box_of: HashMap<NodeId, Box2> = combined.boxes.iter().map(|b| (b.id, *b)).collect();
    let boxes_snapshot = combined.boxes.clone();
    for b in &boxes_snapshot {
        let Some(_node) = g.get(b.id) else { continue };
        for &c in g.children(b.id) {
            let Some(cb) = box_of.get(&c).copied() else {
                continue;
            };
            // Skip if this edge was already drawn intra-tree (both boxes are
            // close: same column region). We detect cross-tree edges by
            // checking if the child's box was already connected — simpler:
            // just draw all edges; intra-tree ones will overlay harmlessly.
            // Actually, to avoid double-drawing artifacts, only draw edges
            // where the child is in a different column block.
            // Heuristic: if |b.x - cb.x| > COL_GAP * 2, it's cross-tree.
            // But this is fragile. Better: draw all edges and let masks OR.
            let (x1, y1) = (b.x + b.w - 1, b.cy());
            let (x2, y2) = (cb.x, cb.cy());
            // Skip if child is to the left (backward edge) — shouldn't happen
            // in a DAG layout but guard anyway.
            if x2 <= x1 {
                continue;
            }
            let mid = (x1 + x2) / 2;
            for x in x1..=mid {
                combined.add_mask(x, y1, LEFT | RIGHT);
            }
            let (ya, yb) = (y1.min(y2), y1.max(y2));
            for y in ya..=yb {
                combined.add_mask(mid, y, UP | DOWN);
            }
            for x in mid..=x2 {
                combined.add_mask(x, y2, LEFT | RIGHT);
            }
            let cell = combined.at_mut(x2, y2);
            cell.mask |= RIGHT;
            cell.arrow = true;
        }
    }

    // Re-assign corners last so they stay rounded.
    for b in &boxes_snapshot {
        if b.x < combined.w && b.y < combined.h {
            combined.at_mut(b.x, b.y).mask = TL;
        }
        if b.x + b.w - 1 < combined.w && b.y < combined.h {
            combined.at_mut(b.x + b.w - 1, b.y).mask = TR;
        }
        if b.x < combined.w && b.y + b.h - 1 < combined.h {
            combined.at_mut(b.x, b.y + b.h - 1).mask = BL;
        }
        if b.x + b.w - 1 < combined.w && b.y + b.h - 1 < combined.h {
            combined.at_mut(b.x + b.w - 1, b.y + b.h - 1).mask = BR;
        }
    }

    combined
}

/// Internal implementation of the layered layout, parameterized by label style.
fn layout_impl(g: &Graph, root: NodeId, max_label: usize, style: LabelStyle) -> Layout {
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
            .map(|_| g.parents(n).iter().filter(|p| sub.contains(p)).count())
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
        if let Some(_node) = g.get(n) {
            for &c in g.children(n) {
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
            .map(|_| {
                g.parents(n)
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
                        .map(|_| {
                            g.parents(n)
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
                        .map(|_| {
                            g.children(n)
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
        let mut s = match style {
            LabelStyle::Full => match &node.alias {
                Some(a) => format!("{} ({}:{})", node.name, node.id, a),
                None => format!("{} ({})", node.name, node.id),
            },
            LabelStyle::IdsOnly => format!("({})", node.id),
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
        let Some(_node) = g.get(b.id) else { continue };
        for &c in g.children(b.id) {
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
        let (shape, fill) = if is_date_node(g, *id) {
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
        let style = if st == Status::Completed || is_date_node(g, *id) {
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
        let Some(_n) = g.get(*id) else { continue };
        for &c in g.children(*id) {
            if sub.contains(&c) {
                out.push_str(&format!("  \"{id}\" -> \"{c}\";\n"));
            }
        }
    }
    out.push_str("}\n");
    out
}

#[cfg(test)]
#[allow(clippy::unwrap_used, deprecated)]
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

    #[test]
    fn layout_ids_only_uses_compact_labels() {
        let g = sample();
        let lay = layout_ids(&g, 1);
        let s = lay.render();
        // ID-only labels: just `(id)`, no node names
        assert!(s.contains("(1)"), "{s}");
        assert!(s.contains("(2)"), "{s}");
        assert!(!s.contains("textbook"), "{s}");
        assert!(!s.contains("Chapter 1"), "{s}");
        // boxes are narrower than full-label boxes
        let full = layout(&g, 1);
        let id_box = lay.boxes.iter().find(|b| b.id == 1).unwrap();
        let full_box = full.boxes.iter().find(|b| b.id == 1).unwrap();
        assert!(id_box.w < full_box.w, "id box should be narrower");
    }

    #[test]
    fn layout_full_covers_all_roots() {
        let g = sample();
        let lay = layout_full(&g);
        let s = lay.render();
        // Both roots (1=textbook, 9=date) and their descendants are present
        for id in [1, 2, 3, 4, 5, 6, 7, 9] {
            assert!(
                lay.boxes.iter().any(|b| b.id == id),
                "node {id} missing from layout_full"
            );
        }
        // Cross-link 6->3 is preserved (arrow present)
        assert!(s.contains('▶'), "{s}");
        // Date root (9) is in the right column (x > plain root's x)
        let b1 = lay.boxes.iter().find(|b| b.id == 1).unwrap();
        let b9 = lay.boxes.iter().find(|b| b.id == 9).unwrap();
        assert!(b9.x > b1.x, "date root should be in right column");
    }

    #[test]
    fn layout_full_ids_combines_both() {
        let g = sample();
        let lay = layout_full_ids(&g);
        let s = lay.render();
        // All nodes present with ID-only labels
        for id in [1, 2, 3, 4, 5, 6, 7, 9] {
            assert!(lay.boxes.iter().any(|b| b.id == id), "node {id} missing");
            assert!(s.contains(&format!("({id})")), "label ({id}) missing: {s}");
        }
        // No full names
        assert!(!s.contains("textbook"), "{s}");
        assert!(!s.contains("2020-11-10"), "{s}");
    }

    #[test]
    fn layout_full_dedup_shared_nodes() {
        let g = sample();
        // Node 3 has two parents (2 and 6) — it should appear only once
        let lay = layout_full(&g);
        let count = lay.boxes.iter().filter(|b| b.id == 3).count();
        assert_eq!(count, 1, "node 3 should appear exactly once");
        // Same for node 5 (parents 4 and 6)
        let count5 = lay.boxes.iter().filter(|b| b.id == 5).count();
        assert_eq!(count5, 1, "node 5 should appear exactly once");
    }
}
