//! Plain-text rendering of the multitree, mirroring the Go `repr.go`:
//! tree indents (`├── └── │  `), dotted branch for multi-parent nodes
//! (`├··`), checkboxes `[ ] [~] [x] [*]` and natural sort of children.

use std::cmp::Ordering;

use chrono::TimeZone;

use crate::model::{DAY_START_OFFSET_HOURS, Graph, NodeId, Status};
use crate::{i18n, t};

const RESET: &str = "\x1b[0m";
const BOLD: &str = "\x1b[1m";
const CYAN: &str = "\x1b[36m";
const YELLOW: &str = "\x1b[33m";

/// Natural ordering: digit runs compare numerically, other runs
/// lexicographically; numbers sort before text. Equivalent in spirit to
/// `github.com/climech/naturalsort` used by the Go original.
pub fn natural_cmp(a: &str, b: &str) -> Ordering {
    let av: Vec<&str> = split_chunks(a);
    let bv: Vec<&str> = split_chunks(b);
    let an: Vec<bool> = av
        .iter()
        .map(|c| c.chars().next().expect("non-empty chunk").is_ascii_digit())
        .collect();
    let bn: Vec<bool> = bv
        .iter()
        .map(|c| c.chars().next().expect("non-empty chunk").is_ascii_digit())
        .collect();
    for i in 0..av.len().min(bv.len()) {
        match (an[i], bn[i]) {
            (true, true) => {
                let x = av[i].trim_start_matches('0');
                let y = bv[i].trim_start_matches('0');
                let ord = x.len().cmp(&y.len()).then_with(|| x.cmp(y));
                if ord != Ordering::Equal {
                    return ord;
                }
            }
            (true, false) => return Ordering::Less,
            (false, true) => return Ordering::Greater,
            (false, false) => {
                let ord = av[i].cmp(bv[i]);
                if ord != Ordering::Equal {
                    return ord;
                }
            }
        }
    }
    av.len().cmp(&bv.len())
}

fn split_chunks(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut prev_num: Option<bool> = None;
    for (i, c) in s.char_indices() {
        let is_num = c.is_ascii_digit();
        if let Some(p) = prev_num
            && p != is_num
        {
            out.push(&s[start..i]);
            start = i;
        }
        prev_num = Some(is_num);
    }
    if start < s.len() {
        out.push(&s[start..]);
    }
    out
}

/// Render `(id)` or `(id:alias)`.
pub fn id_label(node: &crate::model::Node) -> String {
    match &node.alias {
        Some(alias) => format!("({}:{})", node.id, alias),
        None => format!("({})", node.id),
    }
}

fn paint(color: bool, code: &str, s: &str) -> String {
    if color {
        format!("{code}{s}{RESET}")
    } else {
        s.to_string()
    }
}

/// How children are ordered when rendering a tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortMode {
    /// Natural sort on the name (upstream default).
    Name,
    /// By node id, i.e. creation order (upstream issue #23, PR #33 `-i`).
    Id,
    /// Inactive first, then in progress, then completed (PR #32 `-u`, status sort).
    Status,
}

/// Options for tree rendering (CLI `tree` flags, TUI toggles).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TreeOpts {
    /// ? (see source).
    pub sort: SortMode,
    /// `-C`: hide completed nodes (and their subtrees).
    pub skip_completed: bool,
    /// `--progress`: print completed nodes but prune their children (issue #31).
    pub progress: bool,
}

impl Default for TreeOpts {
    fn default() -> Self {
        TreeOpts {
            sort: SortMode::Name,
            skip_completed: false,
            progress: false,
        }
    }
}

/// One-line representation: `[x] Name (id:alias)`. Accent color is yellow
/// when any of the node's roots is today's date node, cyan otherwise; the
/// name is bold for roots — as in the Go `Node.String`.
pub fn node_line(g: &Graph, id: NodeId, color: bool, today: &str) -> String {
    let Some(n) = g.get(id) else {
        return String::new();
    };
    let status = g.status(id);
    let accent = if g
        .root_ids()
        .iter()
        .any(|&r| g.get(r).map(|x| x.name == today).unwrap_or(false))
    {
        YELLOW
    } else {
        CYAN
    };
    let name = if n.is_root() {
        paint(color, BOLD, &n.name)
    } else {
        n.name.clone()
    };
    format!(
        "{} {} {}",
        paint(color, accent, status.checkbox()),
        name,
        paint(color, accent, &id_label(n))
    )
}

