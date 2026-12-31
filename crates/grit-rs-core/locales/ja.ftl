# grit-rs — Messages japonais (locale ja).

## ----- errors (app layer) -----
err-invalid-selector = セレクターが無効です
err-invalid-selector-detail = セレクターが無効です: { $sel }
err-node-not-found = ノードが存在しません
err-parent-not-found = 親が存在しません
err-reserved-name = { $name } は予約された名前です
err-date-rename = 日付ノードはリネームできません
err-link-target-not-found = リンク先が存在しません
err-link-origin-not-found = リンク元が存在しません
err-link-not-found = リンクが存在しません
err-target-not-found = ターゲットが存在しません
err-alias-exists = エイリアスはすでに存在します
err-read = 読み取りエラー: { $err }
err-line = { $line }行目: { $err }
err-line-reserved = { $line }行目: { $name } は予約された名前です

## ----- errors (store / model layer) -----
err-node-not-found-id = ノードが存在しません: { $id }
err-store-link-not-found = リンクが存在しません: { $origin } -> { $dest }
err-store-corrupt = データベースが破損しています: { $detail }
err-store-version = データベースのバージョン { $version } はこのバージョンの grit-rs ではサポートされていません
err-store-invalid-name = 名前が無効です: { $detail }
err-link-exists = リンクはすでに存在します
err-link-cycle = 循環は許可されていません
err-link-diamond = ダイアモンド構造は許可されていません
err-link-unroot-date = 日付ノードのルート解除はできません
err-link-self = ノードを自分自身にリンクすることはできません
err-link-unknown = 無効なリンクです
err-name-reserved = 名前は予約されています
err-name-empty = ノード名が無効です（空の名前）
err-name-too-long = ノード名が無効です（長すぎます）
err-alias-empty = エイリアスが無効です（空）
err-alias-too-long = エイリアスが無効です（長すぎます）
err-date-name-empty = 日付ノード名が無効です: 空の文字列
err-date-name = 日付ノード名が無効です: { $date }
err-date-name-conflict = 「{ $date }」は日付ルートではなくタスクとして既に存在します
err-date-range = 日付範囲が無効です: { $from }..{ $to }

## ----- CLI messages -----
cli-node-not-found = ノードが存在しません
cli-theme-current = 現在: { $theme }
cli-theme-set = テーマを保存しました: { $theme }
cli-theme-unknown = 不明なテーマ "{ $name }"（利用可能: { $list }）
cli-couldnt-check = ノードをチェックできませんでした: { $err }
cli-couldnt-uncheck = ノードのチェックを解除できませんでした: { $err }
cli-couldnt-link = リンクを作成できませんでした（{ $origin }）->（{ $target }）: { $err }
cli-selector-integer = セレクターは整数である必要があります
cli-removed = 削除しました: { $name }（{ $id }）
cli-orphaned = 孤立: { $name }（{ $id }）
cli-couldnt-remove = { $sel } を削除できませんでした: { $err }
cli-couldnt-import-tree = ツリーをインポートできませんでした: { $err }
cli-imported = { $trees }件のツリー（{ $nodes }個のノード）をインポートしました
cli-backed-up = { $dest } にバックアップしました
cli-warning = 警告: { $msg }
cli-ical-summary = icalインポート: { $created }件作成、{ $updated }件更新、{ $unchanged }件変更なし、{ $skipped }件スキップ

## ----- iCal import warnings -----
ical-path-error = { $path }: { $err }
ical-symlink = { $path }: シンボリックリンクをたどりませんでした
ical-no-ics = { $path }: .icsファイルがありません
ical-unreadable = { $source }: 読み取り不可: { $err }
ical-dir-unreadable = { $dir }: ディレクトリを読み取れません
ical-file-limit = { $dir }: .icsファイルの上限 { $max } 件に達しました
ical-too-large = { $source }: スキップしました（{ $max } バイト超過）
ical-recurring = { $source }: "{ $name }"（{ $uid }）: RRULE/RDATEはサポートされていません。単一タスクとしてインポートしました

## ----- stat output (text.rs) -----
stat-id = ID: { $id }
stat-name = 名前: { $name }
stat-status = ステータス: { $status }
stat-parents = 親: { $count }
stat-children = 子: { $count }
stat-alias = エイリアス: { $alias }
stat-created = 作成日時: { $ts }
stat-checked = チェック日時: { $ts }
status-completed = 完了
status-in-progress = 進行中
status-inactive = 未着手

