# grit-rs — messages en français.

## ----- erreurs (couche app) -----
err-invalid-selector = sélecteur invalide
err-invalid-selector-detail = sélecteur invalide : { $sel }
err-node-not-found = nœud inexistant
err-parent-not-found = parent inexistant
err-reserved-name = { $name } est un nom réservé
err-date-rename = les nœuds date ne peuvent pas être renommés
err-link-target-not-found = cible du lien inexistante
err-link-origin-not-found = origine du lien inexistante
err-link-not-found = lien inexistant
err-target-not-found = cible inexistante
err-alias-exists = cet alias existe déjà
err-read = erreur de lecture : { $err }
err-line = ligne { $line } : { $err }
err-line-reserved = ligne { $line } : { $name } est un nom réservé

## ----- erreurs (couche store / model) -----
err-node-not-found-id = nœud inexistant : { $id }
err-store-link-not-found = lien inexistant : { $origin } -> { $dest }
err-store-corrupt = base de données corrompue : { $detail }
err-store-version = la version { $version } de la base n'est pas supportée par cette version de grit-rs
err-store-invalid-name = nom invalide : { $detail }
err-link-exists = le lien existe déjà
err-link-cycle = les cycles ne sont pas autorisés
err-link-diamond = les diamants ne sont pas autorisés
err-link-unroot-date = impossible de détacher un nœud date
err-link-self = impossible de lier un nœud à lui-même
err-name-reserved = nom réservé
err-name-empty = nom de nœud invalide (vide)
err-name-too-long = nom de nœud invalide (trop long)
err-alias-empty = alias invalide (vide)
err-alias-too-long = alias invalide (trop long)
err-date-name-empty = nom de nœud date invalide : chaîne vide
err-date-name = nom de nœud date invalide : { $date }
err-date-range = plage de dates invalide : { $from }..{ $to }

## ----- messages CLI -----
cli-node-not-found = Nœud inexistant
cli-couldnt-check = Impossible de cocher le nœud : { $err }
cli-couldnt-uncheck = Impossible de décocher le nœud : { $err }
cli-couldnt-link = Impossible de créer le lien ({ $origin }) -> ({ $target }) : { $err }
cli-selector-integer = Le sélecteur doit être un entier
cli-removed = Supprimé : { $name } ({ $id })
cli-orphaned = Orphelin : { $name } ({ $id })
cli-couldnt-remove = Impossible de supprimer { $sel } : { $err }
cli-couldnt-import-tree = Impossible d'importer l'arbre : { $err }
cli-imported = { $trees ->
    [one] 1 arbre importé
   *[other] { $trees } arbres importés
} ({ $nodes ->
    [one] 1 nœud
   *[other] { $nodes } nœuds
})
cli-backed-up = sauvegarde écrite dans { $dest }
cli-warning = avertissement : { $msg }
cli-ical-summary = ical import : { $created } créé(s), { $updated } mis à jour, { $unchanged } inchangé(s), { $skipped } ignoré(s)

## ----- avertissements d'import iCal -----
ical-path-error = { $path } : { $err }
ical-symlink = { $path } : lien symbolique non suivi
ical-no-ics = { $path } : aucun fichier .ics
ical-unreadable = { $source } : illisible : { $err }
ical-dir-unreadable = { $dir } : répertoire illisible
ical-file-limit = { $dir } : plafond de { $max } fichiers .ics atteint
ical-too-large = { $source } : ignoré, plus de { $max } octets
ical-recurring = { $source } : « { $name } » ({ $uid }) : RRULE/RDATE non supporté, importé comme tâche unique

## ----- sortie stat (text.rs) -----
stat-id = ID : { $id }
stat-name = Nom : { $name }
stat-status = Statut : { $status }
stat-parents = Parents : { $count }
stat-children = Enfants : { $count }
stat-alias = Alias : { $alias }
stat-created = Créé : { $ts }
stat-checked = Coché : { $ts }
status-completed = fait
status-in-progress = en cours
status-inactive = inactif

