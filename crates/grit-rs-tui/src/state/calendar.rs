//! Calendar & agenda domain: date navigation, day cells, stats and intervals.

use super::*;

impl Tui {
    /// All date nodes, for the date list overlay.
    pub fn date_list(&self) -> Vec<String> {
        let mut dates: Vec<String> = self.app.date_node_names().unwrap_or_default();
        let key =
            |value: &str| date::parse_stamp(value).and_then(|stamp| date::stamp_day_bounds(&stamp));
        dates.sort_by(|a, b| match (key(a), key(b)) {
            (Some((a_start, a_end)), Some((b_start, b_end))) => a_start
                .cmp(&b_start)
                .then_with(|| a_end.cmp(&b_end))
                .then_with(|| a.cmp(b)),
            _ => a.cmp(b),
        });
        dates.reverse(); // most recent first
        let t = today_or_utc();
        if !dates.contains(&t) {
            dates.insert(0, t);
        }
        dates
    }

    /// Steps the view to the previous/next date node. `forward` = newer date.
    /// The date list is sorted most-recent-first.
    pub fn step_date(&mut self, forward: bool) {
        let dates = self.date_list();
        if dates.is_empty() {
            return;
        }
        let cur = self.view.clone();
        let pos = dates.iter().position(|d| *d == cur);
        let next = match pos {
            Some(i) => {
                if forward {
                    i.checked_sub(1).and_then(|j| dates.get(j).cloned())
                } else {
                    dates.get(i + 1).cloned()
                }
            }
            None => {
                if forward {
                    dates.first().cloned()
                } else {
                    dates.last().cloned()
                }
            }
        };
        if let Some(d) = next
            && d != cur
        {
            self.set_view(&d);
        }
    }

    // ----- dashboard: calendar pane + agenda pane -----

    /// First cell of the month grid: the week-start day on or before the
    /// 1st of the cursor's month.
    pub fn month_anchor(cursor: Date, week_monday: bool) -> Date {
        let first = date::ymd_i32(cursor.year(), cursor.month() as u32, 1)
            .expect("day 1 exists in every month");
        let wd = first.weekday().number_days_from_monday() as i64; // Mon=0 .. Sun=6
        let offset = if week_monday { wd } else { (wd + 1) % 7 };
        first - Duration::days(offset)
    }

    /// First day of the cursor's week (monday or sunday according to
    /// week_start) — used by the « 1 week » strip (issue #60 variante N1).
    pub fn week_anchor(cursor: Date, week_monday: bool) -> Date {
        let wd = cursor.weekday().number_days_from_monday() as i64; // Mon=0 .. Sun=6
        let offset = if week_monday { wd } else { (wd + 1) % 7 };
        cursor - Duration::days(offset)
    }

    /// Move the calendar cursor by `d` days.
    pub fn cal_move_days(&mut self, days: i64) {
        self.cal_cursor += Duration::days(days);
        self.cal_agenda_snap();
    }

    /// Move the calendar cursor by `m` months.
    pub fn cal_step_month(&mut self, delta: i32) {
        self.cal_cursor = add_months_clamped(self.cal_cursor, delta);
        self.cal_agenda_snap();
    }

    /// Reset the cursor to today.
    pub fn cal_today(&mut self) {
        self.cal_cursor = Self::parse_view_date(&today_or_utc());
        self.cal_agenda_snap();
    }

    /// Toggle Monday/Sunday week start.
    pub fn cal_toggle_week_start(&mut self) {
        self.week_monday = !self.week_monday;
        let v = if self.week_monday { "monday" } else { "sunday" };
        if let Err(e) = self.app.meta_set("week_start", v) {
            self.error(e.to_string());
        }
    }

    /// Loads the tree of the cursor's date (keyboard: Enter in the calendar
    /// pane; mouse: click on a day cell). If a link/unlink/move is armed, the
    /// cursor's date is the target instead: the armed action is applied to it.
    pub fn cal_open_day(&mut self) {
        let d = date::format_date(&self.cal_cursor).unwrap_or_default();
        if self.armed.is_some() {
            self.perform_armed_on_date(&d);
            return;
        }
        self.focus = Focus::Tree;
        self.set_view(&d);
    }

