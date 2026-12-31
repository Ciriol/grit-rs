#!/usr/bin/env python3
"""Génère les pages du site grit-rs (site/{en,fr,ja}/index.html) à partir du
contenu trilingue ci-dessous. Outil de dev : le site déployé est 100 % statique.

Usage : python3 scripts/site_build.py
"""
import html
import pathlib

ROOT = pathlib.Path(__file__).resolve().parent.parent
SITE = ROOT / "site"

PANELS = ["dashboard", "tree", "calendar", "agenda", "graph", "settings", "help", "palette"]
BRANDING_ASSETS = [
    "favicon.svg",
    "favicon-32.png",
    "grit-mark.svg",
    "grit-logo-reverse.svg",
    "grit-social-card.png",
    "grit-palette.css",
]

CONTENT = {
    "en": {
        "title": "grit-rs — multitree task manager (TUI + CLI)",
        "description": "grit-rs: a multitree personal task manager with a ratatui TUI and a CLI, backed by SQLite. English, Français, 日本語.",
        "nav_panels": "Panels",
        "nav_commands": "Commands",
        "nav_install": "Install",
        "hero_tagline": "Structured momentum — a multitree personal task manager with ratatui TUI + CLI, backed by SQLite.",
        "hero_pitch": ("Tasks can have several parents at once (a multitree DAG) without ever being "
                       "duplicated: check a task once and it is done everywhere. Dates are first-class "
                       "nodes, so a task can live under a day, and intervals [X,Y] span periods. "
                       "Storage stays compatible with the original Go grit."),
        "btn_github": "★ GitHub",
        "btn_crates": "crates.io",
        "alt_dashboard": "grit-rs TUI dashboard: tree, agenda and calendar panes",
        "features_title": "Features",
        "features": [
            ("Multitree, not a tree",
             "A task can have multiple parents. Invariants are enforced: no cycles, no diamonds, "
             "no dangling links (grit-rs doctor audits the whole base)."),
            ("3-pane TUI",
             "Tree + agenda + calendar with vim keys, one-key check, cross-links, mouse support "
             "and overlay mods: graph and settings."),
            ("Calendar & holidays",
             "Legal holidays for France, UK, US and Japan (国民の祝日) with Nerd Font icons and "
             "colors; declared/due link roles and [X,Y] interval queries."),
            ("Graph views",
             "Layered sub-DAG or whole-database graph, ids-only labels, click to select, "
             "drag to pan, fold/unfold subtrees."),
            ("CLI & interop",
             "Full command line, iCal import (VTODO/VEVENT), Graphviz DOT and .gtui exports, "
             "shell completions, hot backup, doctor."),
            ("i18n built in",
             "Interface in English, Français and 日本語 (Mozilla Fluent). The holiday country "
             "is a separate setting, independent from the UI language."),
        ],
        "panels_title": "Panels",
        "panels": [
            ("dashboard", "<strong>Dashboard</strong> — tree, agenda and calendar at a glance"),
            ("tree", "<strong>Tree + stat</strong> — the task tree with the stat pane below"),
            ("calendar", "<strong>Calendar</strong> — month grid with legal holidays (icon + color)"),
            ("agenda", "<strong>Agenda</strong> — 30-day window, dated rows and undated roots"),
            ("graph", "<strong>Graph</strong> — the whole database as a layered DAG"),
            ("settings", "<strong>Settings</strong> — theme, language, holiday country, week start…"),
            ("help", "<strong>Help</strong> — built-in key binding reference (?)"),
            ("palette", "<strong>Palette</strong> — command palette (:)"),
        ],
        "commands_title": "Commands",
        "cli_title": "CLI reference",
        "cli_rows": [
            ("grit-rs / tui", "open the TUI on today's tree"),
            ("add [-p PRED|-r] [-a ALIAS] NAME…", "new task (under PRED, default today) / root / alias"),
            ("tree [NODE] · ls [NODE|all] · find TEXT", "browse and search"),
            ("check / uncheck NODE…", "check / uncheck (automatic propagation)"),
            ("link ORIGIN TARGETS… · unlink · move", "cross-links and moves between parents"),
            ("rename NODE NAME… · alias ID ALIAS", "rename, set an alias"),
            ("remove [-r] NODE…", "delete (recursively with -r)"),
            ("import [FILE] · export [NODE]", "indented-lines import / export"),
            ("ical import FILE|DIR", "iCal import: VTODO/VEVENT → tasks under their DUE/DTSTART date"),
            ("graph [NODE] · dot [NODE|all] · gtui [NODE|all]", "graph exports: ASCII, Graphviz DOT, .gtui"),
            ("stat NODE", "node info: neighbors, status, progress, dates"),
            ("doctor", "audit multitree invariants (cycles, diamonds, dangling links)"),
            ("backup [DEST]", "hot SQLite backup (default <db>.bak)"),
            ("--db PATH · --lang en|fr|ja · --readonly", "global options (env: GRIT_DB, GRIT_LANG…)"),
        ],
        "keys_title": "TUI key bindings",
        "key_rows": [
            ("j/k, ↑/↓", "navigate"),
            ("space / x", "check / uncheck"),
            ("a / A", "add a child / a root"),
            ("r · e", "rename · alias (empty = remove)"),
            ("L / u / m then Enter", "arm a link / unlink / move, apply on the target"),
            ("g / w", "graph mod (sub-DAG or whole base with a)"),
            ("Tab · BackTab / c", "cycle mods (dashboard → graph → settings) · cycle panes"),
            ("S", "settings view"),
            ("t · T · , / .", "date list · today · previous / next day"),
            ("C · O · / · : · s", "hide completed · sort · filter · palette · stat"),
            ("mouse click", "pick a calendar date, an agenda row or a tree task"),
            ("? · q", "help · quit"),
        ],
        "commands_note": "Full reference in the repository: docs/commands.md and docs/tui.md.",
        "install_title": "Install",
        "install_intro": "Requires Rust ≥ 1.89 (MSRV). A Nerd Font is recommended for the TUI icons.",
        "install_cargo_label": "From crates.io",
        "install_source_label": "From source",
        "install_notes": [
            "Database: SQLite at ~/.config/grit/graph.db (override with --db / GRIT_DB).",
            "Storage compatible with the original Go grit — same file, same schema.",
            "Interface language: --lang / GRIT_LANG, or the settings view (S).",
        ],
        "footer_text": "grit-rs — Rust reimplementation of climech/grit · site deployed with GitHub Actions · screenshots generated by crates/grit-rs-tui/examples/screenshot.rs",
    },
    "fr": {
        "title": "grit-rs — gestionnaire de tâches multitree (TUI + CLI)",
        "description": "grit-rs : gestionnaire de tâches personnel multitree avec TUI ratatui et CLI, adossé à SQLite. English, Français, 日本語.",
        "nav_panels": "Panels",
        "nav_commands": "Commandes",
        "nav_install": "Installation",
        "hero_tagline": "Structured momentum — un gestionnaire de tâches personnel multitree avec TUI ratatui + CLI, adossé à SQLite.",
        "hero_pitch": ("Une tâche peut avoir plusieurs parents à la fois (DAG multitree) sans jamais "
                       "être dupliquée : on la coche une fois et elle est faite partout. Les dates sont "
                       "des nœuds à part entière : une tâche peut vivre sous un jour, et les intervalles "
                       "[X,Y] couvrent des périodes. Le stockage reste compatible avec le grit Go d'origine."),
        "btn_github": "★ GitHub",
        "btn_crates": "crates.io",
        "alt_dashboard": "Tableau de bord TUI grit-rs : panels arbre, agenda et calendrier",
        "features_title": "Fonctionnalités",
        "features": [
            ("Multitree, pas un arbre",
             "Une tâche peut avoir plusieurs parents. Les invariants sont garantis : pas de cycles, "
             "pas de diamants, pas de liens pendants (grit-rs doctor audite toute la base)."),
            ("TUI 3 panels",
             "Arbre + agenda + calendrier, touches vim, cochage en une touche, liens croisés, "
             "souris, et mods superposés : graphe et réglages."),
            ("Calendrier & fêtes",
             "Jours fériés légaux France, Royaume-Uni, États-Unis et Japon (国民の祝日) avec icônes "
             "Nerd Font et couleurs ; rôles de liens déclaré/échéance et requêtes d'intervalles [X,Y]."),
            ("Vues graphe",
             "Graphe en couches du sous-DAG ou de toute la base, labels ids seuls, clic pour "
             "sélectionner, glisser pour panorer, plier/déplier les sous-arbres."),
            ("CLI & interop",
             "Ligne de commande complète, import iCal (VTODO/VEVENT), exports Graphviz DOT et .gtui, "
             "complétions shell, backup à chaud, doctor."),
            ("i18n intégré",
             "Interface en English, Français et 日本語 (Mozilla Fluent). Le pays des fêtes est un "
             "réglage séparé, indépendant de la langue de l'interface."),
        ],
        "panels_title": "Panels",
        "panels": [
            ("dashboard", "<strong>Tableau de bord</strong> — arbre, agenda et calendrier d'un coup d'œil"),
            ("tree", "<strong>Arbre + stat</strong> — l'arbre des tâches avec le panel stat en dessous"),
            ("calendar", "<strong>Calendrier</strong> — grille du mois avec jours fériés (icône + couleur)"),
            ("agenda", "<strong>Agenda</strong> — fenêtre de 30 jours, lignes datées et racines sans date"),
            ("graph", "<strong>Graphe</strong> — toute la base en DAG en couches"),
            ("settings", "<strong>Réglages</strong> — thème, langue, pays des fêtes, début de semaine…"),
            ("help", "<strong>Aide</strong> — référence des touches intégrée (?)"),
            ("palette", "<strong>Palette</strong> — palette de commandes (:)"),
        ],
        "commands_title": "Commandes",
        "cli_title": "Référence CLI",
        "cli_rows": [
            ("grit-rs / tui", "ouvre le TUI sur l'arbre du jour"),
            ("add [-p PRED|-r] [-a ALIAS] NAME…", "nouvelle tâche (sous PRED, défaut aujourd'hui) / racine / alias"),
            ("tree [NODE] · ls [NODE|all] · find TEXT", "naviguer et chercher"),
            ("check / uncheck NODE…", "cocher / décocher (propagation automatique)"),
            ("link ORIGIN TARGETS… · unlink · move", "liens croisés et déplacements entre parents"),
            ("rename NODE NAME… · alias ID ALIAS", "renommer, poser un alias"),
            ("remove [-r] NODE…", "supprimer (récursivement avec -r)"),
            ("import [FILE] · export [NODE]", "import / export de lignes indentées"),
            ("ical import FILE|DIR", "import iCal : VTODO/VEVENT → tâches sous leur date DUE/DTSTART"),
            ("graph [NODE] · dot [NODE|all] · gtui [NODE|all]", "exports graphe : ASCII, Graphviz DOT, .gtui"),
            ("stat NODE", "infos nœud : voisins, statut, progression, dates"),
            ("doctor", "audit des invariants multitree (cycles, diamants, liens pendants)"),
            ("backup [DEST]", "backup SQLite à chaud (défaut <db>.bak)"),
            ("--db PATH · --lang en|fr|ja · --readonly", "options globales (env : GRIT_DB, GRIT_LANG…)"),
        ],
        "keys_title": "Touches du TUI",
        "key_rows": [
            ("j/k, ↑/↓", "naviguer"),
            ("space / x", "cocher / décocher"),
            ("a / A", "ajouter un enfant / une racine"),
            ("r · e", "renommer · alias (vide = supprimer)"),
            ("L / u / m puis Enter", "armer un lien / unlink / move, appliquer sur la cible"),
            ("g / w", "mod graphe (sous-DAG ou toute la base avec a)"),
            ("Tab · BackTab / c", "cycler les mods (dashboard → graph → settings) · cycler les panels"),
            ("S", "vue réglages"),
            ("t · T · , / .", "liste des dates · aujourd'hui · jour précédent / suivant"),
            ("C · O · / · : · s", "masquer terminées · tri · filtre · palette · stat"),
            ("clic souris", "choisir une date du calendrier, une ligne d'agenda ou une tâche"),
            ("? · q", "aide · quitter"),
        ],
        "commands_note": "Référence complète dans le dépôt : docs/commands.md et docs/tui.md.",
        "install_title": "Installation",
        "install_intro": "Nécessite Rust ≥ 1.89 (MSRV). Une Nerd Font est recommandée pour les icônes du TUI.",
        "install_cargo_label": "Depuis crates.io",
        "install_source_label": "Depuis les sources",
        "install_notes": [
            "Base : SQLite dans ~/.config/grit/graph.db (surcharge avec --db / GRIT_DB).",
            "Stockage compatible avec le grit Go d'origine — même fichier, même schéma.",
            "Langue de l'interface : --lang / GRIT_LANG, ou la vue réglages (S).",
        ],
        "footer_text": "grit-rs — réimplémentation Rust de climech/grit · site déployé avec GitHub Actions · captures générées par crates/grit-rs-tui/examples/screenshot.rs",
    },
    "ja": {
        "title": "grit-rs — マルチツリー・タスクマネージャー (TUI + CLI)",
        "description": "grit-rs: ratatui TUI と CLI を備えたマルチツリー・パーソナルタスクマネージャー。SQLite バックエンド。English, Français, 日本語。",
        "nav_panels": "パネル",
        "nav_commands": "コマンド",
        "nav_install": "インストール",
        "hero_tagline": "Structured momentum — マルチツリー・パーソナルタスクマネージャー。ratatui TUI + CLI、SQLite バックエンド。",
        "hero_pitch": ("タスクは複数の親を同時に持てます（マルチツリーDAG）。重複なく、"
                       "一度チェックすればどこでも完了になります。日付は一級のノードなので、"
                       "タスクをある日の下に置いたり、[X,Y] の区間で期間を表現できます。"
                       "ストレージはオリジナルの Go 版 grit と互換です。"),
        "btn_github": "★ GitHub",
        "btn_crates": "crates.io",
        "alt_dashboard": "grit-rs TUI ダッシュボード: ツリー、アジェンダ、カレンダーのパネル",
        "features_title": "機能",
        "features": [
            ("ツリーではなくマルチツリー",
             "タスクは複数の親を持てます。不変条件を保証: 循環なし、ダイアモンドなし、"
             "ぶら下がりリンクなし（grit-rs doctor が全体を監査）。"),
            ("3ペイン TUI",
             "ツリー + アジェンダ + カレンダー。vim キー、ワンキーチェック、クロスリンク、"
             "マウス対応、グラフと設定のオーバーレイmod。"),
            ("カレンダーと祝日",
             "フランス・イギリス・アメリカ・日本の法定祝日（国民の祝日）をNerd Fontアイコン"
             "と色で表示。宣言日/期日のリンクロールと [X,Y] 区間クエリ。"),
            ("グラフ表示",
             "サブDAGまたはデータベース全体のレイヤードグラフ。IDのみラベル、"
             "クリックで選択、ドラッグでパン、サブツリーの折り畳み。"),
            ("CLI と相互運用",
             "フルコマンドライン、iCalインポート（VTODO/VEVENT）、Graphviz DOT と .gtui エクスポート、"
             "シェル補完、ホットバックアップ、doctor。"),
            ("組み込み i18n",
             "インターフェースは English、Français、日本語（Mozilla Fluent）。"
             "祝日の国はUI言語とは別の設定です。"),
        ],
        "panels_title": "パネル",
        "panels": [
            ("dashboard", "<strong>ダッシュボード</strong> — ツリー、アジェンダ、カレンダーを一望"),
            ("tree", "<strong>ツリー + stat</strong> — タスクツリーと下部のstatパネル"),
            ("calendar", "<strong>カレンダー</strong> — 月表示と法定祝日（アイコン＋色）"),
            ("agenda", "<strong>アジェンダ</strong> — 30日間のウィンドウ、日付行と日付なしルート"),
            ("graph", "<strong>グラフ</strong> — データベース全体をレイヤードDAGで表示"),
            ("settings", "<strong>設定</strong> — テーマ、言語、祝日の国、週の始まり…"),
            ("help", "<strong>ヘルプ</strong> — 内蔵キーバインド参照（?）"),
            ("palette", "<strong>パレット</strong> — コマンドパレット（:）"),
        ],
        "commands_title": "コマンド",
        "cli_title": "CLI リファレンス",
        "cli_rows": [
            ("grit-rs / tui", "今日のツリーでTUIを開く"),
            ("add [-p PRED|-r] [-a ALIAS] NAME…", "新規タスク（PREDの下、デフォルトは今日）/ ルート / エイリアス"),
            ("tree [NODE] · ls [NODE|all] · find TEXT", "閲覧と検索"),
            ("check / uncheck NODE…", "チェック / 解除（自動伝播）"),
            ("link ORIGIN TARGETS… · unlink · move", "親の間のクロスリンクと移動"),
            ("rename NODE NAME… · alias ID ALIAS", "リネーム、エイリアス設定"),
            ("remove [-r] NODE…", "削除（-r で再帰的）"),
            ("import [FILE] · export [NODE]", "インデント行のインポート / エクスポート"),
            ("ical import FILE|DIR", "iCalインポート: VTODO/VEVENT → DUE/DTSTART の日の下にタスク"),
            ("graph [NODE] · dot [NODE|all] · gtui [NODE|all]", "グラフエクスポート: ASCII、Graphviz DOT、.gtui"),
            ("stat NODE", "ノード情報: 隣接、ステータス、進捗、日付"),
            ("doctor", "マルチツリー不変条件の監査（循環・ダイアモンド・ぶら下がりリンク）"),
            ("backup [DEST]", "SQLite ホットバックアップ（デフォルト <db>.bak）"),
            ("--db PATH · --lang en|fr|ja · --readonly", "グローバルオプション（環境変数: GRIT_DB, GRIT_LANG…）"),
        ],
        "keys_title": "TUI キーバインド",
        "key_rows": [
            ("j/k, ↑/↓", "移動"),
            ("space / x", "チェック / 解除"),
            ("a / A", "子 / ルートを追加"),
            ("r · e", "リネーム · エイリアス（空で削除）"),
            ("L / u / m の後 Enter", "リンク / 解除 / 移動を待機し、ターゲットで適用"),
            ("g / w", "グラフmod（a でデータベース全体）"),
            ("Tab · BackTab / c", "mod切替（ダッシュボード → グラフ → 設定）· ペイン切替"),
            ("S", "設定ビュー"),
            ("t · T · , / .", "日付リスト · 今日 · 前日 / 翌日"),
            ("C · O · / · : · s", "完了を隠す · ソート · フィルター · パレット · stat"),
            ("マウスクリック", "カレンダーの日付、アジェンダ行、ツリーのタスクを選択"),
            ("? · q", "ヘルプ · 終了"),
        ],
        "commands_note": "完全なリファレンスはリポジトリの docs/commands.md と docs/tui.md にあります。",
        "install_title": "インストール",
        "install_intro": "Rust ≥ 1.89（MSRV）が必要。TUIのアイコンには Nerd Font を推奨します。",
        "install_cargo_label": "crates.io から",
        "install_source_label": "ソースから",
        "install_notes": [
            "データベース: ~/.config/grit/graph.db の SQLite（--db / GRIT_DB で変更可能）。",
            "オリジナルの Go 版 grit とストレージ互換 — 同じファイル、同じスキーマ。",
            "UI言語: --lang / GRIT_LANG、または設定ビュー（S）。",
        ],
        "footer_text": "grit-rs — climech/grit のRust再実装 · GitHub Actions でデプロイ · スクリーンショットは crates/grit-rs-tui/examples/screenshot.rs 生成",
    },
}