## ----- TUI : en-tête / panneaux -----
tui-pane = panneau
tui-sort =  tri:{ $mode }{ $hidden }
tui-sort-hidden =  -cochés
tui-hint-help-quit =  ?: aide  q: quitter
tui-filter = filtre : { $f }
tui-undated-roots = ── racines sans date ──
tui-tree-title =  arbre 
tui-tree-title-filter =  arbre (filtre : { $f }) 
tui-graph-title =  graphe de ({ $root }) — j/k: nœud  ←/→/PgUp/PgDn: pan  espace: check  Entrée: arbre  w/Échap: retour 
tui-stat-title =  stat 
tui-parents = parents : { $list }
tui-children = enfants : { $list }
tui-calendar-title =  calendrier — { $month } { $year } 
tui-agenda-title =  agenda — { $count ->
    [one] 1 jour
   *[other] { $count } jours
} à partir du { $date } 
tui-agenda-open =  ouverts
tui-agenda-empty =  aucune tâche dans les 30 prochains jours 
tui-confirm-title =  confirmation 
tui-confirm-yn = y: oui   n/Échap: non
tui-help-title =  aide — raccourcis 
tui-dates-title =  dates (Entrée: choisir, Échap: retour) 
tui-palette-title =  palette 

## ----- TUI : hints de pied de page -----
tui-hint-tree =  Tab: panneau  clic: choisir date/tâche  j/k: nav  h/l:plier/déplier  espace: check  a/A: ajout  r: renommer  e: alias  L/u/m: liens  w: graphe  c: calendrier  g: agenda  C: cochés  O: tri  d/D: supprimer  i: import  t/T: dates  ,/.: jour  s: stat  v: voir  /: filtre  :: palette  ?: aide  q: quitter 
tui-hint-calendar =  calendrier :  flèches/hjkl: ±1j/±7j  [/]: ±1 mois  t: aujourd'hui  W: lun/dim  Entrée ou clic: charger le jour (cible si lien armé)  a: ajouter  Tab/Échap: panneau arbre 
tui-hint-agenda =  agenda :  j/k/flèches: sélection  Entrée ou clic: charger le jour (cible si lien armé)  Tab/Échap: panneau arbre 

## ----- TUI : corps de l'aide -----
tui-help-01 = navigation :  j/k ou ↑/↓  ·  g/G début/fin  ·  Ctrl-d/Ctrl-u page
tui-help-02 = arbre      :  h/← plier  ·  l/→/Entrée déplier  ·  L armer un lien  ·  Enter (lien armé) applique
tui-help-03 = tâches     :  espace/x cocher-décocher (propagation auto)
tui-help-04 = édition    :  a enfant  ·  A racine  ·  r renommer  ·  e alias (vide = supprimer)
tui-help-05 = liens      :  L armer un lien depuis la sélection  ·  u armer un unlink
tui-help-06 =            :  m déplacer la sélection vers un autre parent (Entrée sur la cible)
tui-help-07 =            :  d supprimer  ·  D supprimer récursivement  ·  i importer un fichier
tui-help-08 = vues       :  t liste des dates  ·  T aujourd'hui  ·  ,/. jour précédent/suivant
tui-help-09 =            :  C masquer les cochés  ·  O tri: nom/id/statut
tui-help-10 =            :  w vue graphe du sous-DAG (fig2)  ·  Entrée: voir le nœud dans l'arbre
tui-help-11 =            :  tableau de bord : arbre en haut à gauche, agenda en bas à gauche, calendrier à droite
tui-help-12 =            :  Tab (ou c) change de panneau  ·  clic sur une date = arbre de ce jour
tui-help-13 =            :  calendrier : flèches/hjkl ±1j/±7j, [/] ±1 mois, t aujourd'hui, W lun/dim,
tui-help-14 =            :  Entrée charge le jour, a ajoute sous ce jour  ·  agenda : j/k sélection, Entrée charge
tui-help-14b =            :  si un lien/unlink/déplacement est armé (L/u/m), Entrée sur une date du calendrier,
tui-help-14c =            :  de l'agenda ou de la liste des dates applique l'action vers cette date
tui-help-15 =            :  v voir un nœud (id/date/alias)  ·  s panneau stat  ·  / filtrer
tui-help-16 = divers     :  : palette de commandes  ·  R recharger  ·  Échap annule  ·  q quitter
tui-help-18 = les nœuds à plusieurs parents sont reliés par des pointillés (··)
tui-help-19 = [*] = tâche faite un autre jour que la date actuellement affichée