## ----- TUI: header / panes -----
tui-sort =  ソート:{ $mode }{ $hidden }
tui-sort-hidden =  -完了
tui-hint-help-quit =  ?: ヘルプ  q: 終了
tui-filter = フィルター: { $f }
tui-undated-roots = ── 日付なしルート ──
tui-tree-title =  ツリー 
tui-tree-title-filter =  ツリー（フィルター: { $f }） 
tui-graph-title =  グラフ（{ $root }）— j/k: ノード  ←/→/PgUp/PgDn: パン  a: 全体  i: ID  space: チェック  Enter: ツリー  w/Esc: 戻る 
tui-stat-title =  統計 
tui-parents = 親: { $list }
tui-children = 子: { $list }
tui-calendar-title =  カレンダー — { $month } { $year } 
# Jours fériés légaux (core::holidays) — noms affichés dans le titre
# du calendrier quand le curseur tombe sur une fête.
holiday-newyear = 元日
holiday-easter-monday = 復活祭の月曜日
holiday-labour-day = メーデー
holiday-victory-1945 = 1945年戦勝記念日
holiday-ascension = キリスト昇天日
holiday-pentecost-monday = 聖霊降臨祭の月曜日
holiday-national-day = 革命記念日
holiday-assumption = 聖母被昇天祭
holiday-all-saints = 諸聖人の日
holiday-armistice = 休戦記念日
holiday-christmas = クリスマス
# Royaume-Uni (bank holidays Angleterre & Pays de Galles)
holiday-good-friday = 聖金曜日
holiday-uk-early-may = 5月初旬のバンクホリデー
holiday-uk-spring-bank = 春のバンクホリデー
holiday-uk-summer-bank = 夏のバンクホリデー
holiday-boxing-day = ボクシングデー
# États-Unis (fêtes fédérales)
holiday-us-mlk = マーティン・ルーサー・キング・デー
holiday-us-presidents = プレジデンツデー
holiday-us-memorial = メモリアルデー
holiday-us-juneteenth = ジューンティーンス
holiday-us-independence = 独立記念日
holiday-us-labor = レイバーデー
holiday-us-columbus = コロンブスデー
holiday-us-veterans = 退役軍人の日
holiday-us-thanksgiving = 感謝祭
# Japon (国民の祝日)
holiday-jp-coming-of-age = 成人の日
holiday-jp-national-foundation = 建国記念の日
holiday-jp-emperors-birthday = 天皇誕生日
holiday-jp-vernal-equinox = 春分の日
holiday-jp-showa = 昭和の日
holiday-jp-constitution = 憲法記念日
holiday-jp-greenery = みどりの日
holiday-jp-childrens = こどもの日
holiday-jp-marine = 海の日
holiday-jp-mountain = 山の日
holiday-jp-respect-aged = 敬老の日
holiday-jp-autumnal-equinox = 秋分の日
holiday-jp-sports = スポーツの日
holiday-jp-culture = 文化の日
holiday-jp-labor-thanksgiving = 勤労感謝の日
# Pays du réglage « fêtes » (indépendant de la langue de l'interface)
country-france = フランス
country-uk = イギリス
country-us = アメリカ合衆国
country-japan = 日本
tui-agenda-title =  アジェンダ — { $date } から { $count }日間 
tui-agenda-today = 今日
tui-agenda-tomorrow = 明日
tui-agenda-yesterday = 昨日
tui-agenda-empty =  今後30日間にタスクはありません 
tui-confirm-title =  確認 
tui-confirm-yn = y: はい   n/Esc: いいえ
tui-help-title =  ヘルプ — ショートカット
tui-dates-title =  日付（Enter: 選択, Esc: 戻る） 
tui-palette-title =  パレット 

