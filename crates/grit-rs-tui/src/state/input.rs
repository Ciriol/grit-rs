//! Input domain: text input, confirmations, focus and mouse handling.

use grit_rs_core::date::today_or_utc;

use super::*;

fn optional_field(value: &str) -> Option<String> {
    let value = value.trim();
    (!value.is_empty()).then(|| value.to_string())
}

impl Tui {
    /// Start the add-child form with the selected parent. Today is only the
    /// fallback when there is no selectable row; a mock date row remains an
    /// explicit selected parent through the current view selector.
    pub fn start_add_child(&mut self) {
        let parent = match self.selected_id() {
            Some(id) if id > 0 => id.to_string(),
            Some(_) => self.view.clone(),
            None => today_or_utc(),
        };
        self.start_add_child_for_parent(parent, t!("tui-prompt-add-child"));
    }

    /// Start the add-child form with an explicit parent (calendar cursor).
    pub fn start_add_child_for_parent(&mut self, parent: String, prompt: String) {
        self.add_draft = Some(AddDraft {
            parent,
            name: String::new(),
            due: None,
            at: None,
            until: None,
            category: None,
        });
        self.mode = Mode::Input(InputState::new(
            prompt,
            String::new(),
            InputAction::AddChild,
        ));
    }

    fn cancel_add(&mut self) {
        self.add_draft = None;
        self.mode = Mode::Normal;
    }

    fn do_add_input(&mut self, action: InputAction, text: &str) {
        match action {
            InputAction::AddChild => {
                if text.is_empty() {
                    self.cancel_add();
                    return;
                }
                let Some(draft) = self.add_draft.as_mut() else {
                    self.cancel_add();
                    return;
                };
                draft.name = text.to_string();
                self.mode = Mode::Input(InputState::new(
                    t!("tui-prompt-add-due"),
                    String::new(),
                    InputAction::AddDue,
                ));
            }
            InputAction::AddDue => {
                let Some(draft) = self.add_draft.as_mut() else {
                    self.cancel_add();
                    return;
                };
                draft.due = optional_field(text);
                self.mode = Mode::Input(InputState::new(
                    t!("tui-prompt-add-at"),
                    String::new(),
                    InputAction::AddAt,
                ));
            }
            InputAction::AddAt => {
                let Some(draft) = self.add_draft.as_mut() else {
                    self.cancel_add();
                    return;
                };
                draft.at = optional_field(text);
                self.mode = Mode::Input(InputState::new(
                    t!("tui-prompt-add-until"),
                    String::new(),
                    InputAction::AddUntil,
                ));
            }
            InputAction::AddUntil => {
                let Some(draft) = self.add_draft.as_mut() else {
                    self.cancel_add();
                    return;
                };
                draft.until = optional_field(text);
                self.mode = Mode::Input(InputState::new(
                    t!("tui-prompt-add-category"),
                    String::new(),
                    InputAction::AddCategory,
                ));
            }
            InputAction::AddCategory => {
                let Some(draft) = self.add_draft.as_mut() else {
                    self.cancel_add();
                    return;
                };
                draft.category = optional_field(text);
                let Some(draft) = self.add_draft.take() else {
                    self.cancel_add();
                    return;
                };
                let options = AddOptions {
                    due: draft.due,
                    at: draft.at,
                    until: draft.until,
                    category: draft.category,
                };
                match self
                    .app
                    .add_child_with_options(&draft.name, &draft.parent, options)
                {
                    Ok((id, _pid)) => {
                        self.info(t!("tui-added", "id" => id, "name" => draft.name));
                        self.collapsed.remove(&self.view_id);
                        if let Some(p) = self.selected_id() {
                            self.collapsed.remove(&p);
                        }
                        self.reload();
                        self.select_id(id);
                    }
                    Err(e) => self.error(Self::err_text(&e)),
                }
                self.mode = Mode::Normal;
            }
            _ => {}
        }
    }

