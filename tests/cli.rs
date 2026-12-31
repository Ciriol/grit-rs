#![allow(clippy::unwrap_used)]
//! End-to-end tests of the CLI against a temporary database.

use assert_cmd::Command;
use tempfile::TempDir;

fn grit(db: &TempDir) -> Command {
    let mut cmd = Command::cargo_bin("grit-rs").unwrap();
    cmd.arg("--db").arg(db.path().join("graph.db"));
    // deterministic locale for assertions (overridable per-test with .env)
    cmd.env("GRIT_LANG", "en");
    cmd
}

#[test]
fn add_tree_check_flow() {
    let db = TempDir::new().unwrap();

    // add three tasks under today's date node
    for name in ["Take out the trash", "Do the laundry", "Call Dad"] {
        let out = grit(&db).args(["add", name]).assert().success();
        let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
        assert!(stdout.contains("->"), "stdout: {stdout}");
    }

    // default `tree` shows today's date node with 3 children
    let out = grit(&db).arg("tree").assert().success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(stdout.contains("Call Dad"), "stdout:\n{stdout}");
    assert!(stdout.contains("├──"), "stdout:\n{stdout}");
    assert!(stdout.contains("└──"), "stdout:\n{stdout}");

    // lsd lists the date node
    let out = grit(&db).arg("lsd").assert().success();
    let lsd = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(lsd.contains("[ ]"), "lsd:\n{lsd}");

    // grab the id of "Take out the trash" via tree output
    let out = grit(&db).arg("tree").assert().success();
    let tree = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    let id_line = tree
        .lines()
        .find(|l| l.contains("Take out the trash"))
        .unwrap()
        .to_string();
    let id: String = id_line
        .split('(')
        .nth(1)
        .and_then(|s| s.split(')').next())
        .unwrap()
        .to_string();
    let out = grit(&db).args(["check", &id]).assert().success();
    drop(out);
    let out = grit(&db).arg("tree").assert().success();
    let tree = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    // après 20h UTC, la coche bascule sur le jour grit de demain (offset 4h) → `[*]`
    assert!(
        tree.contains("[x] Take out the trash") || tree.contains("[*] Take out the trash"),
        "tree:\n{tree}"
    );
    assert!(tree.contains("[~]"), "tree:\n{tree}"); // date node in progress

    // uncheck reverts
    grit(&db).args(["uncheck", &id]).assert().success();
    let out = grit(&db).arg("tree").assert().success();
    let tree = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(tree.contains("[ ] Take out the trash"), "tree:\n{tree}");
}

#[test]
fn subtasks_and_stat() {
    let db = TempDir::new().unwrap();
    grit(&db).args(["add", "Get groceries"]).assert().success();
    // find id of "Get groceries"
    let out = grit(&db).arg("tree").assert().success();
    let tree = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    let gid = tree
        .lines()
        .find(|l| l.contains("Get groceries"))
        .unwrap()
        .split('(')
        .nth(1)
        .unwrap()
        .split(')')
        .next()
        .unwrap()
        .to_string();
    for name in ["Bread", "Milk", "Eggs"] {
        grit(&db).args(["add", "-p", &gid, name]).assert().success();
    }
    let out = grit(&db).arg("tree").assert().success();
    let tree = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(tree.contains("├──[ ] Bread"), "tree:\n{tree}");
    assert!(tree.contains("└──[ ] Milk"), "tree:\n{tree}");

    let out = grit(&db).args(["stat", &gid]).assert().success();
    let stat = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(stat.contains("Children: 3"), "stat:\n{stat}");
    assert!(stat.contains("Status: inactive (0/3)"), "stat:\n{stat}");

    // check the parent -> whole branch completed
    grit(&db).args(["check", &gid]).assert().success();
    let out = grit(&db).args(["tree", &gid]).assert().success();
    let tree = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(tree.contains("[x] Get groceries"), "tree:\n{tree}");
    assert!(!tree.contains("[ ]"), "tree:\n{tree}");
}

