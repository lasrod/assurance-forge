// The application's icons, made from the brand mark (#563): the shield in
// assets/brand/, centred on a transparent square. Each file below is made
// here and never edited by hand; assets/brand/BRAND.md says which is which.
//
//   pnpm --dir ui install    # first: the Tauri CLI, pinned in ui/package.json
//   pnpm --dir ui icons      # writes the files below
//   pnpm --dir ui icons --check   # makes them again in a scratch folder and compares
//
// --check compares bytes, and those bytes are the Tauri CLI's drawing on this
// platform: make the icons on x86-64 Windows or Linux (as CI checks them), and
// make them again whenever the pinned Tauri CLI changes in ui/package.json.
//
// The Tauri CLI's `icon` command draws each size from the SVG (resvg); this
// script only pads the drawing to a square and packs the sizes into the .ico
// and the .icns. Under 32 px the flat drawing is used (shield-flat.svg), at
// 32 px and up the full one (shield.svg), as BRAND.md says.
//
//   assets/icon.png             512 px: Linux, the AppImage, the Claude Desktop bundle
//   assets/icons/32x32.png      \
//   assets/icons/128x128.png     > Linux's other sizes (the .deb's hicolor theme)
//   assets/icons/256x256.png    /
//   assets/icon.ico             Windows: 16 and 24 flat, 32, 48, 64 and 256 full
//   assets/icon.icns            macOS: 16 flat, 32 to 1024 full
//   ui/public/favicon.svg       the web application's favicon: shield-flat.svg as it is
//   ui/public/favicon.ico       its fallback: 16, 32 and 48 px, flat

import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const ui = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const root = resolve(ui, '..');
const brand = join(root, 'assets', 'brand');

/**
 * The square an icon is drawn on, in the mark's own units (its viewBox is
 * 0 0 100 100; the shield spans x 8 to 92 and y 3 to 98.7). 110 units a
 * side, centred on the shield: it fills seven eighths of the height, with
 * 7 units clear above and below and 13 at each side.
 */
export const ICON_VIEWBOX = '-5 -4 110 110';

/** The mark's drawing on the icon's square, transparent around it. */
export function padded(svg) {
  const square = svg.replace('viewBox="0 0 100 100"', `viewBox="${ICON_VIEWBOX}"`);
  if (square === svg) throw new Error('the mark has no viewBox="0 0 100 100" to pad');
  return square;
}

/** An .ico holding each PNG as it is (Windows Vista and later read PNG entries). */
export function ico(images) {
  const header = Buffer.alloc(6 + 16 * images.length);
  header.writeUInt16LE(0, 0);
  header.writeUInt16LE(1, 2);
  header.writeUInt16LE(images.length, 4);
  let offset = header.length;
  images.forEach(({ size, png }, index) => {
    const entry = 6 + 16 * index;
    header.writeUInt8(size >= 256 ? 0 : size, entry);
    header.writeUInt8(size >= 256 ? 0 : size, entry + 1);
    header.writeUInt8(0, entry + 2);
    header.writeUInt8(0, entry + 3);
    header.writeUInt16LE(1, entry + 4);
    header.writeUInt16LE(32, entry + 6);
    header.writeUInt32LE(png.length, entry + 8);
    header.writeUInt32LE(offset, entry + 12);
    offset += png.length;
  });
  return Buffer.concat([header, ...images.map(({ png }) => png)]);
}

/** An .icns holding each PNG under its type. */
export function icns(chunks) {
  const parts = chunks.map(({ type, png }) => {
    const head = Buffer.alloc(8);
    head.write(type, 0, 'ascii');
    head.writeUInt32BE(png.length + 8, 4);
    return Buffer.concat([head, png]);
  });
  const head = Buffer.alloc(8);
  head.write('icns', 0, 'ascii');
  head.writeUInt32BE(8 + parts.reduce((sum, part) => sum + part.length, 0), 4);
  return Buffer.concat([head, ...parts]);
}

