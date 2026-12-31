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
err-link-unknown = lien invalide
err-name-reserved = nom réservé
err-name-empty = nom de nœud invalide (vide)
err-name-too-long = nom de nœud invalide (trop long)
err-alias-empty = alias invalide (vide)
err-alias-too-long = alias invalide (trop long)
err-date-name-empty = nom de nœud date invalide : chaîne vide
err-date-name = nom de nœud date invalide : { $date }
err-date-name-conflict = « { $date } » existe déjà comme tâche, pas comme racine de date
err-date-range = plage de dates invalide : { $from }..{ $to }

## ----- messages CLI -----
cli-node-not-found = Nœud inexistant
cli-theme-current = actuel : { $theme }
cli-theme-set = thème enregistré : { $theme }
cli-theme-unknown = thème inconnu « { $name } » (disponibles : { $list })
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
tui-sort =  tri:{ $mode }{ $hidden }
tui-sort-hidden =  -cochés
tui-hint-help-quit =  ?: aide  q: quitter
tui-filter = filtre : { $f }
tui-undated-roots = ── racines sans date ──
tui-tree-title =  arbre 
tui-tree-title-filter =  arbre (filtre : { $f }) 
tui-graph-title =  graphe de ({ $root }) — j/k: nœud  ←/→/PgUp/PgDn: pan  a: tout  i: ids  espace: check  Entrée: arbre  w/Échap: retour 
tui-stat-title =  stat 
tui-parents = parents : { $list }
tui-children = enfants : { $list }
tui-calendar-title =  calendrier — { $month } { $year } 
# Jours fériés légaux français (core::holidays) — noms affichés dans le titre
# du calendrier quand le curseur tombe sur une fête.
holiday-newyear = Jour de l'an
holiday-easter-monday = Lundi de Pâques
holiday-labour-day = Fête du travail
holiday-victory-1945 = Victoire 1945
holiday-ascension = Ascension
holiday-pentecost-monday = Lundi de Pentecôte
holiday-national-day = Fête nationale
holiday-assumption = Assomption
holiday-all-saints = Toussaint
holiday-armistice = Armistice 1918
holiday-christmas = Noël
# Royaume-Uni (bank holidays Angleterre & Pays de Galles)
holiday-good-friday = Vendredi saint
holiday-uk-early-may = Férié de début mai (UK)
holiday-uk-spring-bank = Férié de fin mai (UK)
holiday-uk-summer-bank = Férié d'août (UK)
holiday-boxing-day = Boxing Day
# États-Unis (fêtes fédérales)
holiday-us-mlk = Jour de Martin Luther King
holiday-us-presidents = Jour des présidents (US)
holiday-us-memorial = Memorial Day
holiday-us-juneteenth = Juneteenth
holiday-us-independence = Jour de l'Indépendance (US)
holiday-us-labor = Labor Day (US)
holiday-us-columbus = Jour de Colomb
holiday-us-veterans = Journée des vétérans (US)
holiday-us-thanksgiving = Thanksgiving
# Japon (国民の祝日)
holiday-jp-coming-of-age = Fête de la majorité
holiday-jp-national-foundation = Fête de la fondation nationale
holiday-jp-emperors-birthday = Anniversaire de l'empereur
holiday-jp-vernal-equinox = Équinoxe de printemps
holiday-jp-showa = Jour de Shōwa
holiday-jp-constitution = Fête de la constitution
holiday-jp-greenery = Jour de la verdure
holiday-jp-childrens = Fête des enfants
holiday-jp-marine = Fête de la mer
holiday-jp-mountain = Fête de la montagne
holiday-jp-respect-aged = Jour du respect des anciens
holiday-jp-autumnal-equinox = Équinoxe d'automne
holiday-jp-sports = Fête du sport
holiday-jp-culture = Fête de la culture
holiday-jp-labor-thanksgiving = Jour de gratitude pour le travail
# Pays du réglage « fêtes » (indépendant de la langue de l'interface)
country-france = France
country-uk = Royaume-Uni
country-us = États-Unis
country-japan = Japon
tui-agenda-title =  agenda — { $count ->
    [one] 1 jour
   *[other] { $count } jours
} à partir du { $date } 
tui-agenda-today = aujourd'hui
tui-agenda-tomorrow = demain
tui-agenda-yesterday = hier
tui-agenda-empty =  aucune tâche dans les 30 prochains jours 
tui-confirm-title =  confirmation 
tui-confirm-yn = y: oui   n/Échap: non
tui-help-title =  aide — raccourcis 
tui-dates-title =  dates (Entrée: choisir, Échap: retour) 
tui-palette-title =  palette 

