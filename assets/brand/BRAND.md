# The Assurance Forge mark

The application, its icons and the website share one mark: the blue shield
(decided on 3 December 2026, #563). The two files here are its source. The
website, in lasrod/assurance-forge-site, copies them from these paths
(assurance-forge-site#4), so their names and paths stay as they are: nothing
in this repository checks that copy.

## The two forms

| File | Use |
| --- | --- |
| `shield.svg` | The full drawing, with its gradients: at 32 px and up. The welcome page, the application's icons from 32 px, the website. |
| `shield-flat.svg` | Flat colours: under 32 px, and the web application's favicon at every size. |

Both draw on a 100 by 100 square; the shield spans x 8 to 92 and y 3 to 98.7.
Each is used as it is, not redrawn or recoloured.

## Colours

The full drawing:

| Part | Colours |
| --- | --- |
| Left half | `#1E3DA6` at the top to `#2A62D6` at the foot |
| Left half's lower band | `#2E6FE3` at 50 % opacity |
| Right half | `#2F86F2` at the foot to `#66CCFF` at the top right |
| Diagonal band | `#1C3C9E` to `#2D67DE` |

The flat drawing: left `#2350C4`, right `#4FA6F4`, band `#1F45B5`.

The mark keeps these colours in both themes, light and dark. It is identity,
never status: it never takes a success, warning or error colour, and does
not follow the interface's accent (DATUM's product mark rule was written for
a mark in steps of the accent: lasrod/datum-ui#150).

## Clear space

Keep clear around the shield at least a tenth of its height (10 units of
its square) of nothing but background. The application's icons are drawn
on a 110-unit square centred on it (`ICON_VIEWBOX` in `ui/scripts/icons.mjs`):
7 units above and below, 13 at each side. The favicon uses the square as it
is, as a tab's icon is small.

## Ids, one set per copy

Each file names its clip path and gradients (`af-shield`, `af-left`,
`af-right`, `af-band`). When a page shows the drawing inline more than once,
every copy needs ids of its own, or each copy draws with the first copy's.
The interface's `BrandMark` (`ui/src/shell/BrandMark.tsx`) makes them with React's
`useId`, as the website's component does; `BrandMark.test.tsx` holds its
drawing to `shield.svg`. An `<img>` of the file needs nothing: each image is
a document of its own.

## Accessible name

Where the mark stands alone, it is an image named "Assurance Forge" (the
files' `<title>`, or `aria-label`). Beside the product's name in text it is
decoration, `aria-hidden`.

## The icons made from it

Never edited by hand: made from the two files by the Tauri CLI's `icon`
command, which draws each size from the SVG, padded to a square and packed
into the `.ico` and the `.icns` by `ui/scripts/icons.mjs`:

```bash
pnpm --dir ui install          # once: the Tauri CLI that ui/package.json pins
pnpm --dir ui icons            # writes every file below
pnpm --dir ui icons --check    # makes them again and says whether they match (CI's package jobs)
```

| File | Sizes | For |
| --- | --- | --- |
| `assets/icon.png` | 512 | The window on Linux and macOS, Linux's packages, the Claude Desktop bundle |
| `assets/icons/32x32.png`, `128x128.png`, `256x256.png` | 32, 128, 256 | Linux's other sizes |
| `assets/icon.ico` | 16 and 24 flat; 32, 48, 64, 256 | Windows: the executable, the installer, the taskbar |
| `assets/icon.icns` | 16 flat; 32 to 1024 | macOS |
| `ui/public/favicon.svg` | | The web application's favicon: `shield-flat.svg` as it is |
| `ui/public/favicon.ico` | 16, 32, 48, flat | The favicon for a browser without SVG icons |

`crates/af-desktop/tauri.conf.json` names them; `crates/af-desktop/tests/packaging.rs`
checks that each is there and square, the largest PNG first.
