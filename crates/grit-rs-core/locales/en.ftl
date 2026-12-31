# grit-rs — English messages (reference locale, also the fallback).

## ----- errors (app layer) -----
err-invalid-selector = invalid selector
err-invalid-selector-detail = invalid selector: { $sel }
err-node-not-found = node does not exist
err-parent-not-found = parent does not exist
err-reserved-name = { $name } is a reserved name
err-date-rename = date nodes cannot be renamed
err-link-target-not-found = link target does not exist
err-link-origin-not-found = link origin does not exist
err-link-not-found = link does not exist
err-target-not-found = target does not exist
err-alias-exists = alias already exists
err-read = read error: { $err }
err-line = line { $line }: { $err }
err-line-reserved = line { $line }: { $name } is a reserved name

## ----- errors (store / model layer) -----
err-node-not-found-id = node does not exist: { $id }
err-store-link-not-found = link does not exist: { $origin } -> { $dest }
err-store-corrupt = corrupt database: { $detail }
err-store-version = database version { $version } is not supported by this version of grit-rs
err-store-invalid-name = invalid name: { $detail }
err-link-exists = link already exists
err-link-cycle = cycles are not allowed
err-link-diamond = diamonds are not allowed
err-link-unroot-date = cannot unroot date node
err-link-self = cannot link a node to itself
err-link-unknown = invalid link
err-name-reserved = name is reserved
err-name-empty = invalid node name (empty name)
err-name-too-long = invalid node name (name too long)
err-alias-empty = invalid alias (empty)
err-alias-too-long = invalid alias (too long)
err-date-name-empty = invalid date node name: empty string
err-date-name = invalid date node name: { $date }
err-date-name-conflict = “{ $date }” already exists as a task, not as a date root
err-date-range = invalid date range: { $from }..{ $to }

## ----- CLI messages -----
cli-node-not-found = Node does not exist
cli-theme-current = current: { $theme }
cli-theme-set = theme saved: { $theme }
cli-theme-unknown = unknown theme "{ $name }" (available: { $list })
cli-couldnt-check = Couldn't check node: { $err }
cli-couldnt-uncheck = Couldn't uncheck node: { $err }
cli-couldnt-link = Couldn't create link ({ $origin }) -> ({ $target }): { $err }
cli-selector-integer = Selector must be an integer
cli-removed = Removed: { $name } ({ $id })
cli-orphaned = Orphaned: { $name } ({ $id })
cli-couldnt-remove = Couldn't remove { $sel }: { $err }
cli-couldnt-import-tree = Couldn't import tree: { $err }
cli-imported = Imported { $trees ->
    [one] 1 tree
   *[other] { $trees } trees
} ({ $nodes ->
    [one] 1 node
   *[other] { $nodes } nodes
})
cli-backed-up = backed up to { $dest }
cli-warning = warning: { $msg }
cli-ical-summary = ical import: { $created } created, { $updated } updated, { $unchanged } unchanged, { $skipped } skipped

## ----- iCal import warnings -----
ical-path-error = { $path }: { $err }
ical-symlink = { $path }: symlink not followed
ical-no-ics = { $path }: no .ics file
ical-unreadable = { $source }: unreadable: { $err }
ical-dir-unreadable = { $dir }: directory unreadable
ical-file-limit = { $dir }: { $max } .ics files limit reached
ical-too-large = { $source }: skipped, larger than { $max } bytes
ical-recurring = { $source }: "{ $name }" ({ $uid }): RRULE/RDATE not supported, imported as a single task

## ----- stat output (text.rs) -----
stat-id = ID: { $id }
stat-name = Name: { $name }
stat-status = Status: { $status }
stat-parents = Parents: { $count }
stat-children = Children: { $count }
stat-alias = Alias: { $alias }
stat-created = Created: { $ts }
stat-checked = Checked: { $ts }
status-completed = completed
status-in-progress = in progress
status-inactive = inactive

