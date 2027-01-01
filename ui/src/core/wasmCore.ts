// The browser's core: crates/af-wasm, built by `pnpm wasm` into src/wasm/,
// run in a Web Worker of its own (wasm.worker.ts; P5 of
// docs/roadmap/responsiveness.md), with the recovery copy beside it. This is
// the page's side: each call of `Core` a message to the worker, and what
// only a page can do: downloads, the recent files, the agents' stand-in.

import { fakeAgents } from './fakeAgents';
import { createWebAgents, settingWithout, type AgentReplied, type WebAgents } from './webAgents';
import { claimsEvidenceName, findingsName, reviewName } from './reviewFile';
import { OPEN_CANCELLED, type AgentsLink, type Core, type ImportOpened, type OpenPhase, type OpenPhaseHeard, type OpenResult, type Recent, type SaveResult } from './Core';
import { createWebRecent } from './webRecent';
import { createWebPatterns } from './webPatterns';
import { StartError, type FontBytes } from './start';
import { errorOf, startCause, type StartCause } from './startCause';
import type { Forwarded, WasmCalls, Written } from './wasmCalls';
import { holdTab } from './tabLock';
import { createLink, type CoreDownload, type Port } from './workerLink';
import { facesOnDemand, type createFacesWait } from './facesOnDemand';

/** When the page last handed over a download, by `performance.now()`. */
let lastDownload = Number.NEGATIVE_INFINITY;

/**
 * How long a download the page hands over right after another waits: WebKit
 * loses, now and then, the second of two downloads started close together
 * (#1067), which File ▸ Save's two are (SG5 of the agent save plan).
 */
export const DOWNLOAD_GAP_MS = 250;

/**
 * Waits until `DOWNLOAD_GAP_MS` have passed since the last download. A timer
 * may fire a little early (Node's reads a clock cached at the start of its
 * loop), so the time left is read again after each wait (#1377).
 */
export async function spacedFromLastDownload(): Promise<void> {
  for (let wait = lastDownload + DOWNLOAD_GAP_MS - performance.now(); wait > 0; wait = lastDownload + DOWNLOAD_GAP_MS - performance.now()) {
    await new Promise((resolve) => setTimeout(resolve, Math.ceil(wait)));
  }
}

/** A Markdown file's type: a download sent as XML may be named for XML by the browser or the system's save dialog (#1342). */
const MARKDOWN = 'text/markdown;charset=utf-8';

/** Hands `text` to the browser as a download named `name`: where the browser keeps downloads. */
export function download(content: string | Uint8Array<ArrayBuffer>, name: string, type = 'application/xml'): void {
  const url = URL.createObjectURL(new Blob([content], { type }));
  const link = document.createElement('a');
  link.href = url;
  link.download = name;
  link.hidden = true;
  document.body.append(link);
  link.click();
  lastDownload = performance.now();
  link.remove();
  // The browser has the file once the click is handled.
  setTimeout(() => URL.revokeObjectURL(url), 60_000);
}