#[test]
fn roots_alias_link_and_remove() {
    let db = TempDir::new().unwrap();
    let out = grit(&db)
        .args(["add", "-r", "Textbooks"])
        .assert()
        .success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    let root_id = stdout
        .trim()
        .trim_start_matches('(')
        .trim_end_matches(')')
        .to_string();

    grit(&db)
        .args(["alias", &root_id, "textbooks"])
        .assert()
        .success();
    let out = grit(&db)
        .args(["add", "-r", "Higher Algebra"])
        .assert()
        .success();
    let alg = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    let alg_id = alg
        .trim()
        .trim_start_matches('(')
        .trim_end_matches(')')
        .to_string();

    // link textbooks -> algebra, then ls textbooks shows it
    grit(&db)
        .args(["link", "textbooks", &alg_id])
        .assert()
        .success();
    let out = grit(&db).args(["ls", "textbooks"]).assert().success();
    let ls = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(ls.contains("Higher Algebra ("), "ls:\n{ls}");
    assert!(!ls.contains(":textbooks"), "ls:\n{ls}");

    // ls with no args lists roots (date nodes excluded)
    let out = grit(&db).arg("ls").assert().success();
    let ls = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(ls.contains("Textbooks"), "ls:\n{ls}");
    assert!(!ls.contains("Higher Algebra"), "ls:\n{ls}");

    // cycle is rejected
    let _ = grit(&db).args(["link", &alg_id, "textbooks"]).assert(); // error goes to stderr, exit 0 per-target
    let out = grit(&db).args(["ls", "textbooks"]).assert().success();
    let ls = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(!ls.contains("Textbooks"), "ls:\n{ls}");

    // unlink then remove
    grit(&db)
        .args(["unlink", "textbooks", &alg_id])
        .assert()
        .success();
    grit(&db)
        .args(["remove", "-v", &root_id])
        .assert()
        .success();
    let out = grit(&db).arg("ls").assert().success();
    let ls = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(!ls.contains("Textbooks"), "ls:\n{ls}");
}

#[test]
fn import_from_stdin() {
    let db = TempDir::new().unwrap();
    let mut cmd = grit(&db);
    cmd.args(["import", "-p", "2020-11-10"])
        .write_stdin("Book\n\tChapter 1\n\t\tRead\n\tChapter 2\n")
        .assert()
        .success();
    let out = grit(&db).args(["tree", "2020-11-10"]).assert().success();
    let tree = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(tree.contains("Book"), "tree:\n{tree}");
    assert!(tree.contains("Chapter 1"), "tree:\n{tree}");
    assert!(tree.contains("Read"), "tree:\n{tree}");
    assert!(!tree.contains("Imported"), "tree:\n{tree}");
}

#[test]
fn db_schema_is_upstream_compatible() {
    let db = TempDir::new().unwrap();
    grit(&db).args(["add", "hello"]).assert().success();
    // The file must be a SQLite DB with user_version = 2 and the grit tables.
    let path = db.path().join("graph.db");
    let conn = rusqlite::Connection::open(&path).unwrap();
    let v: i64 = conn
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .unwrap();
    assert_eq!(v, 2);
    let cols: Vec<String> = conn
        .prepare("PRAGMA table_info(nodes)")
        .unwrap()
        .query_map([], |r| r.get(1))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert!(cols.contains(&"node_uid".to_string()));
    let n: i64 = conn
        .query_row("SELECT COUNT(*) FROM nodes", [], |r| r.get(0))
        .unwrap();
    assert!(n >= 2); // date node + task
}

fn node_id_of(_db: &TempDir, tree_out: &str, name: &str) -> String {
    tree_out
        .lines()
        .find(|l| l.contains(name))
        .unwrap()
        .split('(')
        .nth(1)
        .unwrap()
        .split(')')
        .next()
        .unwrap()
        .to_string()
}

#[test]
fn move_ls_all_find() {
    let db = TempDir::new().unwrap();
    grit(&db).args(["add", "-r", "Projet"]).assert().success();
    let out = grit(&db).arg("ls").assert().success();
    let ls = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    let proj = node_id_of(&db, &ls, "Projet");

    grit(&db).args(["add", "tache A"]).assert().success();
    grit(&db).args(["add", "tache B"]).assert().success();
    let out = grit(&db).arg("tree").assert().success();
    let tree = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    let a = node_id_of(&db, &tree, "tache A");
    let b = node_id_of(&db, &tree, "tache B");
    let date = node_id_of(&db, &tree, "20"); // the date node line

    // move tache A from the date node to Projet
    grit(&db)
        .args(["move", &a, &date, &proj])
        .assert()
        .success();
    let out = grit(&db).args(["ls", &proj]).assert().success();
    let ls = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(ls.contains("tache A"), "ls:\n{ls}");

    // ls all lists every node with roots marked '*'
    let out = grit(&db).args(["ls", "all"]).assert().success();
    let all = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(
        all.contains("*") && all.contains("tache B") && all.contains("Projet"),
        "all:\n{all}"
    );

    // find searches by name, case-insensitive
    let out = grit(&db).args(["find", "TACHE"]).assert().success();
    let found = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(
        found.contains("tache A") && found.contains("tache B"),
        "find:\n{found}"
    );
    drop(b);
}

