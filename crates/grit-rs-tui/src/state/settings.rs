//! Settings domain: settings rows, activation and display preferences.

use super::*;

impl Tui {
    /// Cycle name -> id -> status.
    pub fn cycle_sort_mode(&mut self) {
        self.sort_mode = match self.sort_mode {
            SortMode::Name => SortMode::Id,
            SortMode::Id => SortMode::Status,
            SortMode::Status => SortMode::Name,
            // `SortMode` is `#[non_exhaustive]` in mirt-core 0.6
            _ => SortMode::Name,
        };
        self.info(t!("tui-sort-info", "mode" => format!("{:?}", self.sort_mode)));
        self.graph.sort_children(self.sort_mode);
        self.rebuild_rows();
    }

    /// Toggle hiding completed tasks.
    pub fn toggle_hide_completed(&mut self) {
        self.hide_completed = !self.hide_completed;
        self.info(if self.hide_completed {
            t!("tui-checked-hidden")
        } else {
            t!("tui-checked-shown")
        });
        self.rebuild_rows();
    }

    /// Passe au thème suivant du registre, applique immédiatement et persiste
    /// dans la meta `theme` (sauf si l'env GRIT_THEME override l'affichage).
    pub fn theme_cycle(&mut self) {
        let names: Vec<&'static str> = theme::theme_names().collect();
        let cur = theme::current_name();
        let next = names
            .iter()
            .position(|n| *n == cur)
            .map(|i| names[(i + 1) % names.len()])
            .unwrap_or(theme::DEFAULT_THEME);
        theme::set_current(next);
        if let Err(e) = self.app.meta_set("theme", next) {
            self.error(e.to_string());
        }
        self.info(t!("tui-theme-changed", "theme" => next));
    }

    /// Rows of the settings view (labels/values localized at build time).
    pub fn settings_rows(&self) -> Vec<SettingRow> {
        let db = self.app.db_path().display().to_string();
        let mut bak = self.app.db_path().as_os_str().to_os_string();
        bak.push(".bak");
        let backup_dest = PathBuf::from(bak).display().to_string();
        vec![
            SettingRow {
                kind: SettingKind::Theme,
                label: t!("tui-set-theme"),
                value: theme::current_name().to_string(),
            },
            SettingRow {
                kind: SettingKind::Lang,
                label: t!("tui-set-lang"),
                value: grit_rs_core::i18n::current_locale(),
            },
            SettingRow {
                kind: SettingKind::DbPath,
                label: t!("tui-set-db"),
                value: db,
            },
            SettingRow {
                kind: SettingKind::Backend,
                label: t!("tui-set-backend"),
                value: self.app.store.backend().to_string(),
            },
            SettingRow {
                kind: SettingKind::Readonly,
                label: t!("tui-set-readonly"),
                value: if self.app.store.is_readonly() {
                    t!("tui-val-on")
                } else {
                    t!("tui-val-off")
                },
            },
            SettingRow {
                kind: SettingKind::Backup,
                label: t!("tui-set-backup"),
                value: backup_dest,
            },
            SettingRow {
                kind: SettingKind::WeekStart,
                label: t!("tui-set-weekstart"),
                value: if self.week_monday {
                    t!("tui-val-monday")
                } else {
                    t!("tui-val-sunday")
                },
            },
            SettingRow {
                kind: SettingKind::HideCompleted,
                label: t!("tui-set-hide"),
                value: if self.hide_completed {
                    t!("tui-val-on")
                } else {
                    t!("tui-val-off")
                },
            },
            SettingRow {
                kind: SettingKind::SortMode,
                label: t!("tui-set-sort"),
                value: match self.sort_mode {
                    SortMode::Name => t!("tui-val-sort-name"),
                    SortMode::Id => t!("tui-val-sort-id"),
                    SortMode::Status => t!("tui-val-sort-status"),
                    // `SortMode` is `#[non_exhaustive]` in mirt-core 0.6
                    _ => t!("tui-val-sort-name"),
                },
            },
            SettingRow {
                kind: SettingKind::BottomPane,
                label: t!("tui-set-pane"),
                value: if self.show_stat {
                    t!("tui-val-stat")
                } else {
                    t!("tui-val-agenda")
                },
            },
            SettingRow {
                kind: SettingKind::Holidays,
                label: t!("tui-set-holidays"),
                value: if self.show_holidays {
                    t!("tui-val-on")
                } else {
                    t!("tui-val-off")
                },
            },
            SettingRow {
                kind: SettingKind::HolidayCountry,
                label: t!("tui-set-holiday-country"),
                value: grit_rs_core::i18n::t(self.holiday_country.name_key()),
            },
        ]
    }