## ----- TUI: header / panes -----
tui-sort =  sort:{ $mode }{ $hidden }
tui-sort-hidden =  -done
tui-hint-help-quit =  ?: help  q: quit
tui-filter = filter: { $f }
tui-undated-roots = ── undated roots ──
tui-tree-title =  tree 
tui-tree-title-filter =  tree (filter: { $f }) 
tui-graph-title =  graph of ({ $root }) — j/k: node  ←/→/PgUp/PgDn: pan  a: all  i: ids  space: check  Enter: tree  w/Esc: back 
tui-stat-title =  stat 
tui-parents = parents: { $list }
tui-children = children: { $list }
tui-calendar-title =  calendar — { $month } { $year } 
# Jours fériés légaux français (core::holidays) — noms affichés dans le titre
# du calendrier quand le curseur tombe sur une fête.
holiday-newyear = New Year's Day
holiday-easter-monday = Easter Monday
holiday-labour-day = Labour Day
holiday-victory-1945 = Victory 1945
holiday-ascension = Ascension Day
holiday-pentecost-monday = Whit Monday
holiday-national-day = National Day
holiday-assumption = Assumption
holiday-all-saints = All Saints' Day
holiday-armistice = Armistice Day
holiday-christmas = Christmas
# Royaume-Uni (bank holidays Angleterre & Pays de Galles)
holiday-good-friday = Good Friday
holiday-uk-early-may = Early May bank holiday
holiday-uk-spring-bank = Spring bank holiday
holiday-uk-summer-bank = Summer bank holiday
holiday-boxing-day = Boxing Day
# États-Unis (fêtes fédérales)
holiday-us-mlk = Martin Luther King Day
holiday-us-presidents = Presidents Day
holiday-us-memorial = Memorial Day
holiday-us-juneteenth = Juneteenth
holiday-us-independence = Independence Day
holiday-us-labor = Labor Day
holiday-us-columbus = Columbus Day
holiday-us-veterans = Veterans Day
holiday-us-thanksgiving = Thanksgiving
# Japon (国民の祝日)
holiday-jp-coming-of-age = Coming of Age Day
holiday-jp-national-foundation = National Foundation Day
holiday-jp-emperors-birthday = Emperor's Birthday
holiday-jp-vernal-equinox = Vernal Equinox Day
holiday-jp-showa = Shōwa Day
holiday-jp-constitution = Constitution Memorial Day
holiday-jp-greenery = Greenery Day
holiday-jp-childrens = Children's Day
holiday-jp-marine = Marine Day
holiday-jp-mountain = Mountain Day
holiday-jp-respect-aged = Respect for the Aged Day
holiday-jp-autumnal-equinox = Autumnal Equinox Day
holiday-jp-sports = Sports Day
holiday-jp-culture = Culture Day
holiday-jp-labor-thanksgiving = Labor Thanksgiving Day
# Pays du réglage « fêtes » (indépendant de la langue de l'interface)
country-france = France
country-uk = United Kingdom
country-us = United States
country-japan = Japan
tui-agenda-title =  agenda — { $count ->
    [one] 1 day
   *[other] { $count } days
} from { $date } 
tui-agenda-today = today
tui-agenda-tomorrow = tomorrow
tui-agenda-yesterday = yesterday
tui-agenda-empty =  no task in the next 30 days 
tui-confirm-title =  confirm 
tui-confirm-yn = y: yes   n/Esc: no
tui-help-title =  help — shortcuts 
tui-dates-title =  dates (Enter: pick, Esc: back) 
tui-palette-title =  palette 

## ----- TUI: footer hints -----
tui-hint-tree =  Tab: mod  BackTab: pane  click: pick date/task  j/k: nav  h/l: fold/unfold  space: check  a/A: add  r: rename  e: alias  L/u/m: links  g/w: graph  S: settings  c: calendar  C: checked  O: sort  d/D: delete  i: import  t/T: dates  ,/.: day  s: stat  v: view  /: filter  :: palette  ?: help  q: quit 
tui-hint-calendar =  calendar :  arrows/hjkl: ±1d/±7d  [/]: ±1 month  t: today  W: mon/sun  Enter or click: load the day (target if a link is armed)  a: add  Esc: tree pane 
tui-hint-agenda =  agenda :  j/k/arrows: selection  Enter or click: load the day (target if a link is armed)  Esc: tree pane 