#[test]
fn export_then_import_roundtrip() {
    let db = TempDir::new().unwrap();
    grit(&db).args(["add", "-r", "Courses"]).assert().success();
    let out = grit(&db).arg("ls").assert().success();
    let ls = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    let courses = node_id_of(&db, &ls, "Courses");
    grit(&db)
        .args(["add", "-p", &courses, "Lait"])
        .assert()
        .success();
    grit(&db)
        .args(["add", "-p", &courses, "Pain"])
        .assert()
        .success();

    let out = grit(&db).args(["export", &courses]).assert().success();
    let exported = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert_eq!(exported, "Courses\n\tLait\n\tPain\n");

    // re-import under a new root in another db
    let db2 = TempDir::new().unwrap();
    let mut cmd = grit(&db2);
    cmd.args(["import", "-r"])
        .write_stdin(exported.into_bytes())
        .assert()
        .success();
    let out = grit(&db2).args(["ls"]).assert().success();
    let ls = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(ls.contains("Courses"), "ls:\n{ls}");
    let courses2 = node_id_of(&db2, &ls, "Courses");
    let out = grit(&db2).args(["ls", &courses2]).assert().success();
    let ls = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(ls.contains("Lait") && ls.contains("Pain"), "ls:\n{ls}");
}

#[test]
fn tree_flags_and_add_alias() {
    let db = TempDir::new().unwrap();
    let out = grit(&db)
        .args(["add", "-a", "t1", "zz first"])
        .assert()
        .success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(stdout.contains(":t1"), "stdout: {stdout}");
    grit(&db).args(["add", "aa second"]).assert().success();
    grit(&db).args(["add", "mm third"]).assert().success();

    // default: natural name sort
    let out = grit(&db).arg("tree").assert().success();
    let tree = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    let pos = |t: &str, n: &str| t.find(n).unwrap();
    assert!(
        pos(&tree, "aa second") < pos(&tree, "mm third")
            && pos(&tree, "mm third") < pos(&tree, "zz first")
    );

    // -i: id sort (creation order)
    let out = grit(&db).args(["tree", "-i"]).assert().success();
    let tree_i = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(
        pos(&tree_i, "zz first") < pos(&tree_i, "aa second")
            && pos(&tree_i, "aa second") < pos(&tree_i, "mm third"),
        "tree -i:\n{tree_i}"
    );

    // check one and use -C to hide it, --progress to prune
    let out = grit(&db).arg("tree").assert().success();
    let tree = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    let id = node_id_of(&db, &tree, "mm third");
    grit(&db).args(["check", &id]).assert().success();
    let out = grit(&db).args(["tree", "-C"]).assert().success();
    let tree = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(!tree.contains("mm third"), "tree -C:\n{tree}");
    assert!(tree.contains("aa second"));
}

#[test]
fn completions_and_backup() {
    let db = TempDir::new().unwrap();
    grit(&db).args(["add", "x"]).assert().success();
    for shell in ["bash", "zsh", "fish"] {
        let out = grit(&db).args(["completions", shell]).assert().success();
        let s = String::from_utf8(out.get_output().stdout.clone()).unwrap();
        assert!(s.contains("grit-rs"), "shell {shell}: {s:.80}");
    }
    let out = grit(&db).arg("backup").assert().success();
    let s = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(s.contains("backed up to"), "stdout: {s}");
    let bak = db.path().join("graph.db.bak");
    assert!(bak.exists());
    // the backup is a valid, readable copy
    let conn = rusqlite::Connection::open(&bak).unwrap();
    let n: i64 = conn
        .query_row("SELECT COUNT(*) FROM nodes", [], |r| r.get(0))
        .unwrap();
    assert!(n >= 2);
}

