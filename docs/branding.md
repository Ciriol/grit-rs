# grit-rs visual identity

> English · [Français](branding.fr.md)

![grit-rs brand board](../site/assets/branding/grit-brand-board.svg)

## Concept

**Structured momentum.** The symbol combines a **G**, a task graph and a
completion check. One continuous path represents the multitree: colored nodes
are tasks, while the check represents progress. The rounded square recalls the
terminal without imitating a literal screenshot.

The identity extends the Catppuccin Mocha colors already used by the default
TUI theme. Mauve is the signature color, blue and cyan describe structure and
dates, and green is reserved for completion.

## Files

| Asset | File | Use |
|---|---|---|
| Primary logo | [`grit-logo.svg`](../site/assets/branding/grit-logo.svg) | Light backgrounds, documentation and print |
| Reverse logo | [`grit-logo-reverse.svg`](../site/assets/branding/grit-logo-reverse.svg) | Base backgrounds and dark screens |
| Symbol | [`grit-mark.svg`](../site/assets/branding/grit-mark.svg) | Small interfaces and product icons |
| Favicon | [`favicon.svg`](../site/assets/branding/favicon.svg), [`favicon-32.png`](../site/assets/branding/favicon-32.png) | Websites and browser tabs |
| Avatar | [`grit-avatar.png`](../site/assets/branding/grit-avatar.png) | GitHub organization avatar, 512 × 512 px |
| Editable avatar | [`grit-avatar.svg`](../site/assets/branding/grit-avatar.svg) | Source for the PNG avatar |
| Social card | [`grit-social-card.png`](../site/assets/branding/grit-social-card.png) | GitHub social preview, 1280 × 640 px |
| Editable social card | [`grit-social-card.svg`](../site/assets/branding/grit-social-card.svg) | Source for the PNG social card |
| Brand board | [`grit-brand-board.svg`](../site/assets/branding/grit-brand-board.svg) | Presentation and design reference |
| CSS tokens | [`grit-palette.css`](../site/assets/branding/grit-palette.css) | Reuse in web interfaces |

Every SVG is self-contained: no script, linked image or external font. The
wordmark and all board lettering are vector outlines.

Regenerate the PNG exports from the repository root with `rsvg-convert`:

```sh
rsvg-convert -w 1280 -h 640 -o site/assets/branding/grit-social-card.png site/assets/branding/grit-social-card.svg
rsvg-convert -w 512 -h 512 -o site/assets/branding/grit-avatar.png site/assets/branding/grit-avatar.svg
rsvg-convert -w 32 -h 32 -o site/assets/branding/favicon-32.png site/assets/branding/favicon.svg
```

## Palette

| Name | Hex | CSS token | Role |
|---|---|---|---|
| Base | `#1E1E2E` | `--grit-base` | Main dark background and light-mode text |
| Mantle | `#181825` | `--grit-mantle` | Deep panels and symbol separation |
| Surface | `#313244` | `--grit-surface` | Cards and raised dark surfaces |
| Surface 1 | `#45475A` | `--grit-surface-1` | Borders and subtle grid lines |
| Cloud | `#F5F7FF` | `--grit-cloud` | Light background and dark-mode text |
| Text | `#CDD6F4` | `--grit-text` | Primary text on Base |
| Subtext | `#A6ADC8` | `--grit-subtext` | Secondary text on Base |
| Overlay | `#6C7086` | `--grit-overlay` | Secondary text on Cloud |
| Mauve | `#CBA6F7` | `--grit-mauve` | Signature accent on dark backgrounds |
| Violet | `#6D4BA3` | `--grit-violet` | Signature accent for text on light backgrounds |
| Blue | `#89B4FA` | `--grit-blue` | Structure, links and information |
| Green | `#A6E3A1` | `--grit-green` | Completion and positive status |
| Cyan | `#89DCEB` | `--grit-cyan` | Dates and calendar markers |
| Yellow | `#F9E2AF` | `--grit-yellow` | Attention and partial progress |
| Red | `#F38BA8` | `--grit-red` | Errors and destructive actions |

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

### Accessible combinations

| Foreground / background | Contrast | WCAG normal text |
|---|---:|---|
| Base / Cloud | 15.33:1 | AAA |
| Cloud / Base | 15.33:1 | AAA |
| Text / Base | 11.34:1 | AAA |
| Subtext / Base | 7.37:1 | AAA |
| Mauve / Base | 8.07:1 | AAA |
| Blue / Base | 7.79:1 | AAA |
| Green / Base | 11.03:1 | AAA |
| Yellow / Base | 12.91:1 | AAA |
| Red / Base | 7.08:1 | AAA |
| Violet / Cloud | 6.16:1 | AA |
| Overlay / Cloud | 4.57:1 | AA |

Do not use Mauve, Blue, Green, Cyan, Yellow or Red for small text on Cloud.
On light backgrounds, use Base for primary text, Violet for accent text and
Overlay for secondary text. Never communicate status by color alone: retain a
label, icon or pattern.

## Logo rules

- Keep clear space around the logo equal to the diameter of one root node.
- Minimum widths: 140 px for the full logo and 24 px for the symbol.
- Use the primary logo on Cloud or white and the reverse logo on Base.
- Do not stretch, rotate, add shadows, rearrange the nodes or recolor the mark.
- Use `favicon.svg` or `grit-mark.svg` alone below 140 px.

## Typography

The logo uses a custom vector wordmark; do not retype it in another font.
Product interfaces use the existing monospace stack. For editorial material,
use **JetBrains Mono** with `ui-monospace`, `SFMono-Regular`, `Consolas` and
`monospace` as fallbacks. No font file is bundled with these assets.

## Website

The trilingual site uses these files directly from `site/assets/branding`.
After changing the generator or the assets, run `python3 scripts/site_build.py`
from the repository root. It regenerates the English, French and Japanese pages
and checks that every referenced screenshot and branding asset exists.

## GitHub setup

- Upload `grit-avatar.png` as the organization avatar, or reuse it in project sites.
- In **Settings → General → Social preview**, upload `grit-social-card.png`.
- For a website, declare `favicon.svg` and provide `favicon-32.png` as fallback.

## License and scope

The original artwork and vector lettering are provided under the project's
[MIT license](../LICENSE). Color values align with the Catppuccin Mocha theme
already used by grit-rs; no third-party artwork is reproduced. This identity is
for **grit-rs**, the Rust implementation, and does not replace the upstream Go
project's branding.