/// Tree rendering rooted at `root_id`, as in the Go `Node.StringTree`.
/// Children must have been sorted beforehand (`Graph::sort_children_by_name`).
/// When the view root is a date node, `[x]` becomes `[*]` for nodes not
/// completed on that date (day starting at `DAY_START_OFFSET_HOURS`).
pub fn tree_string(g: &Graph, root_id: NodeId, color: bool, today: &str) -> String {
    tree_string_opts(g, root_id, color, today, TreeOpts::default())
}

/// Tree rendering with options (sort mode, hide completed, prune completed
/// subtrees). Children are (re)sorted per `opts.sort`.
pub fn tree_string_opts(
    g: &Graph,
    root_id: NodeId,
    color: bool,
    today: &str,
    opts: TreeOpts,
) -> String {
    let mut out = String::new();
    let view_root = g.get(root_id);
    let view_is_date = view_root.map(|r| r.is_date_node()).unwrap_or(false);
    let view_date = view_root.map(|r| r.name.clone()).unwrap_or_default();

    struct Ctx<'a> {
        g: &'a Graph,
        out: &'a mut String,
        color: bool,
        today: &'a str,
        view_is_date: bool,
        view_date: &'a str,
        opts: TreeOpts,
    }

    fn sorted_children(c: &Ctx, n: &crate::model::Node) -> Vec<NodeId> {
        let mut ch = n.children.clone();
        match c.opts.sort {
            SortMode::Name => ch.sort_by(|a, b| {
                natural_cmp(
                    &c.g.get(*a).map(|x| x.name.clone()).unwrap_or_default(),
                    &c.g.get(*b).map(|x| x.name.clone()).unwrap_or_default(),
                )
            }),
            SortMode::Id => ch.sort_unstable(),
            SortMode::Status => {
                let rank = |id: NodeId| -> u8 {
                    match c.g.status(id) {
                        Status::Inactive => 0,
                        Status::InProgress => 1,
                        Status::Completed => 2,
                    }
                };
                // stable sort keeping previous order within a status
                let mut with_rank: Vec<(u8, usize, NodeId)> = ch
                    .iter()
                    .enumerate()
                    .map(|(i, &c)| (rank(c), i, c))
                    .collect();
                with_rank.sort_by_key(|&(r, i, _)| (r, i));
                ch = with_rank.into_iter().map(|(_, _, c)| c).collect();
            }
        }
        ch
    }

    fn walk(c: &mut Ctx, id: NodeId, stack: &mut Vec<bool>) {
        let Some(n) = c.g.get(id) else { return };
        if c.opts.skip_completed && c.g.status(id) == Status::Completed && !stack.is_empty() {
            return;
        }
        let mut line = String::new();
        if !stack.is_empty() {
            for &v in &stack[..stack.len() - 1] {
                line.push_str(if v { " │  " } else { "    " });
            }
            let more = stack[stack.len() - 1];
            let mut branch = if more { " ├──" } else { " └──" };
            if n.parents.len() > 1 {
                branch = if more { " ├··" } else { " └··" };
            }
            line.push_str(branch);
        }
        c.out.push_str(&line);

        let mut node_str = node_line(c.g, id, c.color, c.today);
        if c.view_is_date && !n.is_completed_on_date(c.view_date, DAY_START_OFFSET_HOURS) {
            node_str = node_str.replacen("[x]", "[*]", 1);
        }
        c.out.push_str(&node_str);
        c.out.push('\n');

        let children = sorted_children(c, n);
        // --progress: a completed node is printed but its subtree is pruned
        let prune = c.opts.progress && c.g.status(id) == Status::Completed;
        if !children.is_empty() && !prune {
            for (i, ch) in children.iter().enumerate() {
                stack.push(i < children.len() - 1);
                walk(c, *ch, stack);
                stack.pop();
            }
        }
    }

    let mut stack = Vec::new();
    let mut ctx = Ctx {
        g,
        out: &mut out,
        color,
        today,
        view_is_date,
        view_date: &view_date,
        opts,
    };
    walk(&mut ctx, root_id, &mut stack);
    out
}