TEMPLATE = """<!DOCTYPE html>
<html lang="{lang}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title>
<meta name="description" content="{description}">
<link rel="canonical" href="https://ciriol.github.io/grit-rs/{lang}/">
<meta property="og:type" content="website">
<meta property="og:title" content="{title}">
<meta property="og:description" content="{description}">
<meta property="og:url" content="https://ciriol.github.io/grit-rs/{lang}/">
<meta property="og:image" content="https://ciriol.github.io/grit-rs/assets/branding/grit-social-card.png">
<meta property="og:image:width" content="1280">
<meta property="og:image:height" content="640">
<meta property="og:image:alt" content="grit-rs — Structured momentum">
<meta name="twitter:card" content="summary_large_image">
<link rel="stylesheet" href="../assets/branding/grit-palette.css">
<link rel="stylesheet" href="../assets/style.css">
<link rel="icon" href="../assets/branding/favicon.svg" type="image/svg+xml">
<link rel="alternate icon" href="../assets/branding/favicon-32.png" type="image/png">
</head>
<body>
<header>
  <div class="wrap">
    <a class="brand" href="../{lang}/" aria-label="grit-rs"><img class="logo-mark" src="../assets/branding/grit-mark.svg" alt="" width="32" height="32"><span class="logo">grit-rs</span></a>
    <nav>
      <a href="#panels">{nav_panels}</a>
      <a href="#commands">{nav_commands}</a>
      <a href="#install">{nav_install}</a>
      <a href="https://github.com/Ciriol/grit-rs">GitHub</a>
    </nav>
    <div class="langs">
      <a href="../en/" data-lang="en">EN</a>
      <a href="../fr/" data-lang="fr">FR</a>
      <a href="../ja/" data-lang="ja">JA</a>
    </div>
  </div>
</header>
<main class="wrap">
  <section class="hero">
    <h1><img class="hero-logo" src="../assets/branding/grit-logo-reverse.svg" alt="grit-rs" width="480" height="128"></h1>
    <p class="tagline">{hero_tagline}</p>
    <p>{hero_pitch}</p>
    <p class="cta">
      <a class="btn primary" href="https://github.com/Ciriol/grit-rs">{btn_github}</a>
      <a class="btn" href="https://crates.io/crates/grit-rs">{btn_crates}</a>
    </p>
    <img class="shot hero-shot" src="../assets/shots/dashboard-{lang}.png" alt="{alt_dashboard}">
  </section>

  <section id="features">
    <h2>{features_title}</h2>
    <div class="grid">
{feature_cards}
    </div>
  </section>

  <section id="panels">
    <h2>{panels_title}</h2>
    <div class="gallery">
{gallery_items}
    </div>
  </section>

  <section id="commands">
    <h2>{commands_title}</h2>
    <h3>{cli_title}</h3>
    <table>
{cli_rows}
    </table>
    <h3>{keys_title}</h3>
    <table>
{key_rows}
    </table>
    <p class="note">{commands_note}</p>
  </section>

  <section id="install">
    <h2>{install_title}</h2>
    <p>{install_intro}</p>
    <div class="install-grid">
      <div>
        <h3>{install_cargo_label}</h3>
        <pre>cargo install grit-rs</pre>
      </div>
      <div>
        <h3>{install_source_label}</h3>
        <pre>git clone https://github.com/Ciriol/grit-rs
cd grit-rs
cargo build --release</pre>
      </div>
    </div>
    <ul>
{install_notes}
    </ul>
  </section>
</main>
<footer>
  <div class="wrap">
    <p>{footer_text}</p>
    <p>
      <a href="https://github.com/Ciriol/grit-rs">GitHub</a> ·
      <a href="https://crates.io/crates/grit-rs">crates.io</a> ·
      <a href="https://github.com/Ciriol/grit-rs/tree/master/docs">docs</a>
    </p>
  </div>
</footer>
<script src="../assets/site.js"></script>
</body>
</html>
"""


