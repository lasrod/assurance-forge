import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { App } from './App';
import { StartError } from './core/start';
import { createTauriCore, inDesktop } from './core/tauriCore';
import { measuredFontUrls } from './design';
import { initialLanguage, type Language } from './i18n/messages';
import { contentTotal, createStartProgress, readAll } from './startProgress';
import type { Port } from './core/workerLink';
import './app.css';

/** The sizes of the files a start downloads, as the build found them (vite.config.ts); 0 where it found none. */
declare const __AF_START_SIZES__: Record<'core' | keyof typeof measuredFontUrls, number>;

// The browser downloads the core as well as the faces; the desktop
// application's core is in its shell.
const desktop = inDesktop();
const { core: coreSize, ...fontSizes } = __AF_START_SIZES__;
/** How far the start has got (#1110), for the startup splash. */
const progress = createStartProgress(desktop ? fontSizes : { ...fontSizes, core: coreSize });

/**
 * The browser's core, its worker made and downloading before the fonts are
 * asked for, so the two downloads run together (#1110). Its module is the
 * browser's only; the desktop never loads it.
 */
const wasm = desktop
  ? null
  : import('./core/wasmCore').then((module) => {
      const heard = (download: { loaded: number; total: number | null; done: boolean; failed: boolean }) => {
        if (download.failed) progress.fail();
        else progress.read('core', download.loaded, download.total);
        if (download.done) progress.done('core');
      };
      return { module, heard, first: module.loadingWorker(heard) as Port | null };
    });
// A module that could not be loaded fails the start, which says so; until then it is no one's to report.
wasm?.catch(() => progress.fail());

/** The face `name`, its bytes told to the splash as they arrive. */
async function bytes(name: keyof typeof measuredFontUrls): Promise<Uint8Array> {
  const url = measuredFontUrls[name];
  const response = await fetch(url).catch(() => null);
  if (!response?.ok) throw new StartError('font-missing', url);
  const total = contentTotal(response);
  const read = await readAll(response, (loaded) => progress.read(name, loaded, total)).catch(() => {
    throw new StartError('font-missing', url);
  });
  progress.done(name);
  return read;
}

/** Loads the measured faces once: the core measures with the bytes, the canvas draws with the same files. */
async function start(language: Language) {
  const [sansRegular, sansSemiBold, japaneseRegular, japaneseSemiBold, monoRegular] = await Promise.all([
    bytes('sansRegular'),
    bytes('sansSemiBold'),
    bytes('japaneseRegular'),
    bytes('japaneseSemiBold'),
    bytes('monoRegular'),
  ]);
  // The canvas draws with the very bytes the core measures with: each face is
  // added from them, under the families DATUM's measured.css declares, so the
  // files are downloaded once. Each is loaded by its own family; given the
  // whole list, WebKit loaded only the first family's face.
  const faces: Array<[string, FontFace]> = [
    ['SansRegular', new FontFace('DATUM Measured Sans', sansRegular, { weight: '400', display: 'block' })],
    ['SansSemiBold', new FontFace('DATUM Measured Sans', sansSemiBold, { weight: '600', display: 'block' })],
    ['JapaneseRegular', new FontFace('DATUM Measured Sans JP', japaneseRegular, { weight: '400', display: 'block' })],
    ['JapaneseSemiBold', new FontFace('DATUM Measured Sans JP', japaneseSemiBold, { weight: '600', display: 'block' })],
    ['MonoRegular', new FontFace('DATUM Measured Mono', monoRegular, { weight: '400', display: 'block' })],
  ];
  // A file the browser cannot read as a font is named, as af-wasm names one.
  const loaded = await Promise.all(
    faces.map(([name, face]) =>
      face.load().catch(() => {
        throw new StartError('font-unreadable', name);
      }),
    ),
  );
  for (const face of loaded) document.fonts.add(face);
  const fonts = { sansRegular, sansSemiBold, japaneseRegular, japaneseSemiBold, monoRegular };
  // The desktop application's core is Rust in its shell; the browser's is
  // WebAssembly, loaded only there.
  if (!wasm) return createTauriCore(fonts, language);
  // The worker made first is the first start's; a second (StrictMode starts
  // twice in development, and frees the first) makes its own.
  const prepared = await wasm;
  const first = prepared.first ?? undefined;
  prepared.first = null;
  return prepared.module.createWasmCore(fonts, language, first, prepared.heard);
}

const root = document.getElementById('root');
if (root) {
  createRoot(root).render(
    <StrictMode>
      <App start={start} initialLanguage={initialLanguage(location.search, navigator.languages)} progress={progress} />
    </StrictMode>,
  );
}