## ----- TUI : hints de pied de page -----
tui-hint-tree =  Tab: mod  MajTab: panneau  clic: choisir date/tâche  j/k: nav  h/l:plier/déplier  espace: check  a/A: ajout  r: renommer  e: alias  L/u/m: liens  g/w: graphe  S: réglages  c: calendrier  C: cochés  O: tri  d/D: supprimer  i: import  t/T: dates  ,/.: jour  s: stat  v: voir  /: filtre  :: palette  ?: aide  q: quitter 
tui-hint-calendar =  calendrier :  flèches/hjkl: ±1j/±7j  [/]: ±1 mois  t: aujourd'hui  W: lun/dim  Entrée ou clic: charger le jour (cible si lien armé)  a: ajouter  Échap: panneau arbre 
tui-hint-agenda =  agenda :  j/k/flèches: sélection  Entrée ou clic: charger le jour (cible si lien armé)  Échap: panneau arbre 

## ----- TUI : corps de l'aide -----
tui-help-sec-nav = Navigation
tui-help-sec-tasks = Tâches
tui-help-sec-edit = Édition
tui-help-sec-links = Liens & déplacement
tui-help-sec-views = Vues & panneaux
tui-help-sec-cal = Calendrier & agenda
tui-help-sec-misc = Divers
tui-help-nav-move = déplacer
tui-help-nav-top = début / fin
tui-help-nav-page = page suivante / précédente
tui-help-nav-pane = changer de panneau (arbre → calendrier → agenda)
tui-help-nav-mod = cycle les mods : dashboard → graphe → réglages
tui-help-task-check = cocher / décocher (propagation auto)
tui-help-task-hide = masquer / afficher les cochés
tui-help-task-sort = tri : nom → id → statut
tui-help-task-filter = filtrer
tui-help-edit-add = ajouter un enfant / une racine
tui-help-edit-rename = renommer
tui-help-edit-alias = alias (vide = supprimer)
tui-help-edit-del = supprimer / supprimer récursivement (avec confirmation)
tui-help-edit-import = importer un fichier de lignes indentées
tui-help-edit-cursor = champs de saisie : déplacer le curseur, supprimer au curseur (plus besoin d'effacer le champ)
tui-help-link-l = armer un lien depuis la sélection — Entrée sur la cible l'applique
tui-help-link-u = armer un unlink — Entrée sur la cible l'applique
tui-help-link-m = armer un déplacement — Entrée sur le nouveau parent l'applique
tui-help-view-fold = plier / déplier
tui-help-view-graph = vue graphe du sous-DAG (style fig2)
tui-help-view-dates = liste des dates / aujourd'hui / jour précédent / suivant
tui-help-view-node = voir un nœud (id, date ou alias)
tui-help-view-stat = panneau stat
tui-help-view-click = clic sur une date du calendrier ou de l'agenda = charge l'arbre de ce jour
tui-help-cal-move = ±1 jour / ±7 jours
tui-help-cal-month = ±1 mois
tui-help-cal-today = aujourd'hui
tui-help-cal-week = début de semaine : lundi / dimanche (persisté)
tui-help-cal-enter = charger le jour
tui-help-cal-add = ajouter une tâche sous ce jour
tui-help-cal-agenda = agenda : sélectionner un jour, Entrée le charge (fenêtre de 30 jours)
tui-help-misc-palette = palette de commandes
tui-help-misc-theme = changer de thème TUI (p)
tui-help-misc-reload = recharger
tui-help-misc-help = cette aide
tui-help-misc-cancel = annuler
tui-help-misc-quit = quitter
tui-help-note-multi = les nœuds à plusieurs parents sont reliés par des pointillés (··)
tui-help-note-star = [*] = tâche faite un autre jour que la date affichée
tui-help-note-armed = si un lien/unlink/déplacement est armé (L/u/m), Entrée sur une date (calendrier, agenda ou liste) applique l'action vers cette date

## ----- TUI : noms de panneaux, labels de la palette -----
focus-tree = arbre
focus-calendar = calendrier
focus-agenda = agenda
tui-mod-dashboard = dashboard
tui-mod-graph = graphe
tui-mod-settings = réglages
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
pal-theme = changer de thème TUI (p) — actuel : { $theme }
pal-help = aide (?)
pal-quit = quitter (q)

## ----- TUI : invites, confirmations, messages -----
tui-welcome = bienvenue dans grit-rs — ? pour l'aide
tui-prompt-add-child = nouvelle tâche enfant :
tui-prompt-add-due = échéance (AAAA-MM-JJ, vide pour ignorer) :
tui-prompt-add-at = début de réunion (AAAA-MM-JJTHH:MM, vide pour ignorer) :
tui-prompt-add-until = fin de réunion (même jour, vide pour ignorer) :
tui-prompt-add-category = catégorie (vide pour ignorer) :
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
tui-theme-changed = thème : { $theme }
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
tui-graph-view-info-all = vue graphe de toute la base — w/Échap: retour, Entrée: voir dans l'arbre
tui-graph-title-all =  graphe de toute la base — j/k: nœud  ←/→/PgUp/PgDn: pan  a: sous-graphe  i: ids  espace: check  Entrée: arbre  w/Échap: retour 
tui-graph-title-ids =  graphe de ({ $root }) [ids] — j/k: nœud  ←/→/PgUp/PgDn: pan  a: tout  i: noms  espace: check  Entrée: arbre  w/Échap: retour 
tui-graph-title-all-ids =  graphe de toute la base [ids] — j/k: nœud  ←/→/PgUp/PgDn: pan  a: sous-graphe  i: noms  espace: check  Entrée: arbre  w/Échap: retour 
tui-graph-show-all-on = toute la base affichée — a: retour au sous-graphe
tui-graph-show-all-off = sous-graphe de ({ $root }) — a: toute la base
tui-graph-ids-only-on = ids des nœuds uniquement — i: noms complets
tui-graph-ids-only-off = noms complets — i: ids uniquement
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

# --- Vue Paramètres (S / :settings) ---
tui-settings-title = Paramètres
tui-settings-hint = j/k : naviguer · Entrée/espace/←/→ : modifier · Échap/q/S : retour
tui-set-theme = Thème
tui-set-lang = Langue
tui-set-db = Fichier de la base
tui-set-backup = Sauvegarder la base
tui-set-weekstart = Semaine commence
tui-set-hide = Masquer terminées
tui-set-sort = Tri
tui-set-pane = Panneau bas
tui-set-holidays = Jours fériés
tui-set-holiday-country = Pays des fêtes
tui-val-on = oui
tui-val-off = non
tui-val-monday = lundi
tui-val-sunday = dimanche
tui-val-sort-name = nom
tui-val-sort-id = id (ordre de création)
tui-val-sort-status = statut
tui-val-agenda = agenda
tui-val-stat = stat
tui-lang-changed = langue : { $lang }
tui-backup-done = sauvegarde écrite dans { $path }
pal-settings = paramètres (S)
tui-help-misc-settings = paramètres (S)
tui-help-graph-keys = dans le graphe (w) : c replier · f ouverts seuls · a toute la base · i ids seuls · L/u/m armés · clic/glisser
cli-doctor-ok = base OK : invariants du multitree respectés (pas de cycle, pas de diamant, pas de lien pendant)
cli-doctor-problem = problème : { $problem }
err-store-readonly = base ouverte en lecture seule : écritures refusées
err-backend-unsupported = backend de stockage inconnu : { $backend }
tui-set-backend = Backend de stockage
tui-set-readonly = Lecture seule
tui-prompt-db = Fichier de base (appliqué au prochain lancement) :
tui-cfg-saved = enregistré dans la config : { $key } = { $value } (appliqué au prochain lancement)
cli-migrated = { $nodes } nœuds migrés vers le backend "{ $backend }" ({ $dest })

# issue #62 — rôles déclarée/échéance & intervalle [X,Y]
role-declared = déclarée
role-due = échéance
role-occurrence = occurrence
role-start = début
role-end = fin
err-link-role-cardinality = une tâche ne peut avoir qu'une seule date de déclaration et qu'une seule échéance
err-link-instant-cardinality = une tâche ne peut avoir qu'un seul instant de début et qu'un seul instant de fin
err-link-date-order = la date de déclaration { $x } ne doit pas être après l'échéance { $y }
err-link-calendar-role = les rôles déclarée/échéance exigent une date calendaire, pas un instant : { $date }
err-link-instant-role = les rôles début/fin exigent un instant infra-journalier : { $date }
err-link-meeting-day = le début { $x } et la fin { $y } de la réunion doivent être le même jour
err-link-meeting-order = le début { $x } de la réunion ne doit pas être après sa fin { $y }
err-add-due-day = l'échéance doit être un jour exact au format AAAA-MM-JJ : { $date }
err-add-meeting-pair = le début et la fin de la réunion doivent être fournis ensemble
err-category-parent-date = une catégorie doit être rattachée à une racine de date
err-category-name-conflict = « { $name } » existe déjà et n'est pas une catégorie
err-link-role-invalid = rôle de lien invalide : { $role }
tui-agenda-ongoing = dont { $count } en cours
tui-agenda-due-mark = (échéance)
tui-agenda-meeting = réunion
tui-agenda-due-at = (échéance { $date })
cli-stat-dates = dates : { $list }