/** Every call the worker answers by `Core`'s own name: the type check holds it to `Forwarded`, no more and no less. */
const FORWARDED: Record<Forwarded, true> = {
  open: true,
  newCase: true,
  newPattern: true,
  close: true,
  diagram: true,
  element: true,
  relationship: true,
  moduleLine: true,
  outline: true,
  overview: true,
  overviewPictures: true,
  legend: true,
  packages: true,
  exportSplitOffer: true,
  evidence: true,
  setEvidenceLocation: true,
  cse: true,
  glossary: true,
  guidelines: true,
  review: true,
  rebaseNext: true,
  settleProposal: true,
  fileFinding: true,
  editFinding: true,
  resolveFinding: true,
  reopenFinding: true,
  confirmFinding: true,
  confirmNoLonger: true,
  confirmTogether: true,
  takeBackFinding: true,
  removeFinding: true,
  packet: true,
  markNothingFound: true,
  removeMark: true,
  removeAssessment: true,
  askReview: true,
  askChallenge: true,
  fileChallenge: true,
  resolveChallenge: true,
  recordChallenge: true,
  recordRefutation: true,
  withdrawReviewRequest: true,
  dismissReviewRequest: true,
  startProposal: true,
  openProposal: true,
  closeProposal: true,
  acceptProposal: true,
  acceptChain: true,
  acceptPatternProposal: true,
  openProposedPattern: true,
  rejectProposal: true,
  setProposalWhy: true,
  reopenProposal: true,
  remakeProposal: true,
  removeProposal: true,
  proposing: true,
  termUses: true,
  glossaryUses: true,
  addTerm: true,
  setTermText: true,
  setTermCategories: true,
  removeTerm: true,
  addGlossary: true,
  setGlossaryName: true,
  addCategory: true,
  setCategoryName: true,
  removeCategory: true,
  addModule: true,
  addModuleInside: true,
  contractParticipants: true,
  contractTable: true,
  addContractModule: true,
  renameModule: true,
  setCaseName: true,
  setPackageDescription: true,
  removeModule: true,
  removePattern: true,
  problems: true,
  find: true,
  connections: true,
  findInProblems: true,
  addChoices: true,
  challengeChoices: true,
  challenge: true,
  defeatChoice: true,
  setDefeated: true,
  clearDeclaration: true,
  multiplicityChoices: true,
  setMultiplicity: true,
  acpChoices: true,
  acpNodeRefusal: true,
  addAcp: true,
  linkAcp: true,
  add: true,
  linkedFiles: true,
  linkFile: true,
  linkFailed: true,
  awayChoices: true,
  addAway: true,
  addModuleReference: true,
  removal: true,
  remove: true,
  acpRemoval: true,
  removeAcp: true,
  lineRemoval: true,
  removeLine: true,
  renumber: true,
  foldStrategy: true,
  addChoice: true,
  removeChoice: true,
  setEvidenceArtifact: true,
  removeResource: true,
  removeArtifact: true,
  citableEvidence: true,
  citeEvidence: true,
  stopCiting: true,
  caseInputs: true,
  setCovers: true,
  moveTargets: true,
  moveNode: true,
  moduleTargets: true,
  moveToModule: true,
  connectTargets: true,
  connectNode: true,
  connectChildren: true,
  connectChild: true,
  showPackage: true,
  showArchitecture: true,
  moveToLine: true,
  setUndeveloped: true,
  setUninstantiated: true,
  setPublic: true,
  clearAwayText: true,
  setSupportedByContract: true,
  addTermContext: true,
  repairJoin: true,
  setText: true,
  setStatementLanguage: true,
  removeStatementText: true,
  addDescription: true,
  setDescriptionText: true,
  removeDescription: true,
  editLanguages: true,
  chooseSecondLanguage: true,
  clearSecondLanguage: true,
  untaggedTexts: true,
  tagUntagged: true,
  setPatternText: true,
  declareParameter: true,
  patternForm: true,
  instantiateForm: true,
  patternSummary: true,
  importQuestions: true,
  usePattern: true,
  patternPreview: true,
  undo: true,
  redo: true,
  history: true,
  openReviewBytes: true,
  openChangesBytes: true,
  closeChanges: true,
  changeImpact: true,
  decideChange: true,
  undecideChange: true,
  dismissSuggestion: true,
  acceptSuggestion: true,
  setLanguage: true,
  readIn: true,
  setSharedLeaves: true,
  setStyle: true,
};

/** The calls `Core` names, each sent to the worker with its arguments, answered with its answer. */
function forwarded(call: (method: string, args: unknown[]) => Promise<unknown>): Pick<Core, Forwarded> {
  return Object.fromEntries(Object.keys(FORWARDED).map((method) => [method, (...args: unknown[]) => call(method, args)])) as unknown as Pick<Core, Forwarded>;
}

/**
 * A save in two calls to the worker: written and checked there, downloaded
 * here, and only then marked saved there, its recovery copy removed. The
 * page says downloaded, not saved.
 */