#[test]
fn graph_and_dot_commands() {
    let db = TempDir::new().unwrap();
    grit(&db)
        .args(["add", "-r", "-a", "book", "Book"])
        .assert()
        .success();
    grit(&db)
        .args(["add", "-p", "book", "Ch 1"])
        .assert()
        .success();
    grit(&db)
        .args(["add", "-p", "book", "Ch 2"])
        .assert()
        .success();
    // ASCII layered graph
    let out = grit(&db).args(["graph", "book"]).assert().success();
    let g = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(g.contains("Book (1:book)"), "graph:\n{g}");
    assert!(g.contains("Ch 1"), "graph:\n{g}");
    assert!(g.contains('▶'), "graph:\n{g}");
    assert!(g.contains('╭'), "graph:\n{g}");
    // DOT export
    let out = grit(&db).args(["dot", "book"]).assert().success();
    let dot = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(dot.contains("digraph grit {"), "dot:\n{dot}");
    assert!(dot.contains("rankdir=LR"), "dot:\n{dot}");
    assert!(dot.contains("\"1\" -> \"2\";"), "dot:\n{dot}");
    // DOT export of the whole database (`dot all`): another root + a date
    // node with its own subtree must appear too
    grit(&db)
        .args(["add", "-r", "-a", "work", "Work"])
        .assert()
        .success();
    grit(&db)
        .args(["add", "-p", "2024-06-01", "Task under date"])
        .assert()
        .success();
    let out = grit(&db).args(["dot", "all"]).assert().success();
    let dot_all = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(dot_all.contains("digraph grit {"), "dot all:\n{dot_all}");
    assert!(dot_all.contains("Book (1:book)"), "dot all:\n{dot_all}");
    assert!(dot_all.contains("Work (4:work)"), "dot all:\n{dot_all}");
    assert!(
        dot_all.contains("shape=box, style=\"rounded,filled\", fillcolor=\"lightyellow\""),
        "dot all (date node):\n{dot_all}"
    );
    assert!(dot_all.contains("2024-06-01 (5)"), "dot all:\n{dot_all}");
    assert!(dot_all.contains("\"5\" -> \"6\";"), "dot all:\n{dot_all}");
    // `dot book` still exports only the subtree of `book`
    let out = grit(&db).args(["dot", "book"]).assert().success();
    let dot_sub = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(dot_sub.contains("\"1\" -> \"2\";"), "dot book:\n{dot_sub}");
    assert!(!dot_sub.contains("2024-06-01"), "dot book:\n{dot_sub}");
    assert!(!dot_sub.contains("Work (4:work)"), "dot book:\n{dot_sub}");
    // `.gtui` export (format natif graph-tui) : toute la base avec `all`
    let out = grit(&db).args(["gtui", "all"]).assert().success();
    let gtui = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(
        gtui.contains("\"type\": \"graph-tui\""),
        "gtui all:\n{gtui}"
    );
    assert!(gtui.contains("\"version\": 11"), "gtui all:\n{gtui}");
    assert!(gtui.contains("\"id\": \"b1\""), "gtui all:\n{gtui}");
    assert!(
        gtui.contains("\"id\": \"b5\""),
        "gtui all (nœud date):\n{gtui}"
    );
    assert!(
        gtui.contains("\"from\": \"b5\", \"to\": \"b6\""),
        "gtui all (arête date):\n{gtui}"
    );
    assert!(gtui.contains("\"fill\": \"#ffffe0\""), "gtui all:\n{gtui}");
    // `gtui book` reste limité à la sous-arborescence
    let out = grit(&db).args(["gtui", "book"]).assert().success();
    let gtui_sub = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(
        gtui_sub.contains("\"id\": \"b1\""),
        "gtui book:\n{gtui_sub}"
    );
    assert!(
        !gtui_sub.contains("\"id\": \"b5\""),
        "gtui book:\n{gtui_sub}"
    );
}

