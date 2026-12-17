//! iCalendar (RFC 5545) import: `VTODO`/`VEVENT` components become grit
//! tasks. A component with a `DUE`/`DTSTART` date becomes a child of that
//! `YYYY-MM-DD` date node (created if needed); without a date it becomes a
//! root. `STATUS:COMPLETED` checks the task. Components are matched by `UID`
//! (stored in `nodes.node_uid`, schema v2): a known UID is updated in place
//! (name, check state), an unknown UID is created; nothing is ever deleted.
//!
//! Parsing uses the `icalendar` crate. Recurrence (`RRULE`/`RDATE`/`EXDATE`)
//! is not supported by grit's model: the item is imported once, with a
//! warning. Limits mirror chroncal: 8 MiB per file, 10 000 `.ics` files per
//! directory, hidden files skipped, symlinks not followed, unreadable files
//! are warnings, never fatal.

use std::fs;
use std::path::{Path, PathBuf};

use icalendar::{Calendar, CalendarComponent, Component, DatePerhapsTime, Property};

use crate::app::{App, AppError};
use crate::model::{is_date_name, validate_node_name};
use crate::t;

/// Max size of one `.ics` file (like chroncal).
pub const MAX_ICS_BYTES: u64 = 8 * 1024 * 1024;
/// Max number of `.ics` files read in one directory import.
pub const MAX_DIR_FILES: usize = 10_000;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
/// Counters of an iCal import.
pub struct ImportSummary {
    /// ? (see source).
    pub created: usize,
    /// ? (see source).
    pub updated: usize,
    /// ? (see source).
    pub unchanged: usize,
    /// ? (see source).
    pub skipped: usize,
    /// ? (see source).
    pub warnings: Vec<String>,
}

impl ImportSummary {
    /// merge (see source).
    pub fn merge(&mut self, other: &ImportSummary) {
        self.created += other.created;
        self.updated += other.updated;
        self.unchanged += other.unchanged;
        self.skipped += other.skipped;
        self.warnings.extend(other.warnings.iter().cloned());
    }
}

/// One normalized item extracted from a VTODO/VEVENT.
#[derive(Debug, Clone)]
struct IcalItem {
    uid: String,
    name: String,
    date: Option<String>,
    completed: bool,
    recurring: bool,
}

fn prop<'a, C: Component>(c: &'a C, key: &str) -> Option<&'a Property> {
    c.properties().get(key)
}

/// `DATE` or `DATE-TIME` property value as a `YYYY-MM-DD` date (wall date as
/// written in the file).
fn date_of(p: &Property) -> Option<String> {
    DatePerhapsTime::from_property(p).map(|d| d.date_naive().format("%Y-%m-%d").to_string())
}

/// Normalizes a VTODO/VEVENT into an `IcalItem`; `Err` = reason to skip.
fn item_from<C: Component>(c: &C, is_todo: bool) -> Result<IcalItem, String> {
    let uid = c.property_value("UID").unwrap_or("").trim().to_string();
    if uid.is_empty() {
        return Err("sans UID".into());
    }
    let raw_name = c.property_value("SUMMARY").unwrap_or("").trim();
    if raw_name.is_empty() {
        return Err(format!("UID {uid}: sans SUMMARY"));
    }
    // node names are at most 100 bytes (as in Go's len) and not a date
    let mut name = raw_name.to_string();
    while name.len() > 100 {
        name.pop();
    }
    if is_date_name(&name) || validate_node_name(&name).is_err() {
        return Err(format!("UID {uid}: nom invalide ({raw_name:?})"));
    }
    let status = c.property_value("STATUS").unwrap_or("").to_uppercase();
    if status == "CANCELLED" {
        return Err(format!("UID {uid}: annulé (STATUS:CANCELLED)"));
    }
    let completed = status == "COMPLETED";
    let date = if is_todo {
        prop(c, "DUE")
            .and_then(date_of)
            .or_else(|| prop(c, "DTSTART").and_then(date_of))
    } else {
        prop(c, "DTSTART").and_then(date_of)
    };
    if is_todo && prop(c, "DUE").is_some() && prop(c, "DUE").and_then(date_of).is_none() {
        return Err(format!("UID {uid}: DUE illisible"));
    }
    if !is_todo && prop(c, "DTSTART").is_some() && date.is_none() {
        return Err(format!("UID {uid}: DTSTART illisible"));
    }
    let recurring = prop(c, "RRULE").is_some() || c.multi_properties().contains_key("RDATE");
    Ok(IcalItem {
        uid,
        name,
        date,
        completed,
        recurring,
    })
}

