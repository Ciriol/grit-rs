# Identité visuelle de grit-rs

> [English](branding.md) · Français

![Planche de l’identité grit-rs](../site/assets/branding/grit-brand-board.svg)

## Concept

**Structured momentum — l’élan bien structuré.** Le symbole associe un **G**,
un graphe de tâches et une coche de validation. Un chemin continu représente le
multitree : les nœuds colorés sont les tâches et la coche symbolise la
progression. Le carré arrondi évoque le terminal sans copier une capture.

L’identité prolonge les couleurs Catppuccin Mocha déjà utilisées par le thème
TUI par défaut. Le mauve est la couleur signature, le bleu et le cyan décrivent
la structure et les dates, et le vert est réservé à ce qui est terminé.

## Fichiers

| Asset | Fichier | Usage |
|---|---|---|
| Logo principal | [`grit-logo.svg`](../site/assets/branding/grit-logo.svg) | Fonds clairs, documentation et print |
| Logo inversé | [`grit-logo-reverse.svg`](../site/assets/branding/grit-logo-reverse.svg) | Fonds Base et écrans sombres |
| Symbole | [`grit-mark.svg`](../site/assets/branding/grit-mark.svg) | Petites interfaces et icônes produit |
| Favicon | [`favicon.svg`](../site/assets/branding/favicon.svg), [`favicon-32.png`](../site/assets/branding/favicon-32.png) | Sites web et onglets du navigateur |
| Avatar | [`grit-avatar.png`](../site/assets/branding/grit-avatar.png) | Avatar d’organisation GitHub, 512 × 512 px |
| Avatar modifiable | [`grit-avatar.svg`](../site/assets/branding/grit-avatar.svg) | Source vectorielle de l’avatar PNG |
| Carte sociale | [`grit-social-card.png`](../site/assets/branding/grit-social-card.png) | Prévisualisation GitHub, 1280 × 640 px |
| Carte sociale modifiable | [`grit-social-card.svg`](../site/assets/branding/grit-social-card.svg) | Source vectorielle du PNG |
| Planche de marque | [`grit-brand-board.svg`](../site/assets/branding/grit-brand-board.svg) | Présentation et référence de design |
| Tokens CSS | [`grit-palette.css`](../site/assets/branding/grit-palette.css) | Réutilisation dans les interfaces web |

Tous les SVG sont autonomes : aucun script, aucune image liée et aucune police
externe. Le logotype et tous les textes de la planche sont vectorisés.

Régénérer les exports PNG depuis la racine du dépôt avec `rsvg-convert` :

```sh
rsvg-convert -w 1280 -h 640 -o site/assets/branding/grit-social-card.png site/assets/branding/grit-social-card.svg
rsvg-convert -w 512 -h 512 -o site/assets/branding/grit-avatar.png site/assets/branding/grit-avatar.svg
rsvg-convert -w 32 -h 32 -o site/assets/branding/favicon-32.png site/assets/branding/favicon.svg
```

## Palette

| Nom | Hex | Token CSS | Rôle |
|---|---|---|---|
| Base | `#1E1E2E` | `--grit-base` | Fond sombre principal et texte sur fond clair |
| Mantle | `#181825` | `--grit-mantle` | Panneaux profonds et détourage du symbole |
| Surface | `#313244` | `--grit-surface` | Cartes et surfaces sombres surélevées |
| Surface 1 | `#45475A` | `--grit-surface-1` | Bordures et grille discrète |
| Cloud | `#F5F7FF` | `--grit-cloud` | Fond clair et texte sur fond sombre |
| Text | `#CDD6F4` | `--grit-text` | Texte principal sur Base |
| Subtext | `#A6ADC8` | `--grit-subtext` | Texte secondaire sur Base |
| Overlay | `#6C7086` | `--grit-overlay` | Texte secondaire sur Cloud |
| Mauve | `#CBA6F7` | `--grit-mauve` | Accent signature sur fond sombre |
| Violet | `#6D4BA3` | `--grit-violet` | Accent signature pour du texte sur fond clair |
| Blue | `#89B4FA` | `--grit-blue` | Structure, liens et information |
| Green | `#A6E3A1` | `--grit-green` | Validation et statut positif |
| Cyan | `#89DCEB` | `--grit-cyan` | Dates et repères de calendrier |
| Yellow | `#F9E2AF` | `--grit-yellow` | Attention et progression partielle |
| Red | `#F38BA8` | `--grit-red` | Erreurs et actions destructives |

```css
.card {
  color: var(--grit-text);
  background: var(--grit-base);
  border: 1px solid var(--grit-surface-1);
}

.card a {
  color: var(--grit-mauve);
}
```

### Combinaisons accessibles

| Texte / fond | Contraste | WCAG texte courant |
|---|---:|---|
| Base / Cloud | 15,33:1 | AAA |
| Cloud / Base | 15,33:1 | AAA |
| Text / Base | 11,34:1 | AAA |
| Subtext / Base | 7,37:1 | AAA |
| Mauve / Base | 8,07:1 | AAA |
| Blue / Base | 7,79:1 | AAA |
| Green / Base | 11,03:1 | AAA |
| Yellow / Base | 12,91:1 | AAA |
| Red / Base | 7,08:1 | AAA |
| Violet / Cloud | 6,16:1 | AA |
| Overlay / Cloud | 4,57:1 | AA |

Ne pas utiliser Mauve, Blue, Green, Cyan, Yellow ou Red pour du petit texte sur
Cloud. Sur fond clair, utiliser Base pour le texte principal, Violet pour les
accents et Overlay pour le texte secondaire. Ne jamais communiquer un statut
par la seule couleur : conserver un libellé, une icône ou un motif.

## Règles du logo

- Conserver autour du logo une zone libre égale au diamètre d’un nœud racine.
- Largeurs minimales : 140 px pour le logo complet et 24 px pour le symbole.
- Utiliser le logo principal sur Cloud ou blanc, et la version inversée sur Base.
- Ne pas déformer, tourner, ajouter d’ombre, déplacer les nœuds ou changer les
  couleurs du symbole.
- Sous 140 px, utiliser seul `favicon.svg` ou `grit-mark.svg`.

## Typographie

Le logo utilise un logotype vectoriel original ; ne pas le ressaisir avec une
autre police. Les interfaces produit conservent leur pile monospace existante.
Pour les supports éditoriaux, utiliser **JetBrains Mono** avec `ui-monospace`,
`SFMono-Regular`, `Consolas` et `monospace` comme replis. Aucun fichier de
police n’est inclus dans les assets.

## Site web

Le site trilingue utilise directement ces fichiers depuis
`site/assets/branding`. Après une modification du générateur ou des assets,
exécuter `python3 scripts/site_build.py` depuis la racine du dépôt. Cette
commande régénère les pages anglaise, française et japonaise et vérifie que
chaque capture et asset de branding référencé existe.

## Configuration GitHub

- Téléverser `grit-avatar.png` comme avatar de l’organisation, ou le réutiliser
  dans les sites du projet.
- Dans **Settings → General → Social preview**, téléverser
  `grit-social-card.png`.
- Pour un site web, déclarer `favicon.svg` et fournir `favicon-32.png` en repli.

## Licence et périmètre

Les illustrations et le lettrage vectoriel originaux sont fournis sous la
[licence MIT du projet](../LICENSE). Les couleurs reprennent le thème
Catppuccin Mocha déjà utilisé par grit-rs ; aucun artwork tiers n’est reproduit.
Cette identité concerne **grit-rs**, l’implémentation Rust, et ne remplace pas
le branding du projet Go amont.
