// The browser's core: crates/af-wasm, built by `pnpm wasm` into src/wasm/,
// run in a Web Worker of its own (wasm.worker.ts; P5 of
// docs/roadmap/responsiveness.md), with the recovery copy beside it. This is
// the page's side: each call of `Core` a message to the worker, and what
// only a page can do: downloads, the recent files, the agents' stand-in.

import { fakeAgents } from './fakeAgents';
import { reviewName } from '../reviewFile';
import type { Core, SaveResult } from './Core';
import { createWebRecent } from './webRecent';
import { StartError, type FontBytes } from './start';
import type { Forwarded, WasmCalls, Written } from './wasmCalls';
import { createLink, type Port } from './workerLink';

/** Hands `text` to the browser as a download named `name`: where the browser keeps downloads. */
export function download(text: string, name: string): void {
  const url = URL.createObjectURL(new Blob([text], { type: 'application/xml' }));
  const link = document.createElement('a');
  link.href = url;
  link.download = name;
  link.hidden = true;
  document.body.append(link);
  link.click();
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
  outline: true,
  packages: true,
  evidence: true,
  setEvidenceLocation: true,
  cse: true,
  glossary: true,
  guidelines: true,
  review: true,
  rebaseNext: true,
  fileFinding: true,
  editFinding: true,
  resolveFinding: true,
  reopenFinding: true,
  confirmFinding: true,
  removeFinding: true,
  packet: true,
  markNothingFound: true,
  removeMark: true,
  askReview: true,
  withdrawReviewRequest: true,
  dismissReviewRequest: true,
  startProposal: true,
  openProposal: true,
  closeProposal: true,
  acceptProposal: true,
  acceptChain: true,
  rejectProposal: true,
  remakeProposal: true,
  removeProposal: true,
  proposing: true,
  termUses: true,
  glossaryUses: true,
  addTerm: true,
  setTermText: true,
  setTermCategories: true,
  removeTerm: true,
  addCategory: true,
  setCategoryName: true,
  removeCategory: true,
  addModule: true,
  renameModule: true,
  removeModule: true,
  problems: true,
  addChoices: true,
  challengeChoices: true,
  challenge: true,
  multiplicityChoices: true,
  setMultiplicity: true,
  acpChoices: true,
  acpNodeRefusal: true,
  addAcp: true,
  linkAcp: true,
  add: true,
  awayChoices: true,
  addAway: true,
  removal: true,
  remove: true,
  acpRemoval: true,
  removeAcp: true,
  lineRemoval: true,
  removeLine: true,
  renumber: true,
  foldStrategy: true,
  setEvidenceArtifact: true,
  removeResource: true,
  moveTargets: true,
  moveNode: true,
  connectTargets: true,
  connectNode: true,
  showPackage: true,
  moveToLine: true,
  setUndeveloped: true,
  setUninstantiated: true,
  addTermContext: true,
  repairJoin: true,
  setText: true,
  undo: true,
  redo: true,
  history: true,
  openReviewBytes: true,
  setLanguage: true,
  setCseProblems: true,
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

/** Starts the browser's core in its worker, from `port` in the tests. */
export async function createWasmCore(fonts: FontBytes, language: string, port?: Port): Promise<Core> {
  // The browser tests' build slows a text's answer, or every derived read (P6), when the page asks.
  const slowed = (name: string) => (import.meta.env.MODE === 'e2e' ? Number(new URLSearchParams(location.search).get(name) ?? 0) || 0 : 0);
  const slowTexts = slowed('slowTexts');
  const slowChecks = slowed('slowChecks');
  const link = createLink(port ?? new Worker(new URL('./wasm.worker.ts', import.meta.url), { type: 'module', name: 'assurance-forge-core' }));
  try {
    // The fonts are copied to the worker: the page draws with the same bytes.
    await link.call('start', [fonts, language, slowTexts, slowChecks]);
  } catch (error) {
    link.dispose();
    const match = /font-unreadable:(\w+)/.exec(String(error));
    throw match ? new StartError('font-unreadable', match[1]) : new StartError('core');
  }
  /** The worker's own call `method`, as the page calls it. */
  const worker = <K extends keyof WasmCalls>(method: K) => ((...args: unknown[]) => link.call(method, args)) as WasmCalls[K];
  const calls = forwarded(link.call);
  return {
    ...calls,
    newCaseShortcut: false,
    save: async (name, revision) => downloaded(await worker('write')(name, revision), (at, opening) => worker('saved')(name, at, opening)),
    saveAs: null,
    saveReview: async (caseName, revision, reviewRevision, at) =>
      downloaded(await worker('writeReview')(caseName, revision, reviewRevision, at), (review, opening) => worker('reviewSaved')(caseName, review, opening)),
    saveReviewAs: null,
    openReviewDialog: null,
    reviewBeside: null,
    saveReviewMarkdown: async (caseName, text): Promise<SaveResult> => {
      const name = reviewName(caseName, 'md');
      download(text, name);
      return { result: 'saved', revision: 0, name };
    },
    closeGuard: null,
    // The browser's link to agents is step 3. The browser tests stand one
    // in, in a build made for them, to try the dialogs.
    agents:
      import.meta.env.MODE === 'e2e' && new URLSearchParams(location.search).get('agents') === 'fake' ? fakeAgents() : null,
    dispose: () => link.dispose(),
    // A page has no command line, and chooses a file with a file input.
    initialFile: async () => null,
    openDialog: null,
    // The recent files stay on the page, in its IndexedDB, and open
    // through the worker: their bytes are copied to it, kept here.
    recent: createWebRecent(calls.open),
    // The recovery copy is made, read and kept in the worker, beside the core (R1 to R8).
    recovery: {
      found: worker('recoveryFound'),
      restore: worker('recoveryRestore'),
      discard: worker('recoveryDiscard'),
      keep: worker('recoveryKeep'),
    },
  };
}