/// Exports the tree rooted at `root_id` as tab-indented lines (the inverse of
/// `import`; upstream issue #36). Children are sorted per `sort`. A node with
/// several parents appears once under each parent path.
pub fn export_lines(g: &Graph, root_id: NodeId, sort: SortMode) -> String {
    let mut out = String::new();
    fn walk(g: &Graph, id: NodeId, depth: usize, sort: SortMode, out: &mut String) {
        let Some(n) = g.get(id) else { return };
        out.push_str(&"\t".repeat(depth));
        out.push_str(&n.name);
        out.push('\n');
        let mut ch = n.children.clone();
        match sort {
            SortMode::Name => ch.sort_by(|a, b| {
                natural_cmp(
                    &g.get(*a).map(|x| x.name.clone()).unwrap_or_default(),
                    &g.get(*b).map(|x| x.name.clone()).unwrap_or_default(),
                )
            }),
            SortMode::Id => ch.sort_unstable(),
            SortMode::Status => {
                let rank = |id: NodeId| -> u8 {
                    match g.status(id) {
                        Status::Inactive => 0,
                        Status::InProgress => 1,
                        Status::Completed => 2,
                    }
                };
                ch.sort_by_key(|c| rank(*c));
            }
        }
        for c in ch {
            walk(g, c, depth + 1, sort, out);
        }
    }
    walk(g, root_id, 0, sort, &mut out);
    out
}

/// Neighborhood map of a node, as in the Go `Node.StringNeighbors`:
/// `(45) ───┐` / `(150) ──┴─── (123) ──┬── (124)` …
pub fn neighbors_string(g: &Graph, id: NodeId, color: bool) -> String {
    let Some(n) = g.get(id) else {
        return String::new();
    };
    let pids: Vec<String> = n.parents.iter().map(|p| format!("({p})")).collect();
    let cids: Vec<String> = n.children.iter().map(|c| format!("({c})")).collect();
    let maxlen = pids.iter().map(|s| s.chars().count()).max().unwrap_or(0);
    let padleft = |s: &str| " ".repeat(maxlen.saturating_sub(s.chars().count())) + s;

    let mut out = String::new();
    let mut left;
    if pids.is_empty() {
        left = 0;
    } else if pids.len() == 1 {
        out.push_str(&format!("{} ──── ", padleft(&pids[0])));
        left = maxlen + 6;
    } else {
        for (i, p) in pids.iter().enumerate() {
            let connector = if i == 0 {
                " ───┐\n"
            } else if i == pids.len() - 1 {
                " ───┴─── "
            } else {
                " ───┤\n"
            };
            out.push_str(&format!("{}{}", padleft(p), connector));
        }
        left = maxlen + 9;
    }
    let id_str = format!("({id})");
    left += id_str.chars().count();
    out.push_str(&paint(color, CYAN, &id_str));

    if cids.len() == 1 {
        out.push_str(&format!(" ──── {}\n", cids[0]));
    } else if cids.len() > 1 {
        let spaces = " ".repeat(left);
        for (i, c) in cids.iter().enumerate() {
            if i == 0 {
                out.push_str(&format!(" ───┬─── {c}\n"));
            } else if i == cids.len() - 1 {
                out.push_str(&format!("{spaces}    └─── {c}\n"));
            } else {
                out.push_str(&format!("{spaces}    ├─── {c}\n"));
            }
        }
    } else {
        out.push('\n');
    }
    out
}