    /// Adds a task under the cursor's date.
    pub fn cal_add(&mut self) {
        let d = date::format_date(&self.cal_cursor).unwrap_or_default();
        let prompt = t!("tui-new-task-for-date", "date" => d.clone());
        self.set_view(&d);
        self.start_add_child_for_parent(d, prompt);
    }

    /// Stats of every date node covered by the visible month grid (6 weeks
    /// from the grid anchor).
    pub fn cal_month_stats(&self) -> Vec<DateStat> {
        let anchor = Self::month_anchor(self.cal_cursor, self.week_monday);
        let from = date::format_date(&anchor).unwrap_or_default();
        let to = date::format_date(&((anchor) + Duration::days(41))).unwrap_or_default();
        self.app.date_stats(&from, &to).unwrap_or_default()
    }

    /// Stats of the 7 days of the cursor's week (issue #60 variante N1 strip).
    pub fn cal_week_stats(&self) -> Vec<DateStat> {
        let anchor = Self::week_anchor(self.cal_cursor, self.week_monday);
        let from = date::format_date(&anchor).unwrap_or_default();
        let to = date::format_date(&(anchor + Duration::days(6))).unwrap_or_default();
        self.app.date_stats(&from, &to).unwrap_or_default()
    }

    /// Agenda window: [view date, view date + 30 days] as ISO strings (the
    /// window is anchored on the view, not on the calendar cursor, so moving
    /// the cursor never shifts the rows).
    fn agenda_window(&self) -> (String, String) {
        let from_d = Self::parse_view_date(&self.view);
        let from = date::format_date(&from_d).unwrap_or_default();
        let to = date::format_date(&(from_d + Duration::days(30))).unwrap_or_default();
        (from, to)
    }

    /// Agenda pane rows: date nodes with tasks in the agenda window.
    pub fn cal_agenda_rows(&self) -> Vec<DateStat> {
        let (from, to) = self.agenda_window();
        self.app.date_stats(&from, &to).unwrap_or_default()
    }