## ----- TUI : noms de panneaux, labels de la palette -----
focus-tree = arbre
focus-calendar = calendrier
focus-agenda = agenda
pal-add-child = ajouter enfant (a)
pal-add-root = ajouter racine (A)
pal-rename = renommer (r)
pal-alias = définir alias (e)
pal-check = cocher
pal-uncheck = décocher
pal-link = lier depuis la sélection (L)
pal-unlink = délier depuis la sélection (u)
pal-move = déplacer la sélection vers un autre parent (m)
pal-hide-completed = masquer/afficher les cochés (C)
pal-sort-mode = changer tri : nom/id/statut (O)
pal-graph-view = vue graphe de la sélection (w)
pal-delete = supprimer (d)
pal-delete-recursive = supprimer récursivement (D)
pal-import = importer un fichier (i)
pal-view-node = voir un nœud... (v)
pal-today = voir aujourd'hui (T)
pal-dates = choisir une date (t)
pal-stat = panneau stat (s)
pal-filter = filtrer... (/)
pal-reload = recharger (R)
pal-calendar = panneau calendrier (c)
pal-agenda = panneau agenda (Tab)
pal-help = aide (?)
pal-quit = quitter (q)

## ----- TUI : invites, confirmations, messages -----
tui-welcome = bienvenue dans grit-rs — ? pour l'aide
tui-prompt-add-child = nouvelle tâche enfant :
tui-prompt-add-root = nouvelle racine :
tui-prompt-rename = nouveau nom :
tui-prompt-alias = alias (vide pour supprimer) :
tui-prompt-import = fichier à importer (lignes indentées) :
tui-prompt-view = voir le nœud (id, date AAAA-MM-JJ ou alias) :
tui-prompt-filter = filtrer (vide pour tout afficher) :
tui-prompt-filter-short = filtrer :
tui-confirm-delete = supprimer le nœud ({ $id }) ? ses enfants seront orphelins
tui-confirm-delete-recursive = supprimer ({ $id }) et tout son sous-arbre ?
tui-reloaded = rechargé
tui-reloaded-db = rechargé depuis la base
tui-checked = coché ({ $id })
tui-unchecked = décoché ({ $id })
tui-collapsed = replié ({ $id })
tui-expanded = déplié ({ $id })
tui-added = ajouté ({ $id }) { $name }
tui-added-root = racine ajoutée ({ $id }) { $name }
tui-renamed = renommé ({ $id }) -> { $name }
tui-alias-set = alias de ({ $id }) défini
tui-imported = importé { $count ->
    [one] 1 arbre
   *[other] { $count } arbres
}
tui-removed = { $count ->
    [one] 1 nœud
   *[other] { $count } nœuds
} supprimé(s) de ({ $id })
tui-armed-link = lier depuis ({ $id }) — Entrée sur la cible, Échap pour annuler
tui-armed-unlink = délier depuis ({ $id }) — Entrée sur la cible, Échap pour annuler
tui-armed-move = déplacer ({ $node }) depuis { $origin } — Entrée sur le nouveau parent, Échap pour annuler
tui-origin-root = racine
tui-done = fait : { $armed } -> ({ $target })
tui-graph-view-info = vue graphe de ({ $root }) — w/Échap: retour, Entrée: voir dans l'arbre
tui-view = vue : { $sel }
tui-sort-info = tri : { $mode }
tui-checked-hidden = cochés masqués
tui-checked-shown = cochés visibles
tui-select-task-not-date = sélectionnez une tâche, pas le nœud date
tui-new-task-for-date = nouvelle tâche pour le { $date } :

## ----- mois (1-12) et jours (0=lundi .. 6=dimanche) -----
month-1 = janvier
month-2 = février
month-3 = mars
month-4 = avril
month-5 = mai
month-6 = juin
month-7 = juillet
month-8 = août
month-9 = septembre
month-10 = octobre
month-11 = novembre
month-12 = décembre
day-0 = lu
day-1 = ma
day-2 = me
day-3 = je
day-4 = ve
day-5 = sa
day-6 = di