/// `stat` fields for a node: status with leaf progress, counts, timestamps.
pub fn stat_lines(g: &Graph, id: NodeId) -> Vec<String> {
    let Some(n) = g.get(id) else { return vec![] };
    let status = g.status(id);
    let leaves = g.leaf_ids(id);
    let done = leaves
        .iter()
        .filter(|&&l| g.get(l).map(|x| x.is_completed()).unwrap_or(false))
        .count();
    let total = leaves.len();
    let mut status_str = i18n::status_name(status);
    if total > 0 {
        status_str += &format!(" ({done}/{total})");
    }
    let mut lines = vec![
        t!("stat-id", "id" => n.id),
        t!("stat-name", "name" => n.name.clone()),
        t!("stat-status", "status" => status_str),
        t!("stat-parents", "count" => n.parents.len()),
        t!("stat-children", "count" => n.children.len()),
    ];
    if let Some(alias) = &n.alias {
        lines.push(t!("stat-alias", "alias" => alias));
    }
    lines.push(t!(
        "stat-created",
        "ts" => chrono::Local
            .timestamp_opt(n.created, 0)
            .single()
            .map(|ts| ts.format("%Y-%m-%d %H:%M:%S").to_string())
            .unwrap_or_default()
    ));
    if let Some(c) = n.completed {
        lines.push(t!(
            "stat-checked",
            "ts" => chrono::Local
                .timestamp_opt(c, 0)
                .single()
                .map(|ts| ts.format("%Y-%m-%d %H:%M:%S").to_string())
                .unwrap_or_default()
        ));
    }
    lines
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::model::Node;

    #[test]
    fn natural_sort() {
        let mut v = vec!["ex. 10", "ex. 2", "ex. 1", "Chapter 2", "Chapter 10", "abc"];
        v.sort_by(|a, b| natural_cmp(a, b));
        assert_eq!(
            v,
            vec!["Chapter 2", "Chapter 10", "abc", "ex. 1", "ex. 2", "ex. 10"]
        );
        assert_eq!(natural_cmp("a2", "a10"), Ordering::Less);
        assert_eq!(natural_cmp("a02", "a2"), Ordering::Equal);
        assert_eq!(natural_cmp("a", "a1"), Ordering::Less);
    }

    fn sample_graph() -> Graph {
        let mut g = Graph::new();
        for (id, name) in [
            (1, "2020-11-10"),
            (2, "Call Dad"),
            (3, "Do the laundry"),
            (4, "Take out the trash"),
            (5, "Get groceries"),
            (6, "Bread"),
            (7, "Milk"),
            (8, "Eggs"),
        ] {
            g.add_node(Node::new(id, name));
        }
        g.link(1, 2).unwrap();
        g.link(1, 3).unwrap();
        g.link(1, 4).unwrap();
        g.link(1, 5).unwrap();
        g.link(5, 6).unwrap();
        g.link(5, 7).unwrap();
        g.link(5, 8).unwrap();
        g.sort_children_by_name();
        g
    }

    #[test]
    fn tree_rendering() {
        use chrono::TimeZone;
        let mut g = sample_graph();
        // completed on 2020-11-10 at noon local -> stays [x] when viewing that date
        let day = chrono::NaiveDate::parse_from_str("2020-11-10", "%Y-%m-%d").unwrap();
        let noon = chrono::Local
            .from_local_datetime(&day.and_hms_opt(12, 0, 0).unwrap())
            .unwrap();
        g.get_mut(4).unwrap().completed = Some(noon.timestamp());
        let s = tree_string(&g, 1, false, "2020-11-10");
        let expected = "[~] 2020-11-10 (1)\n ├──[ ] Call Dad (2)\n ├──[ ] Do the laundry (3)\n ├──[ ] Get groceries (5)\n │   ├──[ ] Bread (6)\n │   ├──[ ] Eggs (8)\n │   └──[ ] Milk (7)\n └──[x] Take out the trash (4)\n";
        assert_eq!(s, expected);
    }

    #[test]
    fn tree_dotted_multi_parent_and_star() {
        let mut g = Graph::new();
        for (id, name) in [(1, "2020-11-10"), (2, "task"), (9, "root"), (3, "shared")] {
            g.add_node(Node::new(id, name));
        }
        g.link(1, 2).unwrap();
        g.link(2, 3).unwrap();
        g.link(9, 3).unwrap(); // 3 has two parents -> dotted
        g.sort_children_by_name();
        let s = tree_string(&g, 1, false, "2020-11-10");
        assert!(s.contains(" └··[ ] shared (3)"), "got:\n{s}");
        // completed on another date -> [*]
        g.get_mut(2).unwrap().completed = Some(1_600_000_000); // 2020-09-13, not 2020-11-10
        let s = tree_string(&g, 1, false, "2020-11-10");
        assert!(s.contains("[*] task (2)"), "got:\n{s}");
    }

    #[test]
    fn neighbors_rendering() {
        let mut g = Graph::new();
        for (id, name) in [(10, "ch"), (45, "read"), (75, "work"), (46, "ex")] {
            g.add_node(Node::new(id, name));
        }
        g.link(10, 45).unwrap();
        g.link(75, 45).unwrap();
        g.link(45, 46).unwrap();
        let s = neighbors_string(&g, 45, false);
        assert!(s.contains("(10) ───┐"), "got:\n{s}");
        assert!(s.contains("(75) ───┴─── (45)"), "got:\n{s}");
        assert!(s.contains("(45) ──── (46)"), "got:\n{s}");
    }
}