    /// Submit the current input.
    pub fn do_input(&mut self, state: &InputState) {
        let text = state.buf.trim().to_string();
        if state.action == InputAction::Filter {
            self.filter = if text.is_empty() { None } else { Some(text) };
            self.rebuild_rows();
            self.mode = Mode::Normal;
            if self.filter.is_some() {
                self.info(
                    t!("tui-filter", "f" => self.filter.as_deref().expect("checked is_some above")),
                );
            }
            return;
        }
        if matches!(
            state.action,
            InputAction::AddChild
                | InputAction::AddDue
                | InputAction::AddAt
                | InputAction::AddUntil
                | InputAction::AddCategory
        ) {
            self.do_add_input(state.action, &text);
            return;
        }
        if text.is_empty() {
            self.mode = Mode::Normal;
            return;
        }
        match state.action {
            InputAction::AddChild
            | InputAction::AddDue
            | InputAction::AddAt
            | InputAction::AddUntil
            | InputAction::AddCategory => return,
            InputAction::AddRoot => match self.app.add_root(&text) {
                Ok(id) => {
                    self.info(t!("tui-added-root", "id" => id, "name" => text));
                    self.reload();
                    self.select_id(id);
                }
                Err(e) => self.error(Self::err_text(&e)),
            },
            InputAction::Rename => {
                let Some(id) = self.selected_id() else { return };
                match self.app.rename(&id.to_string(), &text) {
                    Ok(()) => {
                        self.info(t!("tui-renamed", "id" => id, "name" => text));
                        self.reload();
                    }
                    Err(e) => self.error(Self::err_text(&e)),
                }
            }
            InputAction::Alias => {
                let Some(id) = self.selected_id() else { return };
                let alias = if text.is_empty() {
                    None
                } else {
                    Some(text.as_str())
                };
                match self.app.set_alias(id, alias) {
                    Ok(()) => {
                        self.info(t!("tui-alias-set", "id" => id));
                        self.reload();
                    }
                    Err(e) => self.error(Self::err_text(&e)),
                }
            }
            InputAction::ImportFile => {
                let path = Path::new(&text);
                let r = std::fs::File::open(path)
                    .map_err(|e| e.to_string())
                    .and_then(|f| {
                        let trees = App::import_trees(std::io::BufReader::new(f))
                            .map_err(|e| e.to_string())?;
                        let mut ids = Vec::new();
                        for t in &trees {
                            ids.push(
                                self.app
                                    .add_child_tree(t, &self.view)
                                    .map_err(|e| e.to_string())?,
                            );
                        }
                        Ok(ids)
                    });
                match r {
                    Ok(ids) => {
                        self.info(t!("tui-imported", "count" => ids.len()));
                        self.reload();
                    }
                    Err(e) => self.error(e),
                }
            }
            InputAction::ViewNode => self.set_view(&text),
            InputAction::SetDbPath => {
                let mut cfg = grit_rs_core::config::Config::load();
                if let Err(e) = cfg.set_and_save("db", &text) {
                    self.error(e.to_string());
                } else {
                    self.info(t!("tui-cfg-saved", "key" => "db", "value" => text.as_str()));
                }
            }
            InputAction::Filter => {
                self.filter = Some(text.clone());
                self.rebuild_rows();
                self.info(t!("tui-filter", "f" => text));
            }
        }
        self.mode = Mode::Normal;
    }

    /// Run the confirmed action.
    pub fn do_confirm(&mut self, action: ConfirmAction) {
        let Some(id) = self.selected_id() else { return };
        let sel = id.to_string();
        let r = match action {
            ConfirmAction::Delete => self.app.remove_node(&sel).map(|o| o.len()),
            ConfirmAction::DeleteRecursive => self.app.remove_node_recursive(&sel).map(|d| d.len()),
        };
        match r {
            Ok(n) => {
                self.info(t!("tui-removed", "count" => n, "id" => id));
                self.reload();
            }
            Err(e) => self.error(Self::err_text(&e)),
        }
    }