async function downloaded(written: Written, saved: (revision: number, opening: number) => Promise<SaveResult>): Promise<SaveResult> {
  if (written.result === 'refused') return written;
  download(written.text, written.name);
  return saved(written.revision, written.opening);
}

/** The calls that open a case, which Cancel stops (RS8). */
const OPENS: ReadonlySet<string> = new Set(['open', 'newCase', 'newPattern', 'openProposedPattern']);

/** What a cancelled open answers (RS8): refused, nothing open. */
const CANCELLED: OpenResult = { result: 'refused', code: OPEN_CANCELLED, template: '', arguments: [], line: null, column: null };

/** The core's worker: a new one each time Cancel stops one. */
const newWorker = (): Port => new Worker(new URL('./wasm.worker.ts', import.meta.url), { type: 'module', name: 'assurance-forge-core' });

/** The worker public/splash.js made before this script was there (#2028), and what it said until now. */
interface EarlyCore {
  worker: Port;
  heard: Event[];
}

/** That worker, for the one start that takes it; null where there is none (the development server, a later start). */
function takeEarlyCore(): EarlyCore | null {
  const page = globalThis as { afEarlyCore?: EarlyCore };
  const early = page.afEarlyCore ?? null;
  delete page.afEarlyCore;
  return early;
}

/** The first workers `loadingWorker` made, and why those of them failed that failed before a link took them. */
const firstWorkers = new WeakSet<Port>();
const failedEarly = new WeakMap<Port, StartCause>();
/** Those of them heard to say anything: their script had loaded, and run. */
const spoke = new WeakSet<Port>();

/**
 * Why a worker failed that never said anything (#1382): its script did not
 * come, of which the browser tells nothing but that (nor of one it cannot
 * parse: the page's own script, built alike, has run by then); or it came
 * and stopped as it ran, told with the line, as of any script's error.
 */
function silentCause(event?: Event): StartCause {
  const { lineno, message } = (event ?? {}) as Partial<ErrorEvent>;
  if (!lineno) return startCause('AF-START-005');
  return startCause('AF-START-006', { error: /\b[A-Z][A-Za-z]{0,30}Error\b/.exec(message ?? '')?.[0] ?? null });
}

/**
 * The first worker, made as the page starts and asked at once to download
 * the core (#1110), so the core downloads while the fonts do, before
 * `createWasmCore` links it. `heard` hears the download until then. `make`
 * makes another worker, a test's or an application's own; else the one
 * public/splash.js started (#2028) is taken, and what it has said is heard.
 */
export function loadingWorker(heard: (download: CoreDownload) => void, make: () => Port = newWorker): Port {
  const early = takeEarlyCore();
  // Another core's worker is wanted: that one is no one's.
  if (make !== newWorker) early?.worker.terminate();
  const taken = make === newWorker ? early : null;
  const port = taken?.worker ?? make();
  firstWorkers.add(port);
  // A worker that failed before the link took it (its script not loaded, a
  // deploy having swapped the files under the page) fails now, as a
  // download that failed, and its start when it is asked for: the link,
  // made after, would never hear it.
  const fail = (event?: Event) => {
    if (failedEarly.has(port)) return;
    const cause = spoke.has(port) ? startCause('AF-START-007') : silentCause(event);
    failedEarly.set(port, cause);
    heard({ loaded: 0, total: null, done: false, failed: true, cause });
  };
  // Until the link takes the port over: the download, and how it fails, is heard.
  port.onmessage = (event) => {
    const told = event.data;
    spoke.add(port);
    if ('loading' in told) heard(told.loading);
    else if ('lost' in told || 'poisoned' in told) fail();
  };
  port.onerror = (event) => {
    event.preventDefault();
    fail(event);
  };
  port.onmessageerror = () => fail();
  for (const event of taken?.heard ?? []) {
    if (event.type === 'message') port.onmessage(event as Parameters<NonNullable<Port['onmessage']>>[0]);
    else if (event.type === 'error') port.onerror(event as Parameters<NonNullable<Port['onerror']>>[0]);
    else port.onmessageerror(event as Parameters<NonNullable<Port['onmessageerror']>>[0]);
  }
  // Asked again of a worker asked before, it downloads nothing more.
  // Its own id, 0, which no call of the link's takes: the answer is no one's.
  port.postMessage({ id: 0, method: 'load', args: [] });
  return port;
}