/** Each size of `svg` drawn by the Tauri CLI, by size. */
function draw(svg, sizes, scratch, name) {
  const source = join(scratch, `${name}.svg`);
  const out = join(scratch, name);
  writeFileSync(source, svg);
  const tauri = join(ui, 'node_modules', '@tauri-apps', 'cli', 'tauri.js');
  if (!existsSync(tauri)) throw new Error('the Tauri CLI is not installed: run `pnpm --dir ui install`');
  const result = spawnSync(process.execPath, [tauri, 'icon', source, '--png', sizes.join(','), '-o', out], { encoding: 'utf8' });
  if (result.status !== 0) throw new Error(`tauri icon failed:\n${result.stdout}${result.stderr}`);
  return new Map(sizes.map((size) => [size, readFileSync(join(out, `${size}x${size}.png`))]));
}

/** The files this script writes, by their path from the root. */
export function make(scratch) {
  const full = draw(padded(readFileSync(join(brand, 'shield.svg'), 'utf8')), [32, 48, 64, 128, 256, 512, 1024], scratch, 'full');
  const flat = draw(padded(readFileSync(join(brand, 'shield-flat.svg'), 'utf8')), [16, 24], scratch, 'flat');
  // The favicon is the flat mark at every size, on its own square (no padding: a tab's icon is small).
  const favicon = draw(readFileSync(join(brand, 'shield-flat.svg'), 'utf8'), [16, 32, 48], scratch, 'favicon');
  return new Map([
    ['assets/icon.png', full.get(512)],
    ['assets/icons/32x32.png', full.get(32)],
    ['assets/icons/128x128.png', full.get(128)],
    ['assets/icons/256x256.png', full.get(256)],
    [
      'assets/icon.ico',
      ico([
        { size: 16, png: flat.get(16) },
        { size: 24, png: flat.get(24) },
        ...[32, 48, 64, 256].map((size) => ({ size, png: full.get(size) })),
      ]),
    ],
    [
      'assets/icon.icns',
      icns([
        { type: 'icp4', png: flat.get(16) },
        { type: 'icp5', png: full.get(32) },
        { type: 'icp6', png: full.get(64) },
        { type: 'ic07', png: full.get(128) },
        { type: 'ic08', png: full.get(256) },
        { type: 'ic09', png: full.get(512) },
        { type: 'ic10', png: full.get(1024) },
        { type: 'ic11', png: full.get(32) },
        { type: 'ic12', png: full.get(64) },
        { type: 'ic13', png: full.get(256) },
        { type: 'ic14', png: full.get(512) },
      ]),
    ],
    ['ui/public/favicon.svg', readFileSync(join(brand, 'shield-flat.svg'))],
    ['ui/public/favicon.ico', ico([16, 32, 48].map((size) => ({ size, png: favicon.get(size) })))],
  ]);
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const args = process.argv.slice(2).filter((arg, index) => !(index === 0 && arg === '--'));
  if (args.length > 1 || (args.length === 1 && args[0] !== '--check')) {
    console.error('usage: pnpm --dir ui icons [--check]');
    process.exit(1);
  }
  const check = args[0] === '--check';
  const scratch = mkdtempSync(join(tmpdir(), 'af-icons-'));
  try {
    const files = make(scratch);
    const differ = [];
    for (const [path, bytes] of files) {
      const target = join(root, path);
      if (check) {
        if (!existsSync(target) || !readFileSync(target).equals(bytes)) differ.push(path);
      } else {
        mkdirSync(dirname(target), { recursive: true });
        writeFileSync(target, bytes);
        console.error(`icons: ${path}`);
      }
    }
    if (differ.length > 0) {
      console.error(`icons: not what the mark makes: ${differ.join(', ')}\nrun \`pnpm --dir ui icons\` on x86-64 Windows or Linux, also after the Tauri CLI changes`);
      process.exit(1);
    }
    if (check) console.error(`icons: all ${files.size} files are what the mark makes`);
  } finally {
    rmSync(scratch, { recursive: true, force: true });
  }
}
