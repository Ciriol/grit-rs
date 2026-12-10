//! Command-line interface, mirroring the Go original's subcommands
//! (`add`, `tree`, `ls`, `lsd`, `check`, `uncheck`, `link`, `unlink`,
//! `rename`, `alias`, `unalias`, `remove`, `import`, `stat`).

use std::io::{BufRead, BufReader, IsTerminal};
use std::path::PathBuf;

use clap::{Parser, Subcommand};

use crate::app::{App, AppError, Resolved};
use crate::model::{today, NodeId};
use crate::t;
use crate::text;
use crate::tui::theme;

#[derive(Parser)]
#[command(
    name = "grit-rs",
    version,
    about = "A multitree-based personal task manager with an interactive TUI and CLI (Rust)"
)]
pub struct Cli {
    /// Path to the SQLite database (default: ~/.config/grit/graph.db, env GRIT_DB)
    #[arg(long, env = "GRIT_DB", global = true)]
    pub db: Option<PathBuf>,

    /// UI language (available: en, fr; default: en)
    #[arg(long, env = "GRIT_LANG", global = true)]
    pub lang: Option<String>,

    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Launch the interactive TUI (default when no command is given)
    Tui,
    /// Add a new node
    Add {
        /// Predecessor to attach the node to (default: today)
        #[arg(short = 'p', long = "predecessor", conflicts_with = "root")]
        predecessor: Option<String>,
        /// Create a root node
        #[arg(short = 'r', long = "root")]
        root: bool,
        /// Give the node an alias
        #[arg(short = 'a', long = "alias")]
        alias: Option<String>,
        /// Strings joined together to form the node's name
        name: Vec<String>,
    },
    /// Print tree representation rooted at node (default: today)
    Tree {
        /// Sort children by id (creation order) instead of name
        #[arg(short = 'i', long = "id-sort")]
        id_sort: bool,
        /// Sort unfinished (inactive/in-progress) nodes first
        #[arg(short = 'u', long = "unfinished-first")]
        unfinished_first: bool,
        /// Hide completed nodes and their subtrees
        #[arg(short = 'C', long = "no-checked")]
        no_checked: bool,
        /// Print completed nodes but prune their children
        #[arg(long = "progress")]
        progress: bool,
        node: Option<String>,
    },
    /// List children of the selected node (default: roots); `all` lists every node
    #[command(alias = "list")]
    Ls { node: Option<String> },
    /// Search nodes by name (case-insensitive substring)
    #[command(alias = "search")]
    Find { text: String },
    /// Export the tree rooted at node (default: today) as indented lines
    Export {
        #[arg(short = 'i', long = "id-sort")]
        id_sort: bool,
        node: Option<String>,
    },
    /// Print the sub-DAG rooted at node (default: today) as an ASCII layered graph
    Graph { node: Option<String> },
    /// Print Graphviz DOT for the sub-DAG rooted at node (pipe to `dot -Tpng`)
    Dot { node: Option<String> },
    /// Move a node from one parent to another
    #[command(alias = "mv")]
    Move {
        node: String,
        origin: String,
        target: String,
    },
    /// Generate shell completions
    Completions { shell: clap_complete::Shell },
    /// Hot-backup the database with SQLite's online backup API
    Backup {
        /// Destination file (default: <db>.bak)
        dest: Option<PathBuf>,
    },
    /// List TUI themes, or persist one as the TUI theme (env GRIT_THEME overrides at display)
    Theme { name: Option<String> },
    /// List all date nodes
    #[command(name = "lsd", alias = "list-dates")]
    Lsd,
    /// Mark node(s) as completed
    Check { nodes: Vec<String> },
    /// Revert node status to inactive
    Uncheck { nodes: Vec<String> },
    /// Create links from ORIGIN to TARGETS
    Link {
        origin: String,
        targets: Vec<String>,
    },
    /// Remove an existing link between two nodes
    Unlink { origin: String, target: String },
    /// Rename a node
    Rename { node: String, name: Vec<String> },
    /// Create an alias
    Alias { node_id: String, alias: String },
    /// Remove an alias
    Unalias { node_id: String },
    /// Remove node(s)
    #[command(alias = "rm")]
    Remove {
        #[arg(short = 'r', long = "recursive")]
        recursive: bool,
        #[arg(short = 'v', long = "verbose")]
        verbose: bool,
        nodes: Vec<String>,
    },
    /// Import trees from indented lines
    Import {
        #[arg(short = 'p', long = "predecessor", conflicts_with = "root")]
        predecessor: Option<String>,
        #[arg(short = 'r', long = "root")]
        root: bool,
        /// File containing tab-indented lines (default: stdin)
        filename: Option<String>,
    },
    /// Display node information
    Stat { node: String },
    /// iCalendar (RFC 5545) interop
    Ical {
        #[command(subcommand)]
        cmd: IcalCmd,
    },
    /// Hidden: print a demo dashboard frame as ANSI truecolor text (for docs/screenshots)
    #[command(hide = true)]
    DumpFrame,
}

