//! Graph view domain: layout, display modes and graph selection.

use super::*;

impl Tui {
    /// Computes the graph layout according to the current view options
    /// (`graph_show_all`, `graph_ids_only`, `graph_filter_open`, collapsed).
    fn compute_graph_layout(&self) -> grit_rs_core::graphviz::Layout {
        use grit_rs_core::graphviz::{LabelStyle, layout_full_styled, layout_styled};
        let g = self.graph_view_graph();
        let style = if self.graph_ids_only {
            LabelStyle::IdsOnly
        } else {
            LabelStyle::Full
        };
        if self.graph_show_all {
            layout_full_styled(&g, grit_rs_core::graphviz::MAX_LABEL, style)
        } else {
            layout_styled(
                &g,
                self.graph_root,
                grit_rs_core::graphviz::MAX_LABEL,
                style,
            )
        }
    }

    /// Enters the graph view for the currently selected node (or the view root).
    pub fn enter_graph(&mut self) {
        let root = self.selected_id().unwrap_or(self.view_id);
        if !self.graph_show_all && self.graph.get(root).is_none() {
            self.error(t!("err-node-not-found"));
            return;
        }
        self.graph_root = root;
        self.graph_layout = Some(self.compute_graph_layout());
        self.last_mod = Mod::Graph;
        self.mode = Mode::Graph {
            sel: 0,
            scroll_x: 0,
            scroll_y: 0,
        };
        if self.graph_show_all {
            self.info(t!("tui-graph-view-info-all"));
        } else {
            self.info(t!("tui-graph-view-info", "root" => root));
        }
    }

    /// The mod currently shown as active in the header tabs.
    pub fn active_mod(&self) -> Mod {
        match &self.mode {
            Mode::Graph { .. } => Mod::Graph,
            Mode::Settings { .. } => Mod::Settings,
            Mode::Normal => Mod::Dashboard,
            // transient overlay on top of a mod: keep that mod highlighted
            _ => self.last_mod,
        }
    }

    /// Tab: cycle Dashboard -> Graph -> Settings -> Dashboard.
    pub fn cycle_mod(&mut self) {
        match self.active_mod() {
            Mod::Dashboard => self.enter_graph(),
            Mod::Graph => {
                self.last_mod = Mod::Settings;
                self.mode = Mode::Settings { sel: 0 };
            }
            Mod::Settings => self.mode = Mode::Normal,
        }
    }

    /// Node id selected in the graph mod.
    pub fn graph_selected_id(&self) -> Option<NodeId> {
        match &self.mode {
            Mode::Graph { sel, .. } => self
                .graph_layout
                .as_ref()
                .and_then(|l| l.boxes.get(*sel).map(|b| b.id)),
            _ => None,
        }
    }

    /// Rebuilds the graph layout after a mutation.
    pub fn refresh_graph(&mut self) {
        if self.graph_layout.is_some() {
            self.graph_layout = Some(self.compute_graph_layout());
        }
    }

    /// The graph as shown in the graph view: pruned by the collapsed
    /// subtrees and, when `graph_filter_open` is set, by completed subtrees
    /// (a completed node has all its children completed by backprop).
    /// In sub-DAG mode (`graph_show_all == false`), `graph_root` is always
    /// kept even when completed; in whole-DB mode every completed node is
    /// filtered.
    pub fn graph_view_graph(&self) -> Graph {
        let mut g = self.graph.clone();
        if self.graph_filter_open {
            let done: Vec<NodeId> = g
                .nodes()
                .keys()
                .copied()
                .filter(|&id| {
                    (self.graph_show_all || id != self.graph_root)
                        && self.graph.status(id) == Status::Completed
                })
                .collect();
            // `Graph::nodes` is private in mirt-core 0.6: rebuild via the
            // public `filter` (keeps links whose both endpoints are kept).
            g = self.graph.filter(|n| !done.contains(&n.id));
        }
        for &c in &self.graph_collapsed {
            if let Some(children) = g.nodes().get(&c).map(|n| n.children.clone()) {
                for ch in children {
                    let _ = g.unlink(c, ch);
                }
            }
        }
        g
    }
}