## ----- TUI: footer hints -----
tui-hint-tree =  Tab: モッド  BackTab: ペイン  click: 日付/タスクを選択  j/k: 移動  h/l: 折畳/展開  space: チェック  a/A: 追加  r: リネーム  e: エイリアス  L/u/m: リンク  g/w: グラフ  S: 設定  c: カレンダー  C: 完了済  O: ソート  d/D: 削除  i: インポート  t/T: 日付  ,/.: 日  s: 統計  v: 表示  /: フィルター  :: パレット  ?: ヘルプ  q: 終了 
tui-hint-calendar =  カレンダー :  矢印/hjkl: ±1日/±7日  [/]: ±1か月  t: 今日  W: 月/日曜始まり  Enter または click: その日を読み込む（リンク待機中ならターゲット）  a: 追加  Esc: ツリーペイン 
tui-hint-agenda =  アジェンダ :  j/k/矢印: 選択  Enter または click: その日を読み込む（リンク待機中ならターゲット）  Esc: ツリーペイン 

## ----- TUI: help body -----
tui-help-sec-nav = ナビゲーション
tui-help-sec-tasks = タスク
tui-help-sec-edit = 編集
tui-help-sec-links = リンクと移動
tui-help-sec-views = 表示とペイン
tui-help-sec-cal = カレンダーとアジェンダ
tui-help-sec-misc = その他
tui-help-nav-move = 移動
tui-help-nav-top = 先頭 / 末尾
tui-help-nav-page = ページダウン / アップ
tui-help-nav-pane = ペイン切替（ツリー → カレンダー → アジェンダ）
tui-help-nav-mod = モッド切替: ダッシュボード → グラフ → 設定
tui-help-task-check = チェック / 解除（自動伝播）
tui-help-task-hide = 完了タスクを隠す / 表示
tui-help-task-sort = ソート: 名前 → ID → ステータス
tui-help-task-filter = フィルター
tui-help-edit-add = 子 / ルートを追加
tui-help-edit-rename = リネーム
tui-help-edit-alias = エイリアス（空 = 削除）
tui-help-edit-del = 削除 / 再帰削除（確認あり）
tui-help-edit-import = インデント行ファイルをインポート
tui-help-edit-cursor = テキストフィールド: カーソル移動、カーソル位置で削除（フィールドを空にする必要なし）
tui-help-link-l = 選択からリンクを待機 — ターゲットでEnterを適用
tui-help-link-u = リンク解除を待機 — ターゲットでEnterを適用
tui-help-link-m = 移動を待機 — 新しい親でEnterを適用
tui-help-view-fold = 折畳 / 展開
tui-help-view-graph = サブDAGのグラフ表示（fig2スタイル）
tui-help-view-dates = 日付リスト / 今日 / 前日 / 翌日
tui-help-view-node = ノードを表示（ID、日付、エイリアス）
tui-help-view-stat = 統計ペイン
tui-help-view-click = カレンダーの日付またはアジェンダ行をクリック = その日のツリーを読み込む
tui-help-cal-move = ±1日 / ±7日
tui-help-cal-month = ±1か月
tui-help-cal-today = 今日
tui-help-cal-week = 週の始まり: 月曜日 / 日曜日（保存されます）
tui-help-cal-enter = その日を読み込む
tui-help-cal-add = この日の下にタスクを追加
tui-help-cal-agenda = アジェンダ: 日を選択、Enterで読み込む（30日間）
tui-help-misc-palette = コマンドパレット
tui-help-misc-theme = TUIテーマを切替（p）
tui-help-misc-reload = 再読み込み
tui-help-misc-help = このヘルプ
tui-help-misc-cancel = キャンセル
tui-help-misc-quit = 終了
tui-help-note-multi = 複数親のノードは点線（··）でリンクされます
tui-help-note-star = [*] = 表示日以外の日で完了したタスク
tui-help-note-armed = リンク/解除/移動が待機中（L/u/m）のとき、日付（カレンダー、アジェンダ、日付リスト）でEnterを押すとその日付に適用されます