#[derive(Subcommand)]
pub enum IcalCmd {
    /// Import VTODO/VEVENT from an .ics file, a directory of .ics files
    /// (recursive), or stdin (-). Items are matched by UID: known UIDs are
    /// updated, unknown UIDs created; nothing is deleted.
    Import {
        /// .ics file, directory of .ics files, or - for stdin
        path: String,
    },
}

fn color_on() -> bool {
    std::io::stdout().is_terminal()
}

fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

fn err_msg(e: &AppError) -> String {
    capitalize(&e.to_string())
}

fn open_app(db: &Option<PathBuf>) -> Result<App, AppError> {
    let path = db.clone().unwrap_or_else(App::default_path);
    App::open(&path)
}

fn view_root_id(app: &App, sel: &str) -> anyhow::Result<NodeId> {
    match app.resolve(sel)? {
        Resolved::Id(id) => Ok(id),
        Resolved::MockDate(_) => Ok(0),
    }
}

pub fn run(cli: Cli) -> anyhow::Result<()> {
    match cli.command {
        None | Some(Commands::Tui) => {
            let path = cli.db.clone().unwrap_or_else(App::default_path);
            crate::tui::run(&path, cli.lang.as_deref())
        }
        Some(Commands::DumpFrame) => {
            print!("{}", crate::tui::dump_frame_ansi());
            Ok(())
        }
        Some(cmd) => run_cmd(cmd, &cli.db),
    }
}