#[cfg(test)]
mod tests_opts {
    use super::*;
    use crate::model::Node;

    fn g() -> Graph {
        let mut g = Graph::new();
        // note: the root is NOT a date name, since date names are reserved on import
        for (id, name) in [(1, "root"), (2, "zz"), (3, "aa"), (4, "mm"), (5, "child")] {
            g.add_node(Node::new(id, name));
        }
        g.link(1, 2).unwrap();
        g.link(1, 3).unwrap();
        g.link(1, 4).unwrap();
        g.link(4, 5).unwrap();
        g
    }

    #[test]
    fn sort_modes() {
        let mut g = g();
        g.sort_children(SortMode::Name);
        assert_eq!(g.get(1).unwrap().children, vec![3, 4, 2]); // aa, mm, zz
        g.sort_children(SortMode::Id);
        assert_eq!(g.get(1).unwrap().children, vec![2, 3, 4]);
        // status: complete node 3 -> it goes last
        g.get_mut(3).unwrap().completed = Some(1);
        g.sort_children(SortMode::Status);
        assert_eq!(g.get(1).unwrap().children, vec![2, 4, 3]);
    }

    #[test]
    fn skip_completed_and_progress() {
        let mut g = g();
        // complete "mm" (4) and its child 5
        g.get_mut(4).unwrap().completed = Some(1);
        g.get_mut(5).unwrap().completed = Some(1);
        let opts = TreeOpts {
            skip_completed: true,
            ..Default::default()
        };
        let s = tree_string_opts(&g, 1, false, "2020-11-10", opts);
        assert!(!s.contains("mm"), "got:\n{s}");
        assert!(!s.contains("child"), "got:\n{s}");
        assert!(s.contains("aa"));
        // progress: mm shown but child pruned
        let opts = TreeOpts {
            progress: true,
            ..Default::default()
        };
        let s = tree_string_opts(&g, 1, false, "2020-11-10", opts);
        assert!(s.contains("mm (4)"), "got:\n{s}");
        assert!(!s.contains("child"), "got:\n{s}");
    }

    #[test]
    fn export_roundtrip() {
        let mut g = g();
        g.sort_children_by_name();
        let exported = export_lines(&g, 1, SortMode::Name);
        assert_eq!(exported, "root\n\taa\n\tmm\n\t\tchild\n\tzz\n");
        // re-import gives an equivalent tree
        let trees = crate::app::parse_import(std::io::Cursor::new(exported.as_bytes())).unwrap();
        assert_eq!(trees.len(), 1);
        assert_eq!(trees[0].name, "root");
        assert_eq!(trees[0].children.len(), 3);
        assert_eq!(trees[0].children[1].children[0].name, "child");
    }
}