#[test]
fn ical_import_file_and_idempotent_reimport() {
    let db = TempDir::new().unwrap();
    let ics = db.path().join("in.ics");
    std::fs::write(
        &ics,
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//test//test//FR\r\n\
         BEGIN:VTODO\r\nUID:t1@cli\r\nSUMMARY:Buy milk\r\nDUE;VALUE=DATE:20261210\r\nEND:VTODO\r\n\
         BEGIN:VTODO\r\nUID:t2@cli\r\nSUMMARY:File taxes\r\nDUE;VALUE=DATE:20261211\r\nSTATUS:COMPLETED\r\nEND:VTODO\r\n\
         BEGIN:VEVENT\r\nUID:e1@cli\r\nSUMMARY:Dentist\r\nDTSTART;VALUE=DATE:20261212\r\nEND:VEVENT\r\n\
         END:VCALENDAR\r\n",
    )
    .unwrap();

    let out = grit(&db)
        .args(["ical", "import", ics.to_str().unwrap()])
        .assert()
        .success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(stdout.contains("3 created"), "stdout: {stdout}");

    // tasks landed under their dates, completed one is checked
    let out = grit(&db).args(["tree", "2026-12-10"]).assert().success();
    let tree = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(tree.contains("Buy milk"), "tree:\n{tree}");
    let out = grit(&db).args(["tree", "2026-12-11"]).assert().success();
    let tree = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    // viewed under another date than the completion day -> [*]
    assert!(tree.contains("[*] File taxes"), "tree:\n{tree}");
    let out = grit(&db).args(["ls", "all"]).assert().success();
    let all = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(all.contains("[x] File taxes"), "ls all:\n{all}");
    let out = grit(&db).args(["tree", "2026-12-12"]).assert().success();
    let tree = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(tree.contains("Dentist"), "tree:\n{tree}");

    // re-import is idempotent (UID upsert): all unchanged
    let out = grit(&db)
        .args(["ical", "import", ics.to_str().unwrap()])
        .assert()
        .success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(stdout.contains("3 unchanged"), "stdout: {stdout}");

    // stdin import works too
    let ics2 = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VTODO\r\nUID:s1@cli\r\nSUMMARY:From stdin\r\nDUE;VALUE=DATE:20261213\r\nEND:VTODO\r\nEND:VCALENDAR\r\n";
    let mut cmd = grit(&db);
    cmd.args(["ical", "import", "-"]).write_stdin(ics2);
    let out = cmd.assert().success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(stdout.contains("1 created"), "stdout: {stdout}");
}

#[test]
fn i18n_fr_via_env() {
    let db = TempDir::new().unwrap();
    grit(&db)
        .args(["add", "-r", "Tâche test"])
        .assert()
        .success();
    let out = grit(&db)
        .env("GRIT_LANG", "fr")
        .args(["stat", "1"])
        .assert()
        .success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(stdout.contains("Nom : Tâche test"), "stdout: {stdout}");
    assert!(stdout.contains("Statut : inactif"), "stdout: {stdout}");
    assert!(stdout.contains("Enfants : 0"), "stdout: {stdout}");
}

#[test]
fn i18n_fr_error_message() {
    let db = TempDir::new().unwrap();
    grit(&db).args(["add", "-r", "x"]).assert().success();
    // renaming to a date is forbidden: localized error on stderr
    let out = grit(&db)
        .env("GRIT_LANG", "fr")
        .args(["rename", "1", "2020-11-10"])
        .assert()
        .failure();
    let stderr = String::from_utf8(out.get_output().stderr.clone()).unwrap();
    assert!(
        stderr.contains("nœuds date ne peuvent pas être renommés"),
        "stderr: {stderr}"
    );
}

#[test]
fn i18n_lang_flag_overrides_env() {
    let db = TempDir::new().unwrap();
    grit(&db).args(["add", "-r", "x"]).assert().success();
    // --lang en wins over GRIT_LANG=fr
    let out = grit(&db)
        .env("GRIT_LANG", "fr")
        .args(["--lang", "en", "stat", "1"])
        .assert()
        .success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(stdout.contains("Status: inactive"), "stdout: {stdout}");
    // and --lang fr wins over GRIT_LANG=en
    let out = grit(&db)
        .args(["--lang", "fr", "stat", "1"])
        .assert()
        .success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(stdout.contains("Statut : inactif"), "stdout: {stdout}");
}

#[test]
fn i18n_unknown_locale_falls_back_to_en() {
    let db = TempDir::new().unwrap();
    grit(&db).args(["add", "-r", "x"]).assert().success();
    let out = grit(&db)
        .env("GRIT_LANG", "es")
        .args(["stat", "1"])
        .assert()
        .success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(stdout.contains("Status: inactive"), "stdout: {stdout}");
}

#[test]
fn i18n_plural_in_import_summary() {
    let db = TempDir::new().unwrap();
    let mut cmd = grit(&db);
    cmd.args(["import", "-r"])
        .write_stdin("Book\n\tChapter 1\nOther\n")
        .assert()
        .success();
    let out = grit(&db)
        .args(["import", "-r"])
        .write_stdin("Solo\n")
        .assert()
        .success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    // one tree with one node -> singular forms
    assert!(
        stdout.contains("Imported 1 tree (1 node)"),
        "stdout: {stdout}"
    );
    let out = grit(&db)
        .env("GRIT_LANG", "fr")
        .args(["import", "-r"])
        .write_stdin("A\n\tB\nC\n")
        .assert()
        .success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(
        stdout.contains("2 arbres importés (3 nœuds)"),
        "stdout: {stdout}"
    );
}