def esc(s: str) -> str:
    return html.escape(s, quote=True)


def build_lang(lang: str, c: dict) -> str:
    cards = "\n".join(
        f'      <div class="card"><h3>{esc(t)}</h3><p>{esc(d)}</p></div>'
        for t, d in c["features"]
    )
    gallery = "\n".join(
        f'      <figure><img class="shot" src="../assets/shots/{p}-{lang}.png" '
        f'alt="{esc(cap.replace("<strong>", "").replace("</strong>", ""))}" loading="lazy">'
        f"<figcaption>{cap}</figcaption></figure>"
        for p, cap in c["panels"]
    )
    cli_rows = "\n".join(
        f'      <tr><td><code>{esc(cmd)}</code></td><td>{esc(desc)}</td></tr>'
        for cmd, desc in c["cli_rows"]
    )
    key_rows = "\n".join(
        f'      <tr><td><code>{esc(k)}</code></td><td>{esc(a)}</td></tr>'
        for k, a in c["key_rows"]
    )
    notes = "\n".join(f"      <li>{esc(n)}</li>" for n in c["install_notes"])
    out = TEMPLATE
    mapping = {
        "lang": lang,
        "title": esc(c["title"]),
        "description": esc(c["description"]),
        "nav_panels": esc(c["nav_panels"]),
        "nav_commands": esc(c["nav_commands"]),
        "nav_install": esc(c["nav_install"]),
        "hero_tagline": esc(c["hero_tagline"]),
        "hero_pitch": esc(c["hero_pitch"]),
        "btn_github": esc(c["btn_github"]),
        "btn_crates": esc(c["btn_crates"]),
        "alt_dashboard": esc(c["alt_dashboard"]),
        "features_title": esc(c["features_title"]),
        "feature_cards": cards,
        "panels_title": esc(c["panels_title"]),
        "gallery_items": gallery,
        "commands_title": esc(c["commands_title"]),
        "cli_title": esc(c["cli_title"]),
        "cli_rows": cli_rows,
        "keys_title": esc(c["keys_title"]),
        "key_rows": key_rows,
        "commands_note": esc(c["commands_note"]),
        "install_title": esc(c["install_title"]),
        "install_intro": esc(c["install_intro"]),
        "install_cargo_label": esc(c["install_cargo_label"]),
        "install_source_label": esc(c["install_source_label"]),
        "install_notes": notes,
        "footer_text": esc(c["footer_text"]),
    }
    for key, val in mapping.items():
        out = out.replace("{" + key + "}", val)
    # les accolades restantes (CSS inline éventuel) ne doivent pas rester
    return out


def main() -> None:
    for lang, c in CONTENT.items():
        d = SITE / lang
        d.mkdir(parents=True, exist_ok=True)
        page = build_lang(lang, c)
        # vérifie que tous les placeholders ont été remplacés
        import re

        leftover = re.findall(r"\{[a-z_]+\}", page)
        assert not leftover, f"{lang}: placeholders restants {leftover}"
        (d / "index.html").write_text(page, encoding="utf-8")
        print(f"wrote {d / 'index.html'} ({len(page)} octets)")
    # vérifie que chaque panel référencé a bien son screenshot
    for lang in CONTENT:
        for p in PANELS:
            f = SITE / "assets" / "shots" / f"{p}-{lang}.png"
            assert f.exists(), f"screenshot manquant: {f}"
    print("tous les screenshots référencés existent ✓")
    for name in BRANDING_ASSETS:
        f = SITE / "assets" / "branding" / name
        assert f.exists(), f"asset de branding manquant: {f}"
    print("tous les assets de branding référencés existent ✓")


if __name__ == "__main__":
    main()
