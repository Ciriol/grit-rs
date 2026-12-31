//! Plugin CLI « core » : les commandes historique de grit-rs (add, tree, ls,
//! check, link, move, import, backup, graph, …), implémentées contre grit-rs-core.

use std::io::{BufRead, BufReader};
use std::path::PathBuf;

use clap::{ArgMatches, Command, FromArgMatches, Subcommand};
use grit_rs_core::app::{AddOptions, App};
use grit_rs_core::date::today_or_utc;
use grit_rs_core::model::{GritGraphExt, LinkRole, NodeId};
use grit_rs_core::plugin::{CliPlugin, PluginError};
use grit_rs_core::t;
use grit_rs_core::text;

use super::super::{color_on, err_msg, view_root_id};

#[derive(Subcommand)]
/// Historical grit CLI commands.
pub enum CoreCommands {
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
        /// Exact YYYY-MM-DD due date
        #[arg(long = "due", conflicts_with = "root")]
        due: Option<String>,
        /// Meeting start instant (requires --until)
        #[arg(long = "at", conflicts_with = "root", requires = "until")]
        at: Option<String>,
        /// Meeting end instant (requires --at)
        #[arg(long = "until", conflicts_with = "root", requires = "at")]
        until: Option<String>,
        /// Reusable category under the selected date parent
        #[arg(long = "category", conflicts_with = "root")]
        category: Option<String>,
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
        /// Target node selector (default: today).
        node: Option<String>,
    },
    /// List children of the selected node (default: roots); `all` lists every node
    #[command(alias = "list")]
    Ls {
        /// Target node selector (default: roots).
        node: Option<String>,
    },
    /// Search nodes by name (case-insensitive substring)
    #[command(alias = "search")]
    Find {
        /// Search text.
        text: String,
    },
    /// Export the tree rooted at node (default: today) as indented lines
    Export {
        #[arg(short = 'i', long = "id-sort")]
        /// Sort children by id instead of name.
        id_sort: bool,
        /// Target node selector (default: today).
        node: Option<String>,
    },
    /// Print the sub-DAG rooted at node (default: today) as an ASCII layered graph
    Graph {
        /// Target node selector (default: today).
        node: Option<String>,
    },
    /// Print Graphviz DOT for the sub-DAG rooted at node (default: today);
    /// `all` exports the whole database (e.g. to open it in graph-tui)
    Dot {
        /// Target node selector (default: today); `all` = whole database.
        node: Option<String>,
    },
    /// Export the graph in graph-tui's native `.gtui` JSON format (default:
    /// today); `all` exports the whole database → `grit-rs gtui all > g.gtui`
    Gtui {
        /// Target node selector (default: today); `all` = whole database.
        node: Option<String>,
    },
    /// Move a node from one parent to another
    #[command(alias = "mv")]
    Move {
        /// Node to move.
        node: String,
        /// Link origin.
        origin: String,
        /// Link target.
        target: String,
    },
    /// Generate shell completions
    Completions {
        /// Target shell.
        shell: clap_complete::Shell,
    },
    /// Hot-backup the database with SQLite's online backup API
    Backup {
        /// Destination file (default: <db>.bak)
        dest: Option<PathBuf>,
    },
    /// Audit the whole database: multitree invariants (cycles, diamonds,
    /// dangling links) — see `grit_rs_core::model::Graph::check_invariants`
    Doctor,
    /// Migrate the database to another storage backend
    /// (e.g. `grit-rs migrate --to-backend flat --to-db tasks.json`)
    Migrate {
        /// Target backend (sqlite, flat).
        #[arg(long)]
        to_backend: String,
        /// Target database file/URL.
        #[arg(long)]
        to_db: PathBuf,
    },
    /// List all date nodes
    #[command(name = "lsd", alias = "list-dates")]
    Lsd,
    /// Mark node(s) as completed
    Check {
        /// Node selectors to check.
        nodes: Vec<String>,
    },
    /// Revert node status to inactive
    Uncheck {
        /// Node selectors to uncheck.
        nodes: Vec<String>,
    },
    /// Create links from ORIGIN to TARGETS
    Link {
        /// Link origin.
        origin: String,
        /// Link targets.
        targets: Vec<String>,
        /// Role when ORIGIN is a date: `declared`, `due`, `occurrence`, `start` or `end`.
        /// Default: `due` if the target already has a declaration, else `declared`;
        /// instants default to `start`, then `end`.
        #[arg(long = "role", value_parser = ["declared", "due", "occurrence", "start", "end"])]
        role: Option<String>,
    },
    /// Remove an existing link between two nodes
    Unlink {
        /// Link origin.
        origin: String,
        /// Link target.
        target: String,
    },
    /// Rename a node
    Rename {
        /// Node selector.
        node: String,
        /// New name (words joined).
        name: Vec<String>,
    },
    /// Create an alias
    Alias {
        /// Node id.
        node_id: String,
        /// Alias to set.
        alias: String,
    },
    /// Remove an alias
    Unalias {
        /// Node id.
        node_id: String,
    },
    /// Remove node(s)
    #[command(alias = "rm")]
    Remove {
        #[arg(short = 'r', long = "recursive")]
        /// Delete recursively.
        recursive: bool,
        #[arg(short = 'v', long = "verbose")]
        /// Print each removed node.
        verbose: bool,
        /// Node selectors.
        nodes: Vec<String>,
    },
    /// Import trees from indented lines
    Import {
        #[arg(short = 'p', long = "predecessor", conflicts_with = "root")]
        /// Predecessor to attach the node to (default: today).
        predecessor: Option<String>,
        #[arg(short = 'r', long = "root")]
        /// Create a root node.
        root: bool,
        /// File containing tab-indented lines (default: stdin)
        filename: Option<String>,
    },
    /// Display node information
    Stat {
        /// Node selector.
        node: String,
    },
}