/**
 * Starts the browser's core in its worker. In the tests, `port` stands in
 * for the worker: a port, used for every worker started, or what makes one
 * for each. A port from `loadingWorker` is the first worker only: a core
 * started in place of one stopped is in a new one. `heard` hears the core's
 * download (#1110). `japanese` fetches the two Japanese faces, for a core
 * started without them (#1124): it is asked once a layout wants them, and
 * what it gives is handed to the core, as a setting is, before the layout
 * is asked again. `make` makes every worker after `loadingWorker`'s: the
 * one it was given, or the core started after a Cancel would be another.
 */
export async function createWasmCore(
  fonts: FontBytes,
  language: string,
  port?: Port | (() => Port),
  heard?: (download: CoreDownload) => void,
  japanese?: () => Promise<{ regular: Uint8Array; semiBold: Uint8Array }>,
  wait?: ReturnType<typeof createFacesWait>,
  make: () => Port = newWorker,
): Promise<Core> {
  // The browser tests' build slows a text's answer, every derived read (P6), or each phase of an open (P7), when the page asks.
  // The mode is asked where each switch is named, so that the bundler leaves the name itself out of any other build (check-dist).
  const slowed = (name: string) => Number(new URLSearchParams(location.search).get(name) ?? 0) || 0;
  const slowTexts = import.meta.env.MODE === 'e2e' ? slowed('slowTexts') : 0;
  const slowChecks = import.meta.env.MODE === 'e2e' ? slowed('slowChecks') : 0;
  const slowOpen = import.meta.env.MODE === 'e2e' ? slowed('slowOpen') : 0;
  // loadingWorker's port is the first worker, and any after are new ones; another port given is every worker.
  let first = typeof port === 'object' && firstWorkers.has(port) ? port : null;
  const early = first ? failedEarly.get(first) : undefined;
  if (first && early) {
    first.terminate();
    throw new StartError('core', '', early);
  }
  const given = typeof port === 'object' && first === null ? port : null;
  const ports =
    typeof port === 'function'
      ? port
      : given
        ? () => given
        : () => {
            const made = first ?? make();
            first = null;
            return made;
          };
  // Each phase of an open heard, from whichever worker runs it (RS9).
  const hearing = new Set<(heard: OpenPhaseHeard) => void>();
  // The opens sent to the worker running now, counted as it counts them:
  // a phase is heard only of the last, not of one the page has since
  // given up for another (RS9).
  let opens = 0;
  const starting = ports();
  // Held for as long as this core runs, in whichever worker: a copy it keeps
  // is not offered in another tab meanwhile (#1828).
  const tab = holdTab();
  const link = createLink(
    starting,
    (phase, open) => {
      if (open !== opens) return;
      for (const heard of hearing) heard({ phase: phase as OpenPhase, name: null });
    },
    (download) => {
      spoke.add(starting);
      heard?.(download);
    },
    tab.letGo,
  );
  // The link hears that its worker failed; how, where the worker never spoke, is kept here.
  let silent: StartCause | null = null;
  const linked = starting.onerror;
  starting.onerror = (event) => {
    if (!spoke.has(starting)) silent = silentCause(event);
    linked?.(event);
  };
  // The fonts are copied to the worker: the page draws with the same bytes.
  const start = { method: 'start', args: [fonts, language, slowTexts, slowChecks, slowOpen, tab.id] };
  try {
    await link.call(start.method, start.args);
  } catch (error) {
    link.dispose();
    const match = /font-unreadable:(\w+)/.exec(String(error));
    if (match) throw new StartError('font-unreadable', match[1], startCause('AF-START-008'));
    throw new StartError('core', '', silent ?? startCause('AF-START-007', { error: errorOf(error) }));
  }
  // The settings the page gave the core last, given again to a core started
  // in place of one stopped (RS8), before anything else reaches it.
  const settings = new Map<string, unknown[]>();
  const setting =
    (method: 'setLanguage' | 'setStyle' | 'setSharedLeaves' | 'setAgents' | 'setAgentFindingsCap' | 'tellAgentsPatterns' | 'addJapanese') =>
    (...args: unknown[]) => {
      settings.set(method, args);
      return link.call(method, args);
    };
  /** The worker's own call `method`, as the page calls it. */
  const worker = <K extends keyof WasmCalls>(method: K) => ((...args: unknown[]) => link.call(method, args)) as WasmCalls[K];
  // The browser's link to agents (milestone 5, step 3): af-mcp's calls
  // answered in the worker, as the desktop answers them. The browser tests
  // stand one in to try the dialogs (`?agents=fake`), and dial af-mcp on
  // a port of their own (`?agentsPort=`), in a build made for them.
  const testing = import.meta.env.MODE === 'e2e' ? new URLSearchParams(location.search) : null;
  const agentsWorker = {
    reply: async (instance: string, call: string) => JSON.parse(await worker('agentReply')(instance, call)) as AgentReplied,
    state: (on: boolean, listening: boolean, failed: string | null) => worker('agentsState')(on, listening, failed),
    set: setting('setAgents') as WasmCalls['setAgents'],
    answer: worker('answerAgent'),
    withdrawLibrary: worker('withdrawAgentLibrary'),
    // Gone from the setting given again to a core started in place of one
    // stopped first, so that core never has it back, even should this one
    // stop before it answers (#1280).
    withdrawAlways: async (client: string) => {
      const given = settingWithout(settings.get('setAgents'), client);
      if (given) settings.set('setAgents', given);
      await worker('withdrawAgentAlways')(client);
    },
    // Given again to a core started in place of one stopped, as a setting is.
    setFindingsCap: setting('setAgentFindingsCap') as WasmCalls['setAgentFindingsCap'],
    sessionEnded: worker('agentSessionEnded'),
    tell: worker('tellAgents'),
    // Given again to a core started in place of one stopped, as a setting is.
    tellPatterns: setting('tellAgentsPatterns') as WasmCalls['tellAgentsPatterns'],
  };
  // The mode is a constant of the build: in any other build than the
  // tests' the stand-in, and its code, are left out of the bundle (GP15,
  // `scripts/check-dist.mjs`).
  let web: WebAgents | null = null;
  let agents: AgentsLink;
  if (import.meta.env.MODE === 'e2e' && testing?.get('agents') === 'fake') {
    agents = fakeAgents(agentsWorker);
  } else {
    web = createWebAgents({ port: Number(testing?.get('agentsPort') ?? 0) || undefined, worker: agentsWorker });
    agents = web;
  }
  const calls = forwarded((method, args) => {
    if (OPENS.has(method)) opens += 1;
    const answer = link.call(method, args);
    // A case opened or closed: the questions about the last went with it (DL6).
    if (web && (OPENS.has(method) || method === 'close')) void answer.finally(() => web?.caseChanged()).catch(() => undefined);
    return answer;
  });
  const kept = createWebRecent(calls.open);
  // The desktop's recent files say where each is; the browser's do not. The
  // browser tests stand one in (`?recentFolder=<folder>`), in a build made
  // for them, to try the welcome page with a desktop's paths (#1078).
  const folder = import.meta.env.MODE === 'e2e' ? testing?.get('recentFolder') : null;
  const recent: Recent = folder ? { ...kept, list: async () => (await kept.list()).map((file) => ({ ...file, location: `${folder}\\${file.name}` })) } : kept;
  // The Japanese faces, handed to the core once (#1124), and again to a core
  // started in place of one stopped, as a setting is. A fetch that failed is
  // tried again at the next layout that wants them.
  const handIn = setting('addJapanese') as WasmCalls['addJapanese'];
  let handed: Promise<void> | null = fonts.japaneseRegular.length > 0 ? Promise.resolve() : null;
  const faces = () => {
    handed ??= (async () => {
      if (!japanese) throw new StartError('font-missing', 'japanese');
      const { regular, semiBold } = await japanese();
      // A face the core cannot read is named, as one at the start is.
      await handIn(regular, semiBold).catch((error: unknown) => {
        const match = /font-unreadable:(\w+)/.exec(String(error));
        throw match ? new StartError('font-unreadable', match[1]) : error;
      });
    })().catch((error: unknown) => {
      handed = null;
      throw error;
    });
    return handed;
  };
  return facesOnDemand({
    ...calls,
    setLanguage: setting('setLanguage') as Core['setLanguage'],
    setStyle: setting('setStyle') as Core['setStyle'],
    setSharedLeaves: setting('setSharedLeaves') as Core['setSharedLeaves'],
    onOpenPhase: (heard) => {
      hearing.add(heard);
      return () => void hearing.delete(heard);
    },
    // A worker cannot be interrupted while it runs, but it can be stopped
    // (RS8): the case open before was given up when the open began, so a
    // new core with nothing open takes its place, as the old one was given.
    // The open answers cancelled at once; what was sent after it goes to the
    // new core, in order.
    cancelOpen: async () => {
      if (!link.waitingFor(OPENS)) return;
      const then = [...settings].map(([method, args]) => ({ method, args }));
      // The opens on their way are answered here, not sent again: the new
      // worker counts from the next.
      opens = 0;
      link.restart(ports(), start, then, (call) => (OPENS.has(call.method) ? { value: CANCELLED } : null));
    },
    newCaseShortcut: false,
    save: async (name, revision, reviewRevision) => {
      // The case alone (no review revision) is the closing question's Save,
      // the review answered there: no copy keeps it.
      const saved = await downloaded(await worker('write')(name, revision), (written, opening) =>
        worker('saved')(name, written, opening, reviewRevision === null),
      );
      if (saved.result !== 'saved' || reviewRevision === null) return saved;
      // The review too, when it has changes not saved (SG5 of the agent
      // save plan): a second download, `<case>.review.json`, as Save
      // Review hands over. The case is downloaded whatever comes of it.
      // A history that cannot be read leaves the review as it is: the
      // status bar says whether it is saved once one can.
      const past = await calls.history().catch(() => null);
      // One with nothing in it has changes only when it held something when
      // last saved or opened (RR8): its report is handed over, emptied.
      if (!past?.reviewModified) return saved;
      let review: SaveResult;
      try {
        // Handed over once the first is taken, not on its heels (#1067);
        // waited for before the report is written, so the review is judged
        // as it is when it goes.
        await spacedFromLastDownload();
        // One time for the report's `savedAt` and its save: the copy kept
        // for it goes when that report is opened again.
        const at = Date.now();
        review = await downloaded(await worker('writeReview')(name, revision, reviewRevision, at), (written, opening) =>
          worker('reviewSaved')(name, written, opening, at),
        );
      } catch {
        review = { result: 'refused', code: 'AF-SAVE-007' };
      }
      return { ...saved, review };
    },
    saveAs: null,
    // The case made in the worker, downloaded here as `name` and opened
    // from its bytes in place of the file read-only (GF-2), as a file read
    // by the page is: a recent file.
    importGsnMetamodel: async (name): Promise<ImportOpened> => {
      const made = await worker('importMade')();
      if (made.result === 'refused') return made;
      download(made.xmi, name);
      const bytes = new TextEncoder().encode(made.xmi);
      const result = await calls.open(bytes, name);
      void recent.remember(name, bytes, result);
      return { result: 'imported', file: { name, result } };
    },
    // Save on accept is not offered in the browser (question 6 of the agent save plan).
    acceptProposalSaving: null,
    acceptChainSaving: null,
    saveReview: async (caseName, revision, reviewRevision, at) =>
      downloaded(await worker('writeReview')(caseName, revision, reviewRevision, at), (review, opening) =>
        worker('reviewSaved')(caseName, review, opening, null).then(
          (saved) => (saved.result === 'refused' ? { ...saved, written: true } : saved),
          () => ({ result: 'refused', code: 'AF-SAVE-007', written: true }),
        ),
      ),
    saveReviewAs: null,
    openReviewDialog: null,
    openChangesDialog: null,
    // The browser has no file beside a case. The browser tests stand in a
    // report beside the case opened (`?besideReport=fake`), to try the
    // desktop's question about it (RR9), in a build made for them; one
    // found half a second later (`slow`), as a slow disk would.
    reviewBeside:
      import.meta.env.MODE === 'e2e' && (testing?.get('besideReport') === 'fake' || testing?.get('besideReport') === 'slow')
        ? {
            exists: async () => {
              if (testing?.get('besideReport') === 'slow') await new Promise((resolve) => setTimeout(resolve, 500));
              return true;
            },
            open: async () => null,
          }
        : null,
    saveReviewMarkdown: async (caseName, _revision, text): Promise<SaveResult> => {
      const name = reviewName(caseName, 'md');
      download(text, name, MARKDOWN);
      return { result: 'saved', revision: 0, name };
    },
    saveFindings: async (caseName, _revision, text, format): Promise<SaveResult> => {
      const name = findingsName(caseName, format);
      download(text, name, format === 'csv' ? 'text/csv;charset=utf-8' : MARKDOWN);
      return { result: 'saved', revision: 0, name };
    },
    saveClaimsEvidence: async (caseName, _revision, text): Promise<SaveResult> => {
      const name = claimsEvidenceName(caseName);
      download(text, name, 'text/csv;charset=utf-8');
      return { result: 'saved', revision: 0, name };
    },
    // The core makes the file in the worker; the page downloads it. Nothing
    // leaves the machine.
    exportSvg: async (request): Promise<SaveResult> => {
      const file = await worker('exportSvgFile')(request);
      if (file.result === 'refused') return file;
      download(file.bytes as Uint8Array<ArrayBuffer>, file.name, file.name.endsWith('.zip') ? 'application/zip' : 'image/svg+xml');
      return { result: 'saved', revision: 0, name: file.name };
    },
    exportPage: async (request): Promise<SaveResult> => {
      const file = await worker('exportPageFile')(request);
      if (file.result === 'refused') return file;
      download(file.bytes as Uint8Array<ArrayBuffer>, file.name, file.name.endsWith('.zip') ? 'application/zip' : 'text/html');
      return { result: 'saved', revision: 0, name: file.name };
    },
    closeGuard: null,
    openAddress: null,
    openProductAddress: null,
    agents,
    dispose: () => {
      web?.dispose();
      link.dispose();
    },
    // A page has no command line, and chooses a file with a file input.
    initialFile: async () => null,
    openDialog: null,
    pickPatternFile: null,
    // A page knows no folder: the user picks or drops each linked file (SF2).
    readLinkedFile: null,
    // The recent files stay on the page, in its IndexedDB, and open
    // through the worker: their bytes are copied to it, kept here.
    recent,
    // So do the pattern files picked for the library (TP9), in a store of
    // their own; one opened is a recent file too.
    library: createWebPatterns(calls.open, (name, bytes, result) => void recent.remember(name, bytes, result)),
    // The recovery copy is made, read and kept in the worker, beside the core (R1 to R8).
    recovery: {
      found: worker('recoveryFound'),
      restore: worker('recoveryRestore'),
      discard: worker('recoveryDiscard'),
      next: worker('recoveryNext'),
      keep: worker('recoveryKeep'),
    },
    // So is the report the case's Save hands over (SG5).
    handedOver: {
      waiting: worker('handedOverWaiting'),
      open: worker('handedOverOpen'),
      discard: worker('handedOverDiscard'),
      keeps: worker('handedOverKeeps'),
    },
  }, faces, wait);
}