## ----- TUI: pane names, palette labels -----
focus-tree = ツリー
focus-calendar = カレンダー
focus-agenda = アジェンダ
tui-mod-dashboard = ダッシュボード
tui-mod-graph = グラフ
tui-mod-settings = 設定
pal-add-child = 子を追加（a）
pal-add-root = ルートを追加（A）
pal-rename = リネーム（r）
pal-alias = エイリアスを設定（e）
pal-check = チェック
pal-uncheck = チェック解除
pal-link = 選択からリンク（L）
pal-unlink = 選択からリンク解除（u）
pal-move = 選択を新しい親へ移動（m）
pal-hide-completed = 完了を隠す切替（C）
pal-sort-mode = ソートモード切替: 名前/ID/ステータス（O）
pal-graph-view = 選択のグラフ表示（w）
pal-delete = 削除（d）
pal-delete-recursive = 再帰削除（D）
pal-import = ファイルをインポート（i）
pal-view-node = ノードを表示…（v）
pal-today = 今日を表示（T）
pal-dates = 日付を選択（t）
pal-stat = 統計パネル切替（s）
pal-filter = フィルター…（/）
pal-reload = 再読み込み（R）
pal-calendar = カレンダーペイン（c）
pal-agenda = アジェンダペイン（Tab）
pal-theme = TUIテーマを切替（p）— 現在: { $theme }
pal-help = ヘルプ（?）
pal-quit = 終了（q）

## ----- TUI: prompts, confirms, messages -----
tui-welcome = grit-rsへようこそ — ? でヘルプ
tui-prompt-add-child = 新しい子タスク:
tui-prompt-add-due = 期日 (YYYY-MM-DD、空欄でスキップ):
tui-prompt-add-at = 会議の開始 (YYYY-MM-DDTHH:MM、空欄でスキップ):
tui-prompt-add-until = 会議の終了 (同じ日、空欄でスキップ):
tui-prompt-add-category = カテゴリ (空欄でスキップ):
tui-prompt-add-root = 新しいルート:
tui-prompt-rename = 新しい名前:
tui-prompt-alias = エイリアス（空で削除）:
tui-prompt-import = インポートするファイル（インデント行）:
tui-prompt-view = ノードを表示（ID、YYYY-MM-DD形式の日付、またはエイリアス）:
tui-prompt-filter = フィルター（空で全て表示）:
tui-prompt-filter-short = フィルター:
tui-confirm-delete = ノード（{ $id }）を削除しますか？ 子は孤立します
tui-confirm-delete-recursive = （{ $id }）とそのサブツリー全体を削除しますか？
tui-reloaded = 再読み込みしました
tui-theme-changed = テーマ: { $theme }
tui-reloaded-db = データベースから再読み込みしました
tui-checked = チェックしました（{ $id }）
tui-unchecked = チェックを解除しました（{ $id }）
tui-collapsed = 折畳みました（{ $id }）
tui-expanded = 展開しました（{ $id }）
tui-added = 追加しました（{ $id }）{ $name }
tui-added-root = ルートを追加しました（{ $id }）{ $name }
tui-renamed = リネームしました（{ $id }）-> { $name }
tui-alias-set = （{ $id }）のエイリアスを設定しました
tui-imported = { $count }件のツリーをインポートしました
tui-removed = （{ $id }）から{ $count }個のノードを削除しました
tui-armed-link = （{ $id }）からのリンク — ターゲットでEnter、Escでキャンセル
tui-armed-unlink = （{ $id }）からのリンク解除 — ターゲットでEnter、Escでキャンセル
tui-armed-move = { $origin }から{ $node }を移動 — 新しい親でEnter、Escでキャンセル
tui-origin-root = ルート
tui-done = 完了: { $armed } -> （{ $target }）
tui-graph-view-info = （{ $root }）のグラフ表示 — w/Esc: 戻る、Enter: ツリーで表示
tui-graph-view-info-all = データベース全体のグラフ表示 — w/Esc: 戻る、Enter: ツリーで表示
tui-graph-title-all =  データベース全体のグラフ — j/k: ノード  ←/→/PgUp/PgDn: パン  a: サブDAG  i: ID  space: チェック  Enter: ツリー  w/Esc: 戻る 
tui-graph-title-ids =  グラフ（{ $root }）[ID] — j/k: ノード  ←/→/PgUp/PgDn: パン  a: 全体  i: 名前  space: チェック  Enter: ツリー  w/Esc: 戻る 
tui-graph-title-all-ids =  データベース全体のグラフ[ID] — j/k: ノード  ←/→/PgUp/PgDn: パン  a: サブDAG  i: 名前  space: チェック  Enter: ツリー  w/Esc: 戻る 
tui-graph-show-all-on = データベース全体を表示中 — a: サブDAGへ戻る
tui-graph-show-all-off = （{ $root }）のサブDAGを表示中 — a: データベース全体
tui-graph-ids-only-on = ノードIDのみ表示中 — i: 名前を表示
tui-graph-ids-only-off = 名前を表示中 — i: IDのみ
tui-view = 表示: { $sel }
tui-sort-info = ソート: { $mode }
tui-checked-hidden = 完了タスクを非表示中
tui-checked-shown = 完了タスクを表示中
tui-select-task-not-date = タスクを選択してください（日付ノードではなく）
tui-new-task-for-date = { $date } の新しいタスク:

