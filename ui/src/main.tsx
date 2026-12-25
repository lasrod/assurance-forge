import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { App } from './App';
import { coverageOf, createFacesWait } from './core/facesOnDemand';
import { StartError } from './core/start';
import { createTauriCore, inDesktop } from './core/tauriCore';
import { japaneseCoverage, japaneseFontSizes, japaneseFontUrls, measuredFontUrls } from './design';
import { initialLanguage, type Language } from './i18n/messages';
import { answerCause, errorOf, fileOf, startCause, type StartCause } from './core/startCause';
import { contentTotal, createStartProgress, readAll, type StartProgress } from './core/startProgress';
import type { CoreDownload, Port } from './core/workerLink';
import { testView } from './testView';
import { views } from './views';
import './app.css';

/** The sizes of the files every start downloads, as the build found them (vite.config.ts); 0 where it found none. */
declare const __AF_START_SIZES__: Record<'core' | keyof typeof measuredFontUrls, number>;

/** The measured faces by the names the page gives them. */
type FaceName = keyof typeof measuredFontUrls | keyof typeof japaneseFontUrls;
const FACE_URLS: Record<FaceName, string> = { ...measuredFontUrls, ...japaneseFontUrls };

// The browser downloads the core as well as the faces; the desktop
// application's core is in its shell.
const desktop = inDesktop();
const language = initialLanguage(location.search, navigator.languages);
// The Japanese faces are fetched at the start in the desktop, which reads
// every face from its own files, and in the browser when the interface
// starts in Japanese; else in the browser only once a text needs them
// (#1124), with their own progress.
const japaneseAtStart = desktop || language === 'ja';
const { core: coreSize, ...fontSizes } = __AF_START_SIZES__;
/** How far the start has got (#1110), for the startup splash. */
const progress = createStartProgress({ ...fontSizes, ...(japaneseAtStart ? japaneseFontSizes : {}), ...(desktop ? {} : { core: coreSize }) });
/** How far the Japanese faces have got when fetched after the start (#1124), for the status bar. */
const japaneseProgress = createStartProgress(japaneseFontSizes);
/** Whether the diagram waits for them (#1124): an open says so only then. */
const facesWait = createFacesWait();

/**
 * The browser's core, its worker made and downloading before the fonts are
 * asked for, so the two downloads run together (#1110). Its module is the
 * browser's only; the desktop never loads it.
 */
const wasm = desktop
  ? null
  : import('./core/wasmCore').then((module) => {
      const heard = (download: CoreDownload) => {
        if (download.failed) progress.fail(download.cause);
        else progress.read('core', download.loaded, download.total);
        if (download.done) progress.done('core');
      };
      return { module, heard, first: module.loadingWorker(heard) as Port | null };
    });
// A module that could not be loaded fails the start, which says so; until then it is no one's to report.
wasm?.catch((error: unknown) => progress.fail(startCause('AF-START-005', { error: errorOf(error) })));

/**
 * The face `name`, its bytes told to `told` as they arrive. A start that
 * fails says why itself; a fetch after it fails its own progress.
 */
async function bytes(name: FaceName, told: StartProgress = progress): Promise<Uint8Array> {
  const url = FACE_URLS[name];
  const missing = (cause: StartCause) => {
    if (told !== progress) told.fail(cause);
    // The desktop application's files are its own: no network to speak of.
    return new StartError('font-missing', url, desktop ? null : cause);
  };
  const file = fileOf(url);
  const response = await fetch(url).catch((error: unknown) => {
    throw missing(startCause('AF-START-002', { file, error: errorOf(error) }));
  });
  const wrong = answerCause(url, response);
  if (wrong) throw missing(wrong);
  const total = contentTotal(response);
  const read = await readAll(response, (loaded) => told.read(name, loaded, total)).catch((error: unknown) => {
    throw missing(startCause('AF-START-003', { status: response.status, file, error: errorOf(error) }));
  });
  told.done(name);
  return read;
}