/// Applies one item: upsert by UID (create / update), never deletes.
fn apply_item(app: &App, item: &IcalItem, source: &str, summary: &mut ImportSummary) {
    if item.recurring {
        summary.warnings.push(t!(
            "ical-recurring",
            "source" => source,
            "name" => item.name.as_str(),
            "uid" => item.uid.as_str()
        ));
    }
    let r = (|| -> Result<(), AppError> {
        if let Some(row) = app.store.get_node_by_uid(&item.uid)? {
            let mut changed = false;
            if row.name != item.name {
                app.rename(&row.id.to_string(), &item.name)?;
                changed = true;
            }
            let was_completed = row.completed.is_some();
            if item.completed && !was_completed {
                app.check(&row.id.to_string())?;
                changed = true;
            } else if !item.completed && was_completed {
                app.uncheck(&row.id.to_string())?;
                changed = true;
            }
            if changed {
                summary.updated += 1;
            } else {
                summary.unchanged += 1;
            }
        } else {
            let id = match &item.date {
                Some(d) => app.add_child(&item.name, d).map(|(id, _)| id)?,
                None => app.add_root(&item.name)?,
            };
            app.store.set_node_uid(id, Some(&item.uid))?;
            if item.completed {
                app.check(&id.to_string())?;
            }
            summary.created += 1;
        }
        Ok(())
    })();
    if let Err(e) = r {
        summary.skipped += 1;
        summary
            .warnings
            .push(format!("{source}: « {} » ({}): {e}", item.name, item.uid));
    }
}

/// Parses one VCALENDAR text and imports its components.
pub fn import_str(app: &App, input: &str, source: &str, summary: &mut ImportSummary) {
    let cal: Result<Calendar, _> = input.parse();
    let cal = match cal {
        Ok(c) => c,
        Err(e) => {
            summary.skipped += 1;
            summary
                .warnings
                .push(format!("{source}: parse iCal impossible: {e}"));
            return;
        }
    };
    for comp in &cal.components {
        match comp {
            CalendarComponent::Todo(t) => match item_from(t, true) {
                Ok(item) => apply_item(app, &item, source, summary),
                Err(reason) => {
                    summary.skipped += 1;
                    summary
                        .warnings
                        .push(format!("{source}: VTODO ignoré: {reason}"));
                }
            },
            CalendarComponent::Event(e) => match item_from(e, false) {
                Ok(item) => apply_item(app, &item, source, summary),
                Err(reason) => {
                    summary.skipped += 1;
                    summary
                        .warnings
                        .push(format!("{source}: VEVENT ignoré: {reason}"));
                }
            },
            _ => {
                summary.skipped += 1;
                summary
                    .warnings
                    .push(format!("{source}: composant ignoré (ni VTODO ni VEVENT)"));
            }
        }
    }
}

fn import_file(app: &App, path: &Path, summary: &mut ImportSummary) {
    let source = path.display().to_string();
    let md = match fs::metadata(path) {
        Ok(m) => m,
        Err(e) => {
            summary.skipped += 1;
            summary
                .warnings
                .push(t!("ical-unreadable", "source" => source, "err" => e.to_string()));
            return;
        }
    };
    if md.len() > MAX_ICS_BYTES {
        summary.skipped += 1;
        summary
            .warnings
            .push(t!("ical-too-large", "source" => source, "max" => MAX_ICS_BYTES));
        return;
    }
    let mut buf = String::new();
    if let Err(e) = fs::File::open(path).and_then(|mut f| {
        use std::io::Read;
        f.read_to_string(&mut buf)
    }) {
        summary.skipped += 1;
        summary
            .warnings
            .push(format!("{source}: lecture impossible: {e}"));
        return;
    }
    import_str(app, &buf, &source, summary);
}

