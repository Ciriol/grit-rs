//! Tree domain: visible rows, selection, expansion and armed actions.

use super::*;

impl Tui {
    /// Recompute the visible tree rows.
    pub fn rebuild_rows(&mut self) {
        let mut rows = Vec::new();
        // issue #62 : rôle-tagged date parents per node (extended ⇄ badge).
        let date_roles = self.app.date_roles_map().unwrap_or_default();
        let filter = self.filter.clone();
        // When filtering, show matching nodes plus their ancestors.
        let visible: Option<HashSet<NodeId>> = filter.as_ref().map(|f| {
            let f = f.to_lowercase();
            let mut set: HashSet<NodeId> = self
                .graph
                .nodes()
                .iter()
                .filter(|(_, n)| n.name.to_lowercase().contains(&f))
                .map(|(id, _)| *id)
                .collect();
            for id in set.clone() {
                set.extend(self.graph.ancestor_ids(id));
            }
            set
        });

        struct WalkCtx<'a> {
            g: &'a Graph,
            rows: &'a mut Vec<Row>,
            collapsed: &'a HashSet<NodeId>,
            visible: &'a Option<HashSet<NodeId>>,
            hide_completed: bool,
            roles: &'a HashMap<NodeId, Vec<(String, LinkRole)>>,
        }

        fn walk(c: &mut WalkCtx, id: NodeId, depth: usize, guides: &mut Vec<bool>) {
            let g = c.g;
            let Some(_n) = g.get(id) else { return };
            if let Some(v) = c.visible
                && !v.contains(&id)
            {
                return;
            }
            if c.hide_completed && depth > 0 && g.status(id) == Status::Completed {
                return;
            }
            let is_last = guides.last().copied().unwrap_or(true);
            c.rows.push(Row {
                id,
                depth,
                guides: guides.clone(),
                is_last,
                has_children: !g.children(id).is_empty(),
                multi_parent: g.parents(id).len() > 1,
                date_roles: c.roles.get(&id).cloned().unwrap_or_default(),
            });
            if !g.children(id).is_empty() && (c.visible.is_some() || !c.collapsed.contains(&id)) {
                for (i, &ch) in g.children(id).iter().enumerate() {
                    guides.push(i < g.children(id).len() - 1);
                    walk(c, ch, depth + 1, guides);
                    guides.pop();
                }
            }
        }