#[test]
fn theme_list_set_and_unknown() {
    let db = TempDir::new().unwrap();
    // liste par défaut : mocha marqué courant
    let out = grit(&db).args(["theme"]).assert().success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(
        stdout.contains("mocha (current: mocha)"),
        "stdout: {stdout}"
    );
    assert!(stdout.contains("rose-pine-dawn"), "stdout: {stdout}");
    // set + persistance
    let out = grit(&db).args(["theme", "nord"]).assert().success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(stdout.contains("theme saved: nord"), "stdout: {stdout}");
    let out = grit(&db).args(["theme"]).assert().success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(stdout.contains("nord (current: nord)"), "stdout: {stdout}");
    // GRIT_THEME override l'affichage de "current"
    let out = grit(&db)
        .env("GRIT_THEME", "dracula")
        .args(["theme"])
        .assert()
        .success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(
        stdout.contains("dracula (current: dracula)"),
        "stdout: {stdout}"
    );
    // nom inconnu -> erreur localisée, rc != 0
    let out = grit(&db).args(["theme", "bogus"]).assert().failure();
    let stderr = String::from_utf8(out.get_output().stderr.clone()).unwrap();
    assert!(stderr.contains("unknown theme"), "stderr: {stderr}");
    assert!(stderr.contains("mocha"), "stderr: {stderr}");
    // fr
    let out = grit(&db)
        .env("GRIT_LANG", "fr")
        .args(["theme", "latte"])
        .assert()
        .success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(
        stdout.contains("thème enregistré : latte"),
        "stdout: {stdout}"
    );
}

#[test]
fn add_with_flexible_dates_category_and_meeting() {
    let db = TempDir::new().unwrap();
    grit(&db)
        .args([
            "add",
            "-p",
            "2026-07-01",
            "--category",
            "Vacances",
            "Summer trip",
        ])
        .assert()
        .success();
    grit(&db)
        .args([
            "add",
            "-p",
            "2026-07-02",
            "--category",
            "Vacances",
            "Second task",
        ])
        .assert()
        .success();
    let out = grit(&db).args(["tree", "2026-07-01"]).assert().success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(stdout.contains("Vacances"), "stdout:\n{stdout}");
    assert!(stdout.contains("Summer trip"), "stdout:\n{stdout}");

    grit(&db)
        .args([
            "add",
            "-p",
            "2026-01-15",
            "--due",
            "2026-01-16",
            "--at",
            "2026-01-15T14:30",
            "--until",
            "2026-01-15T15:30",
            "Planning",
        ])
        .assert()
        .success();
    let out = grit(&db).args(["dot", "all"]).assert().success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(stdout.contains("2026-01-15T14:30"), "stdout:\n{stdout}");
    assert!(stdout.contains("2026-01-15T15:30"), "stdout:\n{stdout}");
    assert!(stdout.contains("2026-01-16"), "stdout:\n{stdout}");

    grit(&db)
        .args(["add", "-p", "2026", "--category", "Annual", "Year task"])
        .assert()
        .success();
    let out = grit(&db).args(["tree", "2026"]).assert().success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(stdout.contains("Annual"), "stdout:\n{stdout}");
    assert!(stdout.contains("Year task"), "stdout:\n{stdout}");

    let out = grit(&db).arg("lsd").assert().success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(stdout.contains("2026-01-15T14:30"), "stdout:\n{stdout}");
    assert!(stdout.contains("2026-01-15T15:30"), "stdout:\n{stdout}");
    assert!(stdout.contains("2026-01-16"), "stdout:\n{stdout}");
    assert!(
        stdout.contains("2026\n") || stdout.contains("2026 ("),
        "stdout:\n{stdout}"
    );
    assert_eq!(stdout.matches("2026-01-15 (").count(), 1, "{stdout}");

    grit(&db)
        .args([
            "add",
            "-p",
            "2026-01-15",
            "--at",
            "2026-01-15T15:30",
            "--until",
            "2026-01-15T14:30",
            "Bad meeting",
        ])
        .assert()
        .failure();
    grit(&db)
        .args([
            "add",
            "-p",
            "2026-01-15",
            "--at",
            "2026-01-15T14:30",
            "Missing end",
        ])
        .assert()
        .failure();
    let out = grit(&db).args(["dot", "all"]).assert().success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(!stdout.contains("Bad meeting"), "stdout:\n{stdout}");
    assert!(!stdout.contains("Missing end"), "stdout:\n{stdout}");
}