fn run_cmd(cmd: Commands, db: &Option<PathBuf>) -> anyhow::Result<()> {
    let color = color_on();
    let today = today();
    match cmd {
        Commands::Tui => unreachable!(),
        Commands::DumpFrame => unreachable!(),
        Commands::Add {
            predecessor,
            root,
            alias,
            name,
        } => {
            let app = open_app(db)?;
            let name = name.join(" ");
            let alias_label = |id: i64| -> String {
                match &alias {
                    Some(a) => format!("({id}:{a})"),
                    None => format!("({id})"),
                }
            };
            if root {
                let id = match &alias {
                    Some(a) => app.add_root_with_alias(&name, a),
                    None => app.add_root(&name),
                }
                .map_err(|e| anyhow::anyhow!(err_msg(&e)))?;
                let label = alias_label(id);
                println!(
                    "{}",
                    if color {
                        format!("\x1b[36m{label}\x1b[0m")
                    } else {
                        label
                    }
                );
            } else {
                let parent = predecessor.unwrap_or_else(|| today.clone());
                let (id, pid) = match &alias {
                    Some(a) => app.add_child_with_alias(&name, &parent, a),
                    None => app.add_child(&name, &parent),
                }
                .map_err(|e| anyhow::anyhow!(err_msg(&e)))?;
                let child = alias_label(id);
                let child = if color {
                    format!("\x1b[36m{child}\x1b[0m")
                } else {
                    child
                };
                println!("({pid}) -> {child}");
            }
        }
        Commands::Tree {
            id_sort,
            unfinished_first,
            no_checked,
            progress,
            node,
        } => {
            let app = open_app(db)?;
            let sel = node.unwrap_or_else(|| today.clone());
            let g = app
                .get_graph(&sel)
                .map_err(|e| anyhow::anyhow!(err_msg(&e)))?
                .ok_or_else(|| anyhow::anyhow!(t!("cli-node-not-found")))?;
            let root = view_root_id(&app, &sel)?;
            let sort = if id_sort {
                text::SortMode::Id
            } else if unfinished_first {
                text::SortMode::Status
            } else {
                text::SortMode::Name
            };
            let opts = text::TreeOpts {
                sort,
                skip_completed: no_checked,
                progress,
            };
            print!("{}", text::tree_string_opts(&g, root, color, &today, opts));
        }
        Commands::Ls { node } => {
            let app = open_app(db)?;
            match node.as_deref() {
                None => {
                    let mut graphs = app.roots()?;
                    graphs.sort_by(|a, b| {
                        let an = a
                            .all_ids()
                            .first()
                            .and_then(|i| a.get(*i))
                            .map(|n| n.name.clone())
                            .unwrap_or_default();
                        let bn = b
                            .all_ids()
                            .first()
                            .and_then(|i| b.get(*i))
                            .map(|n| n.name.clone())
                            .unwrap_or_default();
                        text::natural_cmp(&an, &bn)
                    });
                    for g in graphs {
                        let id = *g.all_ids().first().unwrap();
                        println!("{}", text::node_line(&g, id, color, &today));
                    }
                }
                Some("all") => {
                    // list every node, roots marked with '*'
                    let rows = app.all_nodes().map_err(|e| anyhow::anyhow!(err_msg(&e)))?;
                    let root_ids: std::collections::HashSet<i64> = app
                        .roots()?
                        .iter()
                        .filter_map(|g| g.all_ids().first().copied())
                        .collect();
                    for row in rows {
                        let mark = if root_ids.contains(&row.id) { "*" } else { " " };
                        if let Ok(Some(g)) = app.get_graph(&row.id.to_string()) {
                            println!("{mark}{}", text::node_line(&g, row.id, color, &today));
                        }
                    }
                }
                Some(sel) => {
                    let g = app
                        .get_graph(sel)
                        .map_err(|e| anyhow::anyhow!(err_msg(&e)))?
                        .ok_or_else(|| anyhow::anyhow!(t!("cli-node-not-found")))?;
                    let id = view_root_id(&app, sel)?;
                    let mut children: Vec<NodeId> =
                        g.get(id).map(|n| n.children.clone()).unwrap_or_default();
                    children.sort_by(|a, b| {
                        text::natural_cmp(
                            &g.get(*a).map(|n| n.name.clone()).unwrap_or_default(),
                            &g.get(*b).map(|n| n.name.clone()).unwrap_or_default(),
                        )
                    });
                    for c in children {
                        println!("{}", text::node_line(&g, c, color, &today));
                    }
                }
            }
        }
        Commands::Find { text: query } => {
            let app = open_app(db)?;
            let rows = app.find(&query).map_err(|e| anyhow::anyhow!(err_msg(&e)))?;
            for row in rows {
                if let Ok(Some(g)) = app.get_graph(&row.id.to_string()) {
                    println!("{}", text::node_line(&g, row.id, color, &today));
                }
            }
        }
        Commands::Export { id_sort, node } => {
            let app = open_app(db)?;
            let sel = node.unwrap_or_else(|| today.clone());
            let g = app
                .get_graph(&sel)
                .map_err(|e| anyhow::anyhow!(err_msg(&e)))?
                .ok_or_else(|| anyhow::anyhow!(t!("cli-node-not-found")))?;
            let root = view_root_id(&app, &sel)?;
            let sort = if id_sort {
                text::SortMode::Id
            } else {
                text::SortMode::Name
            };
            print!("{}", text::export_lines(&g, root, sort));
        }
        Commands::Graph { node } => {
            let app = open_app(db)?;
            let sel = node.unwrap_or_else(|| today.clone());
            let g = app
                .get_graph(&sel)
                .map_err(|e| anyhow::anyhow!(err_msg(&e)))?
                .ok_or_else(|| anyhow::anyhow!(t!("cli-node-not-found")))?;
            let root = view_root_id(&app, &sel)?;
            print!("{}", crate::graphviz::layout(&g, root).render());
        }
        Commands::Dot { node } => {
            let app = open_app(db)?;
            let sel = node.unwrap_or_else(|| today.clone());
            let g = app
                .get_graph(&sel)
                .map_err(|e| anyhow::anyhow!(err_msg(&e)))?
                .ok_or_else(|| anyhow::anyhow!(t!("cli-node-not-found")))?;
            let root = view_root_id(&app, &sel)?;
            print!("{}", crate::graphviz::to_dot(&g, root));
        }
        Commands::Move {
            node,
            origin,
            target,
        } => {
            let app = open_app(db)?;
            app.move_node(&node, &origin, &target)
                .map_err(|e| anyhow::anyhow!(err_msg(&e)))?;
        }
        Commands::Completions { shell } => {
            use clap::CommandFactory;
            let mut cmd = Cli::command();
            let name = cmd.get_name().to_string();
            clap_complete::generate(shell, &mut cmd, name, &mut std::io::stdout());
        }
        Commands::Backup { dest } => {
            let path = db.clone().unwrap_or_else(App::default_path);
            let app = open_app(db)?;
            let dest = dest.unwrap_or_else(|| {
                let mut p = path.clone().into_os_string();
                p.push(".bak");
                PathBuf::from(p)
            });
            app.store
                .backup_to(&dest)
                .map_err(|e| anyhow::anyhow!("{e}"))?;
            println!(
                "{}",
                t!("cli-backed-up", "dest" => dest.display().to_string())
            );
        }
        Commands::Theme { name } => {
            let app = open_app(db)?;
            let names: Vec<&'static str> = theme::theme_names().collect();
            match name {
                None => {
                    let current = theme::resolve(
                        std::env::var("GRIT_THEME").ok().as_deref(),
                        app.meta_get("theme").ok().flatten().as_deref(),
                    );
                    for n in &names {
                        if *n == current {
                            println!("{n} ({})", t!("cli-theme-current", "theme" => *n));
                        } else {
                            println!("{n}");
                        }
                    }
                }
                Some(n) => {
                    if theme::lookup(&n).is_none() {
                        anyhow::bail!(t!(
                            "cli-theme-unknown",
                            "name" => n.as_str(),
                            "list" => names.join(", ")
                        ));
                    }
                    app.meta_set("theme", &n)?;
                    println!("{}", t!("cli-theme-set", "theme" => n.as_str()));
                }
            }
        }
        Commands::Lsd => {
            let app = open_app(db)?;
            for g in app.date_nodes()? {
                let id = *g.all_ids().first().unwrap();
                println!("{}", text::node_line(&g, id, color, &today));
            }
        }
        Commands::Check { nodes } => {
            let app = open_app(db)?;
            for sel in &nodes {
                if let Err(e) = app.check(sel) {
                    return Err(anyhow::anyhow!(
                        t!("cli-couldnt-check", "err" => err_msg(&e))
                    ));
                }
            }
        }
        Commands::Uncheck { nodes } => {
            let app = open_app(db)?;
            for sel in &nodes {
                if let Err(e) = app.uncheck(sel) {
                    return Err(anyhow::anyhow!(
                        t!("cli-couldnt-uncheck", "err" => err_msg(&e))
                    ));
                }
            }
        }
        Commands::Link { origin, targets } => {
            let app = open_app(db)?;
            for t in &targets {
                if let Err(e) = app.link(&origin, t) {
                    eprintln!(
                        "{}",
                        t!("cli-couldnt-link", "origin" => origin.as_str(), "target" => t, "err" => err_msg(&e))
                    );
                }
            }
        }
        Commands::Unlink { origin, target } => {
            let app = open_app(db)?;
            app.unlink(&origin, &target)
                .map_err(|e| anyhow::anyhow!(err_msg(&e)))?;
        }
        Commands::Rename { node, name } => {
            let app = open_app(db)?;
            let name = name.join(" ");
            app.rename(&node, &name)
                .map_err(|e| anyhow::anyhow!(err_msg(&e)))?;
        }
        Commands::Alias { node_id, alias } => {
            let app = open_app(db)?;
            let id: i64 = node_id
                .parse()
                .map_err(|_| anyhow::anyhow!(t!("cli-selector-integer")))?;
            app.set_alias(id, Some(&alias))
                .map_err(|e| anyhow::anyhow!(err_msg(&e)))?;
        }
        Commands::Unalias { node_id } => {
            let app = open_app(db)?;
            let id: i64 = node_id
                .parse()
                .map_err(|_| anyhow::anyhow!(t!("cli-selector-integer")))?;
            app.set_alias(id, None)
                .map_err(|e| anyhow::anyhow!(err_msg(&e)))?;
        }
        Commands::Remove {
            recursive,
            verbose,
            nodes,
        } => {
            let app = open_app(db)?;
            let mut msgs: Vec<String> = Vec::new();
            let mut errs: Vec<String> = Vec::new();
            for sel in &nodes {
                if recursive {
                    match app.remove_node_recursive(sel) {
                        Ok(removed) => {
                            for n in removed {
                                msgs.push(t!("cli-removed", "name" => n.name, "id" => n.id));
                            }
                        }
                        Err(e) => {
                            errs.push(t!("cli-couldnt-remove", "sel" => sel, "err" => err_msg(&e)))
                        }
                    }
                } else {
                    match app.get_graph(sel) {
                        Ok(Some(g)) => {
                            let id = view_root_id(&app, sel).unwrap_or(0);
                            let line = text::node_line(&g, id, color, &today);
                            match app.remove_node(sel) {
                                Ok(orphans) => {
                                    msgs.push(format!("Removed: {line}"));
                                    for o in orphans {
                                        msgs.push(t!("cli-orphaned", "name" => o.name, "id" => o.id));
                                    }
                                }
                                Err(e) => {
                                    errs.push(format!("Couldn't remove {sel}: {}", err_msg(&e)))
                                }
                            }
                        }
                        Ok(None) => {
                            errs.push(t!("cli-couldnt-remove", "sel" => sel, "err" => t!("cli-node-not-found")))
                        }
                        Err(e) => errs.push(t!("cli-couldnt-remove", "sel" => sel, "err" => err_msg(&e))),
                    }
                }
            }
            if verbose {
                for m in &msgs {
                    println!("{m}");
                }
            }
            for e in &errs {
                eprintln!("{e}");
            }
        }
        Commands::Import {
            predecessor,
            root,
            filename,
        } => {
            let app = open_app(db)?;
            let reader: Box<dyn BufRead> = match &filename {
                None => Box::new(std::io::stdin().lock()),
                Some(f) => Box::new(BufReader::new(
                    std::fs::File::open(f).map_err(|e| anyhow::anyhow!("{e}"))?,
                )),
            };
            let trees = App::import_trees(reader).map_err(|e| anyhow::anyhow!(err_msg(&e)))?;
            let mut errs: Vec<String> = Vec::new();
            let mut trees_total = 0usize;
            let mut nodes_total = 0usize;
            for tree in &trees {
                let result = if root {
                    app.add_root_tree(tree)
                } else {
                    let parent = predecessor.clone().unwrap_or_else(|| today.clone());
                    app.add_child_tree(tree, &parent)
                };
                match result {
                    Ok(id) => {
                        if let Ok(Some(mut g)) = app.get_graph(&id.to_string()) {
                            g.sort_children_by_name();
                            print!("{}", text::tree_string(&g, id, color, &today));
                            trees_total += 1;
                            nodes_total += g.descendant_ids(id).len() + 1;
                        }
                    }
                    Err(e) => errs.push(t!("cli-couldnt-import-tree", "err" => err_msg(&e))),
                }
            }
            for e in &errs {
                eprintln!("{e}");
            }
            println!(
                "{}",
                t!("cli-imported", "trees" => trees_total, "nodes" => nodes_total)
            );
        }
        Commands::Ical { cmd } => match cmd {
            IcalCmd::Import { path } => {
                let app = open_app(db)?;
                let summary = if path == "-" {
                    let mut buf = String::new();
                    std::io::Read::read_to_string(&mut std::io::stdin(), &mut buf)?;
                    let mut s = crate::ical::ImportSummary::default();
                    crate::ical::import_str(&app, &buf, "<stdin>", &mut s);
                    s
                } else {
                    crate::ical::import_path(&app, std::path::Path::new(&path))
                        .map_err(|e| anyhow::anyhow!(err_msg(&e)))?
                };
                for w in &summary.warnings {
                    eprintln!("{}", t!("cli-warning", "msg" => w));
                }
                println!(
                    "{}",
                    t!(
                        "cli-ical-summary",
                        "created" => summary.created,
                        "updated" => summary.updated,
                        "unchanged" => summary.unchanged,
                        "skipped" => summary.skipped
                    )
                );
            }
        },
        Commands::Stat { node } => {
            let app = open_app(db)?;
            let g = app
                .get_graph(&node)
                .map_err(|e| anyhow::anyhow!(err_msg(&e)))?
                .ok_or_else(|| anyhow::anyhow!(t!("cli-node-not-found")))?;
            let id = view_root_id(&app, &node)?;
            let parents = g.get(id).map(|n| n.parents.len()).unwrap_or(0);
            let children = g.get(id).map(|n| n.children.len()).unwrap_or(0);
            if parents + children > 0 {
                print!("{}", text::neighbors_string(&g, id, color));
            }
            for line in text::stat_lines(&g, id) {
                println!("{line}");
            }
        }
    }
    Ok(())
}