        let mut guides = Vec::new();
        if self.graph.get(self.view_id).is_some() {
            let mut ctx = WalkCtx {
                g: &self.graph,
                rows: &mut rows,
                collapsed: &self.collapsed,
                visible: &visible,
                hide_completed: self.hide_completed,
                roles: &date_roles,
            };
            walk(&mut ctx, self.view_id, 0, &mut guides);
        }
        if rows.is_empty() {
            // mock/empty view: single row for the view root
            if let Some(n) = self.graph.get(self.view_id) {
                rows.push(Row {
                    id: n.id,
                    depth: 0,
                    guides: vec![],
                    is_last: true,
                    has_children: false,
                    multi_parent: false,
                    date_roles: Vec::new(),
                });
            }
        }
        let undated = self.undated_roots.clone();
        if visible.is_none() && !undated.is_empty() {
            // separator row (id -1, not a real node), then each undated root
            rows.push(Row {
                id: -1,
                depth: 0,
                guides: vec![],
                is_last: true,
                has_children: false,
                multi_parent: false,
                date_roles: Vec::new(),
            });
            self.undated_marker = Some(rows.len() - 1);
            for rid in undated {
                if self.graph.get(rid).is_some() {
                    let mut ctx = WalkCtx {
                        g: &self.graph,
                        rows: &mut rows,
                        collapsed: &self.collapsed,
                        visible: &visible,
                        hide_completed: self.hide_completed,
                        roles: &date_roles,
                    };
                    walk(&mut ctx, rid, 0, &mut Vec::new());
                }
            }
        } else {
            self.undated_marker = None;
        }
        self.rows = rows;
        if self.selected >= self.rows.len() {
            self.selected = self.rows.len().saturating_sub(1);
        }
        if self.rows.is_empty() {
            self.selected = 0;
        }
    }

    /// Move the selection by `d` rows.
    pub fn move_sel(&mut self, delta: isize) {
        let len = self.rows.len();
        if len == 0 {
            return;
        }
        let cur = self.selected as isize;
        let next = (cur + delta).clamp(0, len as isize - 1) as usize;
        self.selected = next;
    }

    /// Check/uncheck the selected node.
    pub fn toggle_check(&mut self) {
        let Some(id) = self.selected_id() else { return };
        if id == 0 {
            // mock date row of an empty view: nothing to check
            self.info(t!("tui-select-task-not-date"));
            return;
        }
        let status = self.graph.status(id);
        let sel = id.to_string();
        let r = if status == Status::Completed {
            self.app.uncheck(&sel)
        } else {
            self.app.check(&sel)
        };
        match r {
            Ok(()) => {
                self.info(if status == Status::Completed {
                    t!("tui-unchecked", "id" => id)
                } else {
                    t!("tui-checked", "id" => id)
                });
                self.reload();
            }
            Err(e) => self.error(Self::err_text(&e)),
        }
    }

    /// Fold/unfold the selected node.
    pub fn toggle_expand(&mut self) {
        let Some(row) = self.rows.get(self.selected).cloned() else {
            return;
        };
        if !row.has_children {
            return;
        }
        if self.collapsed.remove(&row.id) {
            self.info(t!("tui-collapsed", "id" => row.id));
        } else {
            self.collapsed.insert(row.id);
            self.info(t!("tui-expanded", "id" => row.id));
        }
        self.rebuild_rows();
    }

    /// Collapse the selected node.
    pub fn collapse(&mut self) {
        let Some(row) = self.rows.get(self.selected).cloned() else {
            return;
        };
        if row.has_children && !self.collapsed.contains(&row.id) {
            self.collapsed.insert(row.id);
            self.rebuild_rows();
        } else if row.depth > 0 {
            // move to parent row
            for (i, r) in self.rows.iter().enumerate() {
                if i < self.selected && r.depth == row.depth - 1 {
                    self.selected = i;
                    break;
                }
            }
        }
    }

    /// Arm a link/unlink/move action.
    pub fn arm(&mut self, armed: Armed) {
        self.armed = Some(armed);
        let msg = match armed {
            Armed::Link(id) => t!("tui-armed-link", "id" => id),
            Armed::Unlink(id) => t!("tui-armed-unlink", "id" => id),
            Armed::Move { node, origin } => t!(
                "tui-armed-move",
                "node" => node,
                "origin" => origin
                    .map(|o| format!("({o})"))
                    .unwrap_or_else(|| t!("tui-origin-root"))
            ),
        };
        self.info(msg);
    }

    /// Apply the armed action to the selection.
    pub fn perform_armed(&mut self) {
        let Some(armed) = self.armed.take() else {
            return;
        };
        let Some(target) = self.selected_id() else {
            return;
        };
        // a mock date row has id 0: use the view selector string instead
        let target_sel = if target == 0 {
            self.view.clone()
        } else {
            target.to_string()
        };
        let r = match armed {
            Armed::Link(origin) => self.app.link(&origin.to_string(), &target_sel),
            Armed::Unlink(origin) => self.app.unlink(&origin.to_string(), &target_sel),
            Armed::Move { node, origin } => match origin {
                Some(o) => self
                    .app
                    .move_node(&node.to_string(), &o.to_string(), &target_sel),
                None => self.app.link(&target_sel, &node.to_string()),
            },
        };
        match r {
            Ok(()) => {
                self.info(t!("tui-done", "armed" => format!("{armed:?}"), "target" => target));
                self.reload();
            }
            Err(e) => self.error(Self::err_text(&e)),
        }
    }

    /// Performs the armed action with a calendar date as the target. The
    /// direction is the only valid one towards a date: the armed node becomes
    /// a *child* of the date node (`link(date, node)` — linking `node -> date`
    /// is always rejected with CannotUnrootDateNode). The date node is
    /// created if it does not exist yet (mock date).
    pub fn perform_armed_on_date(&mut self, date: &str) {
        let Some(armed) = self.armed.take() else {
            return;
        };
        let r = match armed {
            Armed::Link(node) => self.app.link(date, &node.to_string()),
            Armed::Unlink(node) => self.app.unlink(date, &node.to_string()),
            Armed::Move { node, origin } => match origin {
                Some(o) => self.app.move_node(&node.to_string(), &o.to_string(), date),
                None => self.app.link(date, &node.to_string()),
            },
        };
        match r {
            Ok(()) => {
                self.info(t!("tui-done", "armed" => format!("{armed:?}"), "target" => date));
                self.reload();
            }
            Err(e) => self.error(Self::err_text(&e)),
        }
    }

    /// Performs the armed action with a node target selector, using the tree
    /// direction (the armed node is the parent: `link(armed, target)`).
    pub fn perform_armed_on_target(&mut self, target_sel: &str) {
        let Some(armed) = self.armed.take() else {
            return;
        };
        let r = match armed {
            Armed::Link(origin) => self.app.link(&origin.to_string(), target_sel),
            Armed::Unlink(origin) => self.app.unlink(&origin.to_string(), target_sel),
            Armed::Move { node, origin } => match origin {
                Some(o) => self
                    .app
                    .move_node(&node.to_string(), &o.to_string(), target_sel),
                None => self.app.link(target_sel, &node.to_string()),
            },
        };
        match r {
            Ok(()) => {
                self.info(t!("tui-done", "armed" => format!("{armed:?}"), "target" => target_sel));
                self.reload();
            }
            Err(e) => self.error(Self::err_text(&e)),
        }
    }
}