    /// Activates (cycles / toggles / runs) the settings row `kind` and
    /// persists the new value in the `meta` table.
    pub fn activate_setting(&mut self, kind: SettingKind) {
        match kind {
            SettingKind::Theme => self.theme_cycle(),
            SettingKind::Lang => {
                let langs = grit_rs_core::i18n::AVAILABLE;
                let cur = grit_rs_core::i18n::current_locale();
                let next = langs
                    .iter()
                    .position(|l| *l == cur)
                    .map(|i| langs[(i + 1) % langs.len()])
                    .unwrap_or(langs[0]);
                if let Err(e) = self.app.meta_set("lang", next) {
                    self.error(e.to_string());
                    return;
                }
                // priorité : --lang/GRIT_LANG explicite > meta `lang`
                let effective = self.lang_explicit.as_deref().unwrap_or(next);
                grit_rs_core::i18n::init(Some(effective));
                self.info(t!("tui-lang-changed", "lang" => next));
            }
            SettingKind::DbPath => {
                self.mode = Mode::Input(InputState::new(
                    t!("tui-prompt-db"),
                    self.app.db_path().display().to_string(),
                    InputAction::SetDbPath,
                ));
            }
            SettingKind::Backend => {
                // backends disponibles aujourd'hui : sqlite (flat/postgres/mysql au jalon suivant)
                // backends disponibles aujourd'hui : sqlite (flat/postgres/mysql au jalon suivant)
                let next = "sqlite";
                let mut cfg = grit_rs_core::config::Config::load();
                if let Err(e) = cfg.set_and_save("backend", next) {
                    self.error(e.to_string());
                } else {
                    self.info(t!("tui-cfg-saved", "key" => "backend", "value" => next));
                }
            }
            SettingKind::Readonly => {
                let cur = self.app.store.is_readonly();
                let mut cfg = grit_rs_core::config::Config::load();
                let v = if cur { "false" } else { "true" };
                if let Err(e) = cfg.set_and_save("readonly", v) {
                    self.error(e.to_string());
                } else {
                    self.info(t!("tui-cfg-saved", "key" => "readonly", "value" => v));
                }
            }
            SettingKind::Backup => {
                let mut p = self.app.db_path().as_os_str().to_os_string();
                p.push(".bak");
                let dest = PathBuf::from(p);
                match self.app.store.backup_to(&dest) {
                    Ok(()) => {
                        self.info(t!("tui-backup-done", "path" => dest.display().to_string()))
                    }
                    Err(e) => self.error(e.to_string()),
                }
            }
            SettingKind::WeekStart => self.cal_toggle_week_start(),
            SettingKind::HideCompleted => {
                self.hide_completed = !self.hide_completed;
                let v = if self.hide_completed { "1" } else { "0" };
                if let Err(e) = self.app.meta_set("hide_completed", v) {
                    self.error(e.to_string());
                }
                self.reload();
            }
            SettingKind::SortMode => {
                self.cycle_sort_mode();
                let v = match self.sort_mode {
                    SortMode::Name => "name",
                    SortMode::Id => "id",
                    SortMode::Status => "status",
                    // `SortMode` is `#[non_exhaustive]` in mirt-core 0.6
                    _ => "name",
                };
                if let Err(e) = self.app.meta_set("sort_mode", v) {
                    self.error(e.to_string());
                }
                self.reload();
            }
            SettingKind::BottomPane => {
                self.show_stat = !self.show_stat;
                let v = if self.show_stat { "1" } else { "0" };
                if let Err(e) = self.app.meta_set("show_stat", v) {
                    self.error(e.to_string());
                }
            }
            SettingKind::Holidays => {
                self.show_holidays = !self.show_holidays;
                let v = if self.show_holidays { "1" } else { "0" };
                if let Err(e) = self.app.meta_set("show_holidays", v) {
                    self.error(e.to_string());
                }
            }
            SettingKind::HolidayCountry => {
                self.holiday_country = self.holiday_country.next();
                if let Err(e) = self
                    .app
                    .meta_set("holiday_country", self.holiday_country.as_str())
                {
                    self.error(e.to_string());
                }
            }
        }
    }
}