    /// Agenda pane items (issue #62): one row per day of the window that has
    /// direct stats (date node), strict-intermediate interval tasks, or a due
    /// marker — merged chronologically — then (if any) a separator and one
    /// row per undated root node.
    pub fn agenda_items(&self) -> Vec<AgendaItem> {
        let (from, to) = self.agenda_window();
        let stats = self.app.date_stats(&from, &to).unwrap_or_default();
        let spanning = self.app.spanning_by_day(&from, &to).unwrap_or_default();
        let meetings = self.app.meetings_by_day(&from, &to).unwrap_or_default();
        let dues = self.app.due_days(&from, &to).unwrap_or_default();
        let mut days: BTreeMap<String, AgendaDay> = BTreeMap::new();
        fn day_entry<'a>(
            days: &'a mut BTreeMap<String, AgendaDay>,
            day: &str,
        ) -> &'a mut AgendaDay {
            days.entry(day.to_string()).or_insert_with(|| AgendaDay {
                day: day.to_string(),
                direct: None,
                spanning: Vec::new(),
                meetings: Vec::new(),
                is_due: false,
            })
        }
        for s in stats {
            let date = s.date.clone();
            day_entry(&mut days, &date).direct = Some(s);
        }
        for sp in spanning {
            let day = sp.day.clone();
            day_entry(&mut days, &day).spanning = sp.tasks;
        }
        for day_meetings in meetings {
            let day = day_meetings.day.clone();
            day_entry(&mut days, &day).meetings = day_meetings.meetings;
        }
        for d in dues {
            day_entry(&mut days, &d).is_due = true;
        }
        let mut items: Vec<AgendaItem> = days.into_values().map(AgendaItem::Date).collect();
        let roots = self.app.undated_root_stats().unwrap_or_default();
        if !roots.is_empty() {
            items.push(AgendaItem::Separator);
            items.extend(roots.into_iter().map(AgendaItem::Root));
        }
        items
    }

    /// Parent kinds (date root / undated root) of every date node covered by
    /// the visible month grid, for coloring the day cells.
    pub fn cal_month_kinds(&self) -> Vec<DateParentKinds> {
        let anchor = Self::month_anchor(self.cal_cursor, self.week_monday);
        let from = date::format_date(&anchor).unwrap_or_default();
        let to = date::format_date(&((anchor) + Duration::days(41))).unwrap_or_default();
        self.app.date_parent_kinds(&from, &to).unwrap_or_default()
    }

    /// Issue #62 : open interval tasks (strict intermediate days) and due days
    /// over the visible month grid, as (day → spanning task count, due days).
    pub fn cal_month_intervals(&self) -> (HashMap<String, usize>, HashSet<String>) {
        let anchor = Self::month_anchor(self.cal_cursor, self.week_monday);
        let from = date::format_date(&anchor).unwrap_or_default();
        let to = date::format_date(&(anchor + Duration::days(41))).unwrap_or_default();
        Self::interval_maps(&self.app, &from, &to)
    }

    /// Issue #62 : same as `cal_month_intervals` for the 7 days of the
    /// cursor's week (narrow week strip).
    pub fn cal_week_intervals(&self) -> (HashMap<String, usize>, HashSet<String>) {
        let anchor = Self::week_anchor(self.cal_cursor, self.week_monday);
        let from = date::format_date(&anchor).unwrap_or_default();
        let to = date::format_date(&(anchor + Duration::days(6))).unwrap_or_default();
        Self::interval_maps(&self.app, &from, &to)
    }

    /// Issue #62 : (day → open interval task count, due days) over [from, to].
    fn interval_maps(app: &App, from: &str, to: &str) -> (HashMap<String, usize>, HashSet<String>) {
        let spanning = app.spanning_by_day(from, to).unwrap_or_default();
        let dues = app.due_days(from, to).unwrap_or_default();
        let mut counts = HashMap::new();
        for d in spanning {
            counts.insert(d.day, d.tasks.len());
        }
        (counts, dues)
    }

    /// Move the agenda selection.
    pub fn cal_agenda_move(&mut self, delta: isize) {
        let len = self.agenda_items().len() as isize;
        if len == 0 {
            return;
        }
        self.agenda_sel = (self.agenda_sel as isize + delta).clamp(0, len - 1) as usize;
    }

    /// Opens the tree of the selected agenda row. If a link/unlink/move is
    /// armed, the row (date or undated root) is the target instead: the
    /// armed action is applied to it.
    pub fn cal_agenda_open(&mut self) {
        let items = self.agenda_items();
        let Some(item) = items.get(self.agenda_sel) else {
            return;
        };
        match item {
            AgendaItem::Date(d) => {
                // Jour avec nœud date ou jour intermédiaire d'intervalle
                // (date mock, issue #62) : même navigation.
                let day = d.day.clone();
                if self.armed.is_some() {
                    self.perform_armed_on_date(&day);
                    return;
                }
                if let Some(cd) = date::parse_date(&day) {
                    self.cal_cursor = cd;
                }
                self.focus = Focus::Tree;
                self.set_view(&day);
            }
            AgendaItem::Root(r) => {
                let sel = r.id.to_string();
                if self.armed.is_some() {
                    self.perform_armed_on_target(&sel);
                    return;
                }
                self.focus = Focus::Tree;
                self.set_view(&sel);
            }
            AgendaItem::Separator => {}
        }
    }

    /// Snaps the agenda selection to the row matching the cursor.
    pub fn cal_agenda_snap(&mut self) {
        let items = self.agenda_items();
        let cs = date::format_date(&self.cal_cursor).unwrap_or_default();
        self.agenda_sel = items
            .iter()
            .position(|it| matches!(it, AgendaItem::Date(r) if r.day == cs))
            .or_else(|| {
                items
                    .iter()
                    .position(|it| matches!(it, AgendaItem::Date(r) if r.day > cs))
            })
            .unwrap_or(items.len().saturating_sub(1));
    }
}

/// Adds `delta` months to `d`, clamping the day to the target month's length.
fn add_months_clamped(d: Date, delta: i32) -> Date {
    let m = d.month() as i32 + delta;
    let y = d.year() + (m - 1).div_euclid(12);
    let m = (m - 1).rem_euclid(12) + 1;
    let first = date::ymd_i32(y, m as u32, 1).expect("first of month is valid");
    let next = if m == 12 {
        date::ymd_i32(y + 1, 1, 1).expect("Jan 1st is valid")
    } else {
        date::ymd_i32(y, m as u32 + 1, 1).expect("first of next month is valid")
    };
    let day = (d.day() as i64).min((next - first).whole_days()) as u32;
    date::ymd_i32(y, m as u32, day).expect("clamped day is valid")
}