## ----- months (1-12) and weekdays (0=Monday .. 6=Sunday) -----
month-1 = 1月
month-2 = 2月
month-3 = 3月
month-4 = 4月
month-5 = 5月
month-6 = 6月
month-7 = 7月
month-8 = 8月
month-9 = 9月
month-10 = 10月
month-11 = 11月
month-12 = 12月
day-0 = 月
day-1 = 火
day-2 = 水
day-3 = 木
day-4 = 金
day-5 = 土
day-6 = 日

# --- Settings view (S / :settings) ---
tui-settings-title = 設定
tui-settings-hint = j/k: 移動 · Enter/space/←/→: 変更 · Esc/q/S: 戻る
tui-set-theme = テーマ
tui-set-lang = 言語
tui-set-db = データベースファイル
tui-set-backup = データベースをバックアップ
tui-set-weekstart = 週の始まり
tui-set-hide = 完了を隠す
tui-set-sort = ソート
tui-set-pane = 下ペイン
tui-set-holidays = 祝日
tui-set-holiday-country = 祝日の国
tui-val-on = オン
tui-val-off = オフ
tui-val-monday = 月曜日
tui-val-sunday = 日曜日
tui-val-sort-name = 名前
tui-val-sort-id = ID（作成順）
tui-val-sort-status = ステータス
tui-val-agenda = アジェンダ
tui-val-stat = 統計
tui-lang-changed = 言語: { $lang }
tui-backup-done = バックアップを { $path } に書き込みました
pal-settings = 設定（S）
tui-help-misc-settings = 設定（S）
tui-help-graph-keys = グラフ内（w）: c 折畳 · f 開くのみ · a DB全体 · i IDのみ · L/u/m 待機 · click/drag
cli-doctor-ok = データベースOK: マルチツリーの不変条件を満たしています（循環・ダイアモンド・ぶら下がりリンクなし）
cli-doctor-problem = 問題: { $problem }
err-store-readonly = データベースは読み取り専用で開かれています: 書き込みは拒否されます
err-backend-unsupported = 不明なストレージバックエンド: { $backend }
tui-set-backend = ストレージバックエンド
tui-set-readonly = 読み取り専用
tui-prompt-db = データベースファイル（次回起動時に適用）:
tui-cfg-saved = 設定に保存しました: { $key } = { $value }（次回起動時に適用）
cli-migrated = { $nodes }個のノードをバックエンド "{ $backend }" に移行しました（{ $dest }）

# issue #62 — declared/due link roles & [X,Y] interval
role-declared = 宣言
role-due = 期日
role-occurrence = 発生日時
role-start = 開始
role-end = 終了
err-link-role-cardinality = タスクは宣言日と期日をそれぞれ1つまでしか持てません
err-link-instant-cardinality = タスクは開始日時と終了日時をそれぞれ1つまでしか持てません
err-link-date-order = 宣言日 { $x } は期日 { $y } より後であってはいけません
err-link-calendar-role = 宣言・期日には日時ではなく暦日を指定してください: { $date }
err-link-instant-role = 開始・終了には日付より細かい日時を指定してください: { $date }
err-link-meeting-day = 会議の開始 { $x } と終了 { $y } は同じ日にしてください
err-link-meeting-order = 会議の開始 { $x } は終了 { $y } より後であってはいけません
err-add-due-day = 期日は YYYY-MM-DD 形式の正確な日付にしてください: { $date }
err-add-meeting-pair = 会議の開始と終了は必ず一緒に指定してください
err-category-parent-date = カテゴリは日付ルートに接続してください
err-category-name-conflict = 「{ $name }」は既に存在し、カテゴリではありません
err-link-role-invalid = 無効なリンクロール: { $role }
tui-agenda-ongoing = 進行中{ $count }件を含む
tui-agenda-due-mark = （期日）
tui-agenda-meeting = 会議
tui-agenda-due-at = （期日 { $date }）
cli-stat-dates = 日付: { $list }