    /// Cycle the focused pane.
    pub fn focus_next(&mut self) {
        self.focus = self.focus.next();
    }

    /// Mouse drag: in the graph view, pans the layout by the delta.
    pub fn handle_drag(&mut self, x: u16, y: u16, px: u16, py: u16) {
        if let Mode::Graph {
            sel,
            scroll_x,
            scroll_y,
        } = &mut self.mode
        {
            let max_x = self.graph_layout.as_ref().map(|l| l.w as u16).unwrap_or(0);
            let max_y = self.graph_layout.as_ref().map(|l| l.h as u16).unwrap_or(0);
            let dx = x as i32 - px as i32;
            let dy = y as i32 - py as i32;
            *scroll_x = (*scroll_x as i32 + dx).clamp(0, max_x as i32) as u16;
            *scroll_y = (*scroll_y as i32 + dy).clamp(0, max_y as i32) as u16;
            let n = self
                .graph_layout
                .as_ref()
                .map(|l| l.boxes.len())
                .unwrap_or(1)
                .max(1);
            *sel = (*sel).min(n - 1);
        }
    }

    /// Mouse click (cell-motion coordinates): a click on a calendar day loads
    /// that day's tree, a click on an agenda row selects + loads it, a click
    /// in the tree pane moves the selection.
    pub fn handle_click(&mut self, x: u16, y: u16) {
        // Vue graphe : clic sur une boîte = sélectionner le nœud ; si une
        // action est armée (L/u/m), le nœud cliqué en est la cible.
        if matches!(self.mode, Mode::Graph { .. }) {
            let (sx, sy) = match &self.mode {
                Mode::Graph {
                    scroll_x, scroll_y, ..
                } => (*scroll_x, *scroll_y),
                _ => unreachable!(),
            };
            let area = self.graph_area;
            let hit = self
                .graph_layout
                .as_ref()
                .and_then(|l| {
                    l.boxes.iter().enumerate().find(|(_, b)| {
                        let bx = area.x.saturating_add(b.x as u16).saturating_sub(sx);
                        let by = area.y.saturating_add(b.y as u16).saturating_sub(sy);
                        x >= bx && x < bx + b.w as u16 && y >= by && y < by + b.h as u16
                    })
                })
                .map(|(i, b)| (i, b.id));
            if let Some((i, id)) = hit {
                if let Mode::Graph { sel: s, .. } = &mut self.mode {
                    *s = i;
                }
                if self.armed.is_some() {
                    self.perform_armed_on_target(&id.to_string());
                    self.refresh_graph();
                    if let Mode::Graph { sel: s, .. } = &mut self.mode {
                        let n = self
                            .graph_layout
                            .as_ref()
                            .map(|l| l.boxes.len())
                            .unwrap_or(1)
                            .max(1);
                        *s = (*s).min(n - 1);
                    }
                }
            }
            return; // clics en vue graphe : hors boîtes = ignorés
        }
        for (r, d) in self.cal_cells.clone() {
            if x >= r.x && x < r.x + r.width && y >= r.y && y < r.y + r.height {
                self.cal_cursor = d;
                self.cal_agenda_snap();
                self.cal_open_day();
                return;
            }
        }
        for (r, i) in self.agenda_cells.clone() {
            if x >= r.x && x < r.x + r.width && y >= r.y && y < r.y + r.height {
                self.agenda_sel = i;
                self.cal_agenda_open();
                return;
            }
        }
        let ta = self.tree_area;
        if ta.width > 0 && x >= ta.x && x < ta.x + ta.width && y > ta.y && y < ta.y + ta.height {
            let idx = self.scroll + (y - ta.y - 1) as usize;
            if idx < self.rows.len() {
                self.selected = idx;
                self.focus = Focus::Tree;
            }
        }
    }
}