/**
 * Adds the faces to the page's, for the canvas: each loaded by its own
 * family, under the families DATUM's measured.css declares, from the very
 * bytes the core measures with, so the files are downloaded once. Given the
 * whole list, WebKit loaded only the first family's face.
 */
async function addFaces(faces: Array<[string, FontFace]>): Promise<void> {
  // A file the browser cannot read as a font is named, as af-wasm names one.
  const loaded = await Promise.all(
    faces.map(([name, face]) =>
      face.load().catch(() => {
        throw new StartError('font-unreadable', name, desktop ? null : startCause('AF-START-008', { file: fileOf(FACE_URLS[(name[0].toLowerCase() + name.slice(1)) as FaceName]) }));
      }),
    ),
  );
  for (const face of loaded) document.fonts.add(face);
}

/** The two Japanese faces as FontFaces. */
function japaneseFaces(regular: Uint8Array, semiBold: Uint8Array): Array<[string, FontFace]> {
  return [
    ['JapaneseRegular', new FontFace('DATUM Measured Sans JP', regular, { weight: '400', display: 'block' })],
    ['JapaneseSemiBold', new FontFace('DATUM Measured Sans JP', semiBold, { weight: '600', display: 'block' })],
  ];
}

/**
 * The Japanese faces fetched after the start (#1124), once a layout wants
 * them or the interface turns to Japanese: their bytes told to the status
 * bar's progress, added to the page's faces for the canvas before the core
 * is given them, so the canvas has them before it draws what wants them.
 */
async function japaneseLater(): Promise<{ regular: Uint8Array; semiBold: Uint8Array }> {
  japaneseProgress.restart();
  const [regular, semiBold] = await Promise.all([bytes('japaneseRegular', japaneseProgress), bytes('japaneseSemiBold', japaneseProgress)]);
  await addFaces(japaneseFaces(regular, semiBold));
  return { regular, semiBold };
}

/** Loads the measured faces once: the core measures with the bytes, the canvas draws with the same files. */
async function start(language: Language) {
  const none = new Uint8Array();
  const [sansRegular, sansSemiBold, monoRegular, japaneseRegular, japaneseSemiBold] = await Promise.all([
    bytes('sansRegular'),
    bytes('sansSemiBold'),
    bytes('monoRegular'),
    japaneseAtStart ? bytes('japaneseRegular') : none,
    japaneseAtStart ? bytes('japaneseSemiBold') : none,
  ]);
  await addFaces([
    ['SansRegular', new FontFace('DATUM Measured Sans', sansRegular, { weight: '400', display: 'block' })],
    ['SansSemiBold', new FontFace('DATUM Measured Sans', sansSemiBold, { weight: '600', display: 'block' })],
    ...(japaneseAtStart ? japaneseFaces(japaneseRegular, japaneseSemiBold) : []),
    ['MonoRegular', new FontFace('DATUM Measured Mono', monoRegular, { weight: '400', display: 'block' })],
  ]);
  // What the Japanese faces have, so a character they lack never fetches them.
  const fonts = { sansRegular, sansSemiBold, japaneseRegular, japaneseSemiBold, monoRegular, japaneseCoverage: coverageOf(japaneseCoverage) };
  // The desktop application's core is Rust in its shell; the browser's is
  // WebAssembly, loaded only there.
  if (!wasm) return createTauriCore(fonts, language);
  // The worker made first is the first start's; a second (StrictMode starts
  // twice in development, and frees the first) makes its own.
  const prepared = await wasm;
  const first = prepared.first ?? undefined;
  prepared.first = null;
  return prepared.module.createWasmCore(fonts, language, first, prepared.heard, japaneseLater, facesWait);
}

// The browser tests add a view of their own (e2e/centre-views.spec.ts).
const shownViews = import.meta.env.MODE === 'e2e' && new URLSearchParams(location.search).get('views') === 'test' ? [...views, testView] : views;

const root = document.getElementById('root');
if (root) {
  createRoot(root).render(
    <StrictMode>
      <App start={start} initialLanguage={language} views={shownViews} progress={progress} japaneseProgress={japaneseProgress} facesWait={facesWait} />
    </StrictMode>,
  );
}