/// Plugin exposing the core CLI commands.
pub struct CoreCliPlugin;

impl CliPlugin for CoreCliPlugin {
    fn name(&self) -> &'static str {
        "cli-core"
    }
    fn commands(&self) -> Vec<Command> {
        CoreCommands::augment_subcommands(Command::new("grit-rs"))
            .get_subcommands()
            .cloned()
            .collect()
    }
    fn run(&self, app: &App, root: &Command, matches: &ArgMatches) -> Result<(), PluginError> {
        run_core(app, root, matches)
    }
}

fn run_core(
    app: &App,
    root: &clap::Command,
    matches: &clap::ArgMatches,
) -> Result<(), PluginError> {
    let color = color_on();
    let cmd = CoreCommands::from_arg_matches(matches)?;
    let today = today_or_utc();
    match cmd {
        CoreCommands::Add {
            predecessor,
            root,
            alias,
            due,
            at,
            until,
            category,
            name,
        } => {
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
                .map_err(|e| PluginError::Msg(err_msg(&e)))?;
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
                let options = AddOptions {
                    due,
                    at,
                    until,
                    category,
                };
                let (id, pid) = app
                    .add_child_with_options(&name, &parent, options)
                    .map_err(|e| PluginError::Msg(err_msg(&e)))?;
                if let Some(alias) = &alias {
                    app.set_alias(id, Some(alias))
                        .map_err(|e| PluginError::Msg(err_msg(&e)))?;
                }
                let child = alias_label(id);
                let child = if color {
                    format!("\x1b[36m{child}\x1b[0m")
                } else {
                    child
                };
                println!("({pid}) -> {child}");
            }
        }
        CoreCommands::Tree {
            id_sort,
            unfinished_first,
            no_checked,
            progress,
            node,
        } => {
            let sel = node.unwrap_or_else(|| today.clone());
            let g = app
                .get_graph(&sel)
                .map_err(|e| PluginError::Msg(err_msg(&e)))?
                .ok_or_else(|| PluginError::Msg(t!("cli-node-not-found")))?;
            let root = view_root_id(app, &sel)?;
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
        CoreCommands::Ls { node } => {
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
                        let id = *g.all_ids().first().expect("date node has a root id");
                        println!("{}", text::node_line(&g, id, color, &today));
                    }
                }
                Some("all") => {
                    // list every node, roots marked with '*'
                    let rows = app.all_nodes().map_err(|e| PluginError::Msg(err_msg(&e)))?;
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
                        .map_err(|e| PluginError::Msg(err_msg(&e)))?
                        .ok_or_else(|| PluginError::Msg(t!("cli-node-not-found")))?;
                    let id = view_root_id(app, sel)?;
                    let mut children: Vec<NodeId> = g.children(id).to_vec();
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
        CoreCommands::Find { text: query } => {
            let rows = app
                .find(&query)
                .map_err(|e| PluginError::Msg(err_msg(&e)))?;
            for row in rows {
                if let Ok(Some(g)) = app.get_graph(&row.id.to_string()) {
                    println!("{}", text::node_line(&g, row.id, color, &today));
                }
            }
        }
        CoreCommands::Export { id_sort, node } => {
            let sel = node.unwrap_or_else(|| today.clone());
            let g = app
                .get_graph(&sel)
                .map_err(|e| PluginError::Msg(err_msg(&e)))?
                .ok_or_else(|| PluginError::Msg(t!("cli-node-not-found")))?;
            let root = view_root_id(app, &sel)?;
            let sort = if id_sort {
                text::SortMode::Id
            } else {
                text::SortMode::Name
            };
            print!("{}", text::export_lines(&g, root, sort));
        }
        CoreCommands::Graph { node } => {
            let sel = node.unwrap_or_else(|| today.clone());
            let g = app
                .get_graph(&sel)
                .map_err(|e| PluginError::Msg(err_msg(&e)))?
                .ok_or_else(|| PluginError::Msg(t!("cli-node-not-found")))?;
            let root = view_root_id(app, &sel)?;
            print!("{}", grit_rs_core::graphviz::layout(&g, root).render());
        }
        CoreCommands::Dot { node } => {
            if node.as_deref() == Some("all") {
                let g = app
                    .full_graph()
                    .map_err(|e| PluginError::Msg(err_msg(&e)))?;
                print!("{}", grit_rs_core::graphviz::to_dot_full(&g));
            } else {
                let sel = node.unwrap_or_else(|| today.clone());
                let g = app
                    .get_graph(&sel)
                    .map_err(|e| PluginError::Msg(err_msg(&e)))?
                    .ok_or_else(|| PluginError::Msg(t!("cli-node-not-found")))?;
                let root = view_root_id(app, &sel)?;
                print!("{}", grit_rs_core::graphviz::to_dot(&g, root));
            }
        }
        CoreCommands::Gtui { node } => {
            if node.as_deref() == Some("all") {
                let g = app
                    .full_graph()
                    .map_err(|e| PluginError::Msg(err_msg(&e)))?;
                print!("{}", grit_rs_core::gtui::to_gtui_full(&g));
            } else {
                let sel = node.unwrap_or_else(|| today.clone());
                let g = app
                    .get_graph(&sel)
                    .map_err(|e| PluginError::Msg(err_msg(&e)))?
                    .ok_or_else(|| PluginError::Msg(t!("cli-node-not-found")))?;
                let root = view_root_id(app, &sel)?;
                print!("{}", grit_rs_core::gtui::to_gtui(&g, root));
            }
        }
        CoreCommands::Move {
            node,
            origin,
            target,
        } => {
            app.move_node(&node, &origin, &target)
                .map_err(|e| PluginError::Msg(err_msg(&e)))?;
        }
        CoreCommands::Completions { shell } => {
            let mut cmd = root.clone();
            let name = cmd.get_name().to_string();
            clap_complete::generate(shell, &mut cmd, name, &mut std::io::stdout());
        }
        CoreCommands::Backup { dest } => {
            let path = app.db_path().to_path_buf();

            let dest = dest.unwrap_or_else(|| {
                let mut p = path.clone().into_os_string();
                p.push(".bak");
                PathBuf::from(p)
            });
            app.store
                .backup_to(&dest)
                .map_err(|e| PluginError::Msg(e.to_string()))?;
            println!(
                "{}",
                t!("cli-backed-up", "dest" => dest.display().to_string())
            );
        }
        CoreCommands::Migrate { to_backend, to_db } => {
            let g = app
                .full_graph()
                .map_err(|e| PluginError::Msg(err_msg(&e)))?;
            let uids: Vec<(i64, String)> = g
                .all_ids()
                .into_iter()
                .filter_map(|id| app.store.get_node_uid(id).ok().flatten().map(|u| (id, u)))
                .collect();
            let meta = app
                .store
                .meta_all()
                .map_err(|e| PluginError::Msg(e.to_string()))?;
            let n_nodes = g.all_ids().len();
            let target = grit_rs_core::config::BackendConfig {
                backend: to_backend.clone(),
                db: to_db.clone(),
                readonly: false,
            };
            let dst = grit_rs_core::app::App::open_backend(&target)
                .map_err(|e| PluginError::Msg(err_msg(&e)))?;
            dst.store
                .replace_all(&g, &uids, &meta)
                .map_err(|e| PluginError::Msg(e.to_string()))?;
            println!(
                "{}",
                t!(
                    "cli-migrated",
                    "nodes" => n_nodes.to_string(),
                    "backend" => to_backend.as_str(),
                    "dest" => to_db.display().to_string()
                )
            );
        }
        CoreCommands::Doctor => {
            let g = app
                .full_graph()
                .map_err(|e| PluginError::Msg(err_msg(&e)))?;
            let problems = g.check_invariants();
            if problems.is_empty() {
                println!("{}", t!("cli-doctor-ok"));
            } else {
                for p in &problems {
                    println!("{}", t!("cli-doctor-problem", "problem" => p.clone()));
                }
            }
        }
        CoreCommands::Lsd => {
            for name in app.date_node_names()? {
                let graph = app
                    .get_graph(&name)?
                    .ok_or_else(|| PluginError::Msg(t!("cli-node-not-found")))?;
                let id = view_root_id(app, &name)?;
                println!("{}", text::node_line(&graph, id, color, &today));
            }
        }
        CoreCommands::Check { nodes } => {
            for sel in &nodes {
                if let Err(e) = app.check(sel) {
                    return Err(PluginError::Msg(
                        t!("cli-couldnt-check", "err" => err_msg(&e)),
                    ));
                }
            }
        }
        CoreCommands::Uncheck { nodes } => {
            for sel in &nodes {
                if let Err(e) = app.uncheck(sel) {
                    return Err(PluginError::Msg(
                        t!("cli-couldnt-uncheck", "err" => err_msg(&e)),
                    ));
                }
            }
        }
        CoreCommands::Link {
            origin,
            targets,
            role,
        } => {
            let role = match role.as_deref() {
                None => None,
                Some(s) => match LinkRole::parse(s) {
                    Some(r) => Some(r),
                    None => {
                        return Err(PluginError::Msg(t!("err-link-role-invalid", "role" => s)));
                    }
                },
            };
            for t in &targets {
                if let Err(e) = app.link_with_role(&origin, t, role) {
                    eprintln!(
                        "{}",
                        t!("cli-couldnt-link", "origin" => origin.as_str(), "target" => t, "err" => err_msg(&e))
                    );
                }
            }
        }
        CoreCommands::Unlink { origin, target } => {
            app.unlink(&origin, &target)
                .map_err(|e| PluginError::Msg(err_msg(&e)))?;
        }
        CoreCommands::Rename { node, name } => {
            let name = name.join(" ");
            app.rename(&node, &name)
                .map_err(|e| PluginError::Msg(err_msg(&e)))?;
        }
        CoreCommands::Alias { node_id, alias } => {
            let id: i64 = node_id
                .parse()
                .map_err(|_| PluginError::Msg(t!("cli-selector-integer")))?;
            app.set_alias(id, Some(&alias))
                .map_err(|e| PluginError::Msg(err_msg(&e)))?;
        }
        CoreCommands::Unalias { node_id } => {
            let id: i64 = node_id
                .parse()
                .map_err(|_| PluginError::Msg(t!("cli-selector-integer")))?;
            app.set_alias(id, None)
                .map_err(|e| PluginError::Msg(err_msg(&e)))?;
        }
        CoreCommands::Remove {
            recursive,
            verbose,
            nodes,
        } => {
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
                            let id = view_root_id(app, sel).unwrap_or(0);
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
        CoreCommands::Import {
            predecessor,
            root,
            filename,
        } => {
            let reader: Box<dyn BufRead> = match &filename {
                None => Box::new(std::io::stdin().lock()),
                Some(f) => Box::new(BufReader::new(
                    std::fs::File::open(f).map_err(|e| PluginError::Msg(e.to_string()))?,
                )),
            };
            let trees = App::import_trees(reader).map_err(|e| PluginError::Msg(err_msg(&e)))?;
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
        CoreCommands::Stat { node } => {
            let g = app
                .get_graph(&node)
                .map_err(|e| PluginError::Msg(err_msg(&e)))?
                .ok_or_else(|| PluginError::Msg(t!("cli-node-not-found")))?;
            let id = view_root_id(app, &node)?;
            let parents = g.parents(id).len();
            let children = g.children(id).len();
            if parents + children > 0 {
                print!("{}", text::neighbors_string(&g, id, color));
            }
            for line in text::stat_lines(&g, id) {
                println!("{line}");
            }
            // issue #62 : dates déclarée/échéance du nœud (rôles de liens).
            if let Ok(roots) = app.date_parents_of(&node)
                && !roots.is_empty()
            {
                let list = roots
                    .iter()
                    .map(|(d, r)| match r {
                        Some(role) => format!("{} {d}", grit_rs_core::i18n::t(role.label_key())),
                        None => d.clone(),
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                println!("{}", t!("cli-stat-dates", "list" => list));
            }
        }
    }
    Ok(())
}