## ----- TUI: help body -----
tui-help-sec-nav = Navigation
tui-help-sec-tasks = Tasks
tui-help-sec-edit = Editing
tui-help-sec-links = Links & move
tui-help-sec-views = Views & panes
tui-help-sec-cal = Calendar & agenda
tui-help-sec-misc = Misc
tui-help-nav-move = move
tui-help-nav-top = top / bottom
tui-help-nav-page = page down / up
tui-help-nav-pane = switch pane (tree → calendar → agenda)
tui-help-nav-mod = cycle mod: dashboard → graph → settings
tui-help-task-check = check / uncheck (auto propagation)
tui-help-task-hide = hide / show checked tasks
tui-help-task-sort = sort: name → id → status
tui-help-task-filter = filter
tui-help-edit-add = add a child / a root
tui-help-edit-rename = rename
tui-help-edit-alias = alias (empty = remove)
tui-help-edit-del = delete / delete recursively (with confirmation)
tui-help-edit-import = import an indented-lines file
tui-help-edit-cursor = text fields: move the cursor, delete at cursor (no need to clear the field)
tui-help-link-l = arm a link from the selection — Enter on the target applies it
tui-help-link-u = arm an unlink — Enter on the target applies it
tui-help-link-m = arm a move — Enter on the new parent applies it
tui-help-view-fold = fold / unfold
tui-help-view-graph = graph view of the sub-DAG (fig2 style)
tui-help-view-dates = date list / today / previous / next day
tui-help-view-node = view a node (id, date or alias)
tui-help-view-stat = stat pane
tui-help-view-click = click a calendar date or agenda row = load that day's tree
tui-help-cal-move = ±1 day / ±7 days
tui-help-cal-month = ±1 month
tui-help-cal-today = today
tui-help-cal-week = week start: monday / sunday (persisted)
tui-help-cal-enter = load the day
tui-help-cal-add = add a task under this day
tui-help-cal-agenda = agenda: select a day, Enter loads it (30-day window)
tui-help-misc-palette = command palette
tui-help-misc-theme = cycle TUI theme (p)
tui-help-misc-reload = reload
tui-help-misc-help = this help
tui-help-misc-cancel = cancel
tui-help-misc-quit = quit
tui-help-note-multi = multi-parent nodes are linked with dotted lines (··)
tui-help-note-star = [*] = task completed on a day other than the displayed date
tui-help-note-armed = when a link/unlink/move is armed (L/u/m), Enter on a date (calendar, agenda or date list) applies it to that date

## ----- TUI: pane names, palette labels -----
focus-tree = tree
focus-calendar = calendar
focus-agenda = agenda
tui-mod-dashboard = dashboard
tui-mod-graph = graph
tui-mod-settings = settings
pal-add-child = add child (a)
pal-add-root = add root (A)
pal-rename = rename (r)
pal-alias = set alias (e)
pal-check = check
pal-uncheck = uncheck
pal-link = link from selected (L)
pal-unlink = unlink from selected (u)
pal-move = move selected to new parent (m)
pal-hide-completed = toggle hide completed (C)
pal-sort-mode = cycle sort mode: name/id/status (O)
pal-graph-view = graph view of selection (w)
pal-delete = delete (d)
pal-delete-recursive = delete recursive (D)
pal-import = import file (i)
pal-view-node = view node... (v)
pal-today = view today (T)
pal-dates = pick date (t)
pal-stat = toggle stat panel (s)
pal-filter = filter... (/)
pal-reload = reload (R)
pal-calendar = calendar pane (c)
pal-agenda = agenda pane (Tab)
pal-theme = cycle TUI theme (p) — current: { $theme }
pal-help = help (?)
pal-quit = quit (q)

## ----- TUI: prompts, confirms, messages -----
tui-welcome = welcome to grit-rs — ? for help
tui-prompt-add-child = new child task:
tui-prompt-add-due = due date (YYYY-MM-DD, empty to skip):
tui-prompt-add-at = meeting start (YYYY-MM-DDTHH:MM, empty to skip):
tui-prompt-add-until = meeting end (same day, empty to skip):
tui-prompt-add-category = category (empty to skip):
tui-prompt-add-root = new root:
tui-prompt-rename = new name:
tui-prompt-alias = alias (empty to remove):
tui-prompt-import = file to import (indented lines):
tui-prompt-view = view node (id, YYYY-MM-DD date or alias):
tui-prompt-filter = filter (empty to show all):
tui-prompt-filter-short = filter:
tui-confirm-delete = delete node ({ $id }) ? its children will be orphaned
tui-confirm-delete-recursive = delete ({ $id }) and its whole subtree?
tui-reloaded = reloaded
tui-theme-changed = theme: { $theme }
tui-reloaded-db = reloaded from the database
tui-checked = checked ({ $id })
tui-unchecked = unchecked ({ $id })
tui-collapsed = collapsed ({ $id })
tui-expanded = expanded ({ $id })
tui-added = added ({ $id }) { $name }
tui-added-root = added root ({ $id }) { $name }
tui-renamed = renamed ({ $id }) -> { $name }
tui-alias-set = alias of ({ $id }) set
tui-imported = imported { $count ->
    [one] 1 tree
   *[other] { $count } trees
}
tui-removed = removed { $count ->
    [one] 1 node
   *[other] { $count } nodes
} from ({ $id })
tui-armed-link = link from ({ $id }) — Enter on target, Esc to cancel
tui-armed-unlink = unlink from ({ $id }) — Enter on target, Esc to cancel
tui-armed-move = move ({ $node }) from { $origin } — Enter on new parent, Esc to cancel
tui-origin-root = root
tui-done = done: { $armed } -> ({ $target })
tui-graph-view-info = graph view of ({ $root }) — w/Esc: back, Enter: view in the tree
tui-graph-view-info-all = graph view of the whole database — w/Esc: back, Enter: view in the tree
tui-graph-title-all =  graph of the whole database — j/k: node  ←/→/PgUp/PgDn: pan  a: sub-DAG  i: ids  space: check  Enter: tree  w/Esc: back 
tui-graph-title-ids =  graph of ({ $root }) [ids] — j/k: node  ←/→/PgUp/PgDn: pan  a: all  i: names  space: check  Enter: tree  w/Esc: back 
tui-graph-title-all-ids =  graph of the whole database [ids] — j/k: node  ←/→/PgUp/PgDn: pan  a: sub-DAG  i: names  space: check  Enter: tree  w/Esc: back 
tui-graph-show-all-on = showing the whole database — a: back to sub-DAG
tui-graph-show-all-off = showing sub-DAG of ({ $root }) — a: whole database
tui-graph-ids-only-on = showing node IDs only — i: full names
tui-graph-ids-only-off = showing full names — i: IDs only
tui-view = view: { $sel }
tui-sort-info = sort: { $mode }
tui-checked-hidden = checked tasks hidden
tui-checked-shown = checked tasks shown
tui-select-task-not-date = select a task, not the date node
tui-new-task-for-date = new task for { $date }:

