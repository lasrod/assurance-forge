// The viewer of docs/roadmap/diagram-export.md built on its own: for the
// interactive page (X3), one classic script, and for the website kit (X5),
// an ES module that defines <af-diagram>, each with its style. The
// application's exports build it here (ui/vite.config.ts, `viewer()`), and
// so do the website's files (files.mjs, X6), so the two are the same bytes.
//
// `build` is Vite's, handed in by the caller: the application's Vite, or the
// one this folder installs without the interface's dependencies, so DATUM
// is never needed to build it.

import { readFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';

/** The interface's folder, which the entries and styles are named from. */
const UI = fileURLToPath(new URL('..', import.meta.url));

/** The two forms: the page's (X3) and the kit's (X5). */
export const FORMS = {
  page: { entry: 'src/viewer/main.ts', format: 'iife', styles: ['src/viewer/viewer.css'] },
  kit: { entry: 'src/viewer/element.ts', format: 'es', styles: ['src/viewer/viewer.css', 'src/viewer/kit.css'] },
};

/**
 * The viewer in `form` ('page' or 'kit'): its script, its style, and the
 * files it was built from, which a development server watches.
 */
export async function buildViewer(build, form) {
  const { entry, format, styles } = FORMS[form];
  const output = await build({
    configFile: false,
    root: UI,
    logLevel: 'warn',
    build: {
      write: false,
      target: 'es2022',
      minify: true,
      // No comment naming each module: its path is from the folder the command
      // is run in, so the same viewer would differ by where it was built.
      rolldownOptions: { experimental: { attachDebugInfo: 'none' } },
      lib: { entry: fileURLToPath(new URL(`../${entry}`, import.meta.url)), formats: [format], name: 'afViewer', fileName: () => 'viewer.js' },
    },
  });
  const chunk = (Array.isArray(output) ? output[0] : output).output.find((each) => each.type === 'chunk');
  if (!chunk || chunk.type !== 'chunk') throw new Error('The viewer was not built.');
  const files = Object.keys(chunk.modules);
  let style = '';
  for (const sheet of styles) {
    const css = fileURLToPath(new URL(`../${sheet}`, import.meta.url));
    files.push(css);
    style += await readFile(css, 'utf-8');
  }
  return { script: chunk.code.trim(), style, files };
}