/// Recursively collects `.ics` files: skips dotfiles/dot-dirs, non-regular
/// files and symlinks, case-insensitive `.ics` extension, capped at
/// `MAX_DIR_FILES`.
fn collect_ics(dir: &Path, files: &mut Vec<PathBuf>, summary: &mut ImportSummary) {
    let Ok(entries) = fs::read_dir(dir) else {
        summary
            .warnings
            .push(t!("ical-dir-unreadable", "dir" => dir.display().to_string()));
        return;
    };
    for entry in entries.flatten() {
        if files.len() >= MAX_DIR_FILES {
            summary.warnings.push(t!(
                "ical-file-limit",
                "dir" => dir.display().to_string(),
                "max" => MAX_DIR_FILES
            ));
            return;
        }
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        if name.starts_with('.') {
            continue;
        }
        let path = entry.path();
        // symlink_metadata: symlinks are never followed
        let Ok(md) = fs::symlink_metadata(&path) else {
            continue;
        };
        if md.file_type().is_symlink() {
            continue;
        }
        if md.is_dir() {
            collect_ics(&path, files, summary);
        } else if md.is_file() && name.to_lowercase().ends_with(".ics") {
            files.push(path);
        }
    }
    files.sort();
}

/// Imports one `.ics` file, one directory of `.ics` files (recursive), or
/// stdin when called with `-` from the CLI.
pub fn import_path(app: &App, path: &Path) -> Result<ImportSummary, AppError> {
    let mut summary = ImportSummary::default();
    let md = fs::symlink_metadata(path).map_err(|e| {
        AppError::Ical(
            t!("ical-path-error", "path" => path.display().to_string(), "err" => e.to_string()),
        )
    })?;
    if md.file_type().is_symlink() {
        return Err(AppError::Ical(
            t!("ical-symlink", "path" => path.display().to_string()),
        ));
    }
    if md.is_dir() {
        let mut files = Vec::new();
        collect_ics(path, &mut files, &mut summary);
        if files.is_empty() {
            summary
                .warnings
                .push(format!("{}: aucun fichier .ics", path.display()));
        }
        for f in files {
            import_file(app, &f, &mut summary);
        }
    } else {
        import_file(app, path, &mut summary);
    }
    Ok(summary)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn app() -> App {
        App::open_in_memory().unwrap()
    }

    const SAMPLE: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//test//test//FR\r\n\
        BEGIN:VTODO\r\nUID:todo-1@test\r\nSUMMARY:Buy milk\r\nDUE;VALUE=DATE:20261210\r\nEND:VTODO\r\n\
        BEGIN:VTODO\r\nUID:todo-2@test\r\nSUMMARY:Done thing\r\nDUE;VALUE=DATE:20261211\r\nSTATUS:COMPLETED\r\nEND:VTODO\r\n\
        BEGIN:VEVENT\r\nUID:evt-1@test\r\nSUMMARY: dentist\r\nDTSTART;VALUE=DATE:20261212\r\nEND:VEVENT\r\n\
        BEGIN:VTODO\r\nSUMMARY:no uid\r\nEND:VTODO\r\n\
        BEGIN:VTODO\r\nUID:todo-3@test\r\nSUMMARY:Weekly review\r\nDUE;VALUE=DATE:20261213\r\nRRULE:FREQ=WEEKLY;BYDAY=FR\r\nEND:VTODO\r\n\
        END:VCALENDAR\r\n";

    #[test]
    fn import_vtodo_vevent_and_upsert() {
        let app = app();
        let mut s = ImportSummary::default();
        import_str(&app, SAMPLE, "test.ics", &mut s);
        assert_eq!(s.created, 4, "warnings: {:?}", s.warnings);
        assert_eq!(s.skipped, 1); // no UID
        assert_eq!(s.warnings.len(), 2); // no-uid + RRULE
        // tasks under their DUE/DTSTART dates
        let g = app.get_graph("2026-12-10").unwrap().unwrap();
        assert!(g.nodes().values().any(|n| n.name == "Buy milk"));
        let g = app.get_graph("2026-12-12").unwrap().unwrap();
        assert!(g.nodes().values().any(|n| n.name == "dentist"));
        // completed status applied
        let g = app.get_graph("2026-12-11").unwrap().unwrap();
        let done = g.nodes().values().find(|n| n.name == "Done thing").unwrap();
        assert!(done.completed.is_some());
        // uid stored
        assert!(app.store.get_node_by_uid("todo-1@test").unwrap().is_some());
        // re-import: all unchanged
        let mut s2 = ImportSummary::default();
        import_str(&app, SAMPLE, "test.ics", &mut s2);
        assert_eq!(s2.unchanged, 4);
        assert_eq!(s2.created, 0);
        // change SUMMARY of todo-1 -> updated
        let changed = SAMPLE.replace("SUMMARY:Buy milk", "SUMMARY:Buy oat milk");
        let mut s3 = ImportSummary::default();
        import_str(&app, &changed, "test.ics", &mut s3);
        assert_eq!(s3.updated, 1);
        let row = app.store.get_node_by_uid("todo-1@test").unwrap().unwrap();
        assert_eq!(row.name, "Buy oat milk");
    }

    #[test]
    fn import_todo_without_date_becomes_root() {
        let app = app();
        let ics = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VTODO\r\nUID:r@x\r\nSUMMARY:root task\r\nEND:VTODO\r\nEND:VCALENDAR\r\n";
        let mut s = ImportSummary::default();
        import_str(&app, ics, "t", &mut s);
        assert_eq!(s.created, 1);
        let row = app.store.get_node_by_uid("r@x").unwrap().unwrap();
        // root = present in get_roots
        let roots = app.store.get_roots().unwrap();
        assert!(roots.iter().any(|r| r.id == row.id), "root expected");
    }

    #[test]
    fn import_directory_rules() {
        let app = app();
        let dir = tempfile::tempdir().unwrap();
        let mk = |name: &str, body: &str| fs::write(dir.path().join(name), body).unwrap();
        let ics = |uid: &str| {
            format!(
                "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VTODO\r\nUID:{uid}\r\nSUMMARY:t {uid}\r\nDUE;VALUE=DATE:20261210\r\nEND:VTODO\r\nEND:VCALENDAR\r\n"
            )
        };
        mk("a.ics", &ics("a@x"));
        mk("b.ICS", &ics("b@x")); // extension casse-insensible
        mk("c.txt", "not ics");
        mk(".hidden.ics", &ics("h@x")); // caché -> ignoré
        fs::create_dir(dir.path().join("sub")).unwrap();
        fs::write(dir.path().join("sub").join("d.ics"), ics("d@x")).unwrap();
        fs::write(dir.path().join(".git"), "x").unwrap();
        let s = import_path(&app, dir.path()).unwrap();
        assert_eq!(s.created, 3, "warnings: {:?}", s.warnings); // a, b, sub/d
        assert!(s.warnings.iter().all(|w| !w.contains("h@x")));
    }

    #[test]
    fn import_rejects_big_file_and_symlink_root() {
        crate::i18n::init(Some("fr")); // warning asserted in French below
        let app = app();
        let dir = tempfile::tempdir().unwrap();
        let big = dir.path().join("big.ics");
        fs::write(&big, vec![b'x'; (MAX_ICS_BYTES + 1) as usize]).unwrap();
        let s = import_path(&app, &big).unwrap();
        assert_eq!(s.skipped, 1);
        assert!(s.warnings[0].contains("octets"));
        // symlink root not followed
        let target = dir.path().join("real.ics");
        fs::write(&target, "BEGIN:VCALENDAR\r\nEND:VCALENDAR\r\n").unwrap();
        let link = dir.path().join("link.ics");
        std::os::unix::fs::symlink(&target, &link).unwrap();
        let r = import_path(&app, &link);
        assert!(matches!(r, Err(AppError::Ical(_))));
    }
}