## ----- months (1-12) and weekdays (0=Monday .. 6=Sunday) -----
month-1 = January
month-2 = February
month-3 = March
month-4 = April
month-5 = May
month-6 = June
month-7 = July
month-8 = August
month-9 = September
month-10 = October
month-11 = November
month-12 = December
day-0 = Mo
day-1 = Tu
day-2 = We
day-3 = Th
day-4 = Fr
day-5 = Sa
day-6 = Su

# --- Settings view (S / :settings) ---
tui-settings-title = Settings
tui-settings-hint = j/k: navigate · Enter/space/←/→: change · Esc/q/S: back
tui-set-theme = Theme
tui-set-lang = Language
tui-set-db = Database file
tui-set-backup = Back up database
tui-set-weekstart = Week starts
tui-set-hide = Hide completed
tui-set-sort = Sort
tui-set-pane = Bottom pane
tui-set-holidays = Public holidays
tui-set-holiday-country = Holidays country
tui-val-on = on
tui-val-off = off
tui-val-monday = Monday
tui-val-sunday = Sunday
tui-val-sort-name = name
tui-val-sort-id = id (creation order)
tui-val-sort-status = status
tui-val-agenda = agenda
tui-val-stat = stat
tui-lang-changed = language: { $lang }
tui-backup-done = backup written to { $path }
pal-settings = settings (S)
tui-help-misc-settings = settings (S)
tui-help-graph-keys = in graph (w): c fold · f open only · a whole DB · i ids only · L/u/m armed · click/drag
cli-doctor-ok = database OK: multitree invariants hold (no cycle, no diamond, no dangling link)
cli-doctor-problem = problem: { $problem }
err-store-readonly = database is open read-only: writes are rejected
err-backend-unsupported = unknown storage backend: { $backend }
tui-set-backend = Storage backend
tui-set-readonly = Read-only
tui-prompt-db = Database file (applied at next launch):
tui-cfg-saved = saved in config: { $key } = { $value } (applied at next launch)
cli-migrated = migrated { $nodes } nodes to backend "{ $backend }" ({ $dest })

# issue #62 — declared/due link roles & [X,Y] interval
role-declared = declared
role-due = due
role-occurrence = occurrence
role-start = start
role-end = end
err-link-role-cardinality = a task can have at most one declaration date and one due date
err-link-instant-cardinality = a task can have at most one start instant and one end instant
err-link-date-order = declaration date { $x } must not be after due date { $y }
err-link-calendar-role = declared/due roles require a calendar date, not an instant: { $date }
err-link-instant-role = start/end roles require a sub-day instant: { $date }
err-link-meeting-day = meeting start { $x } and end { $y } must be on the same day
err-link-meeting-order = meeting start { $x } must not be after end { $y }
err-add-due-day = due date must be an exact YYYY-MM-DD day: { $date }
err-add-meeting-pair = meeting start and end must be provided together
err-category-parent-date = a category must be attached to a date root
err-category-name-conflict = “{ $name }” already exists and is not a category
err-link-role-invalid = invalid link role: { $role }
tui-agenda-ongoing = including { $count } ongoing
tui-agenda-due-mark = (due)
tui-agenda-meeting = meeting
tui-agenda-due-at = (due { $date })
cli-stat-dates = dates: { $list }
