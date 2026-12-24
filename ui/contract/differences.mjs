// Where the browser and the desktop differ on purpose, each with why
// (docs/testing/contract.md). An entry that no longer holds fails the
// comparison, so this stays the truth.

const both = (names, web, desktop) => Object.fromEntries(names.map((name) => [name, { web, desktop }]));

/** The members of the core one runtime serves otherwise. */
export const MEMBERS = {
  // The desktop has files and the system's dialogs; a page has a file input and downloads.
  ...both(['openDialog', 'openReviewDialog', 'openChangesDialog', 'pickPatternFile', 'saveAs', 'saveReviewAs', 'library.addFolder'], 'null', 'function'),
  // A folder it may read: the report beside the case, a file the case cites, a copy set aside.
  reviewBeside: { web: 'null', desktop: 'object' },
  ...both(['reviewBeside.exists', 'reviewBeside.open', 'recovery.next'], undefined, 'function'),
  readLinkedFile: { web: 'null', desktop: 'function' },
  // Save on accept writes the file with no question, which a page cannot (SG9).
  ...both(['acceptProposalSaving', 'acceptChainSaving'], 'null', 'function'),
  // A window the application may hold open to ask; a page has beforeunload.
  closeGuard: { web: 'null', desktop: 'object' },
  ...both(['closeGuard.listen', 'closeGuard.quit'], undefined, 'function'),
  // Links leave the desktop's window through the shell; in a browser they are links.
  ...both(['openAddress', 'openProductAddress'], 'null', 'function'),
  // Patterns the page read, kept as copies in the browser.
  'library.addFiles': { web: 'function', desktop: 'null' },
  // The review a download handed over, kept in the browser (SG5): the desktop knows it wrote it.
  handedOver: { web: 'object', desktop: 'null' },
  ...both(['handedOver.discard', 'handedOver.keeps', 'handedOver.open', 'handedOver.waiting'], 'function', undefined),
  // The Japanese faces fetched when a layout wants them (#1124): the desktop carries them.
  japaneseFaces: { web: 'function', desktop: undefined },
  // A page pairs with af-mcp by a code (WL5); the desktop runs the link, and shows the bundle's file.
  ...both(['agents.caseChanged', 'agents.codeCopied', 'agents.dispose'], 'function', undefined),
  'agents.openFile': { web: undefined, desktop: 'function' },
  // The AI tools on this computer, which a web page cannot reach (#1619).
  'agents.tools': { web: undefined, desktop: 'object' },
};

const DIALOG = 'asks where to save in a dialog on the desktop, which would wait for a person; the file is the page’s own text or the core’s export, tested in af-api and ui/e2e';
const AGENTS = 'the link to an agent is each shell’s own: af-desktop’s tests, crates/af-mcp and ui/e2e/web-agents.spec.ts';
const KEPT = 'what the shell keeps for the user on this machine, which a run must not change: af-desktop’s tests, webRecent.test.ts, webPatterns.test.ts';

/** What both serve and the steps do not ask. */
export const NOT_ASKED = {
  exportPage: DIALOG,
  exportSvg: DIALOG,
  importGsnMetamodel: DIALOG,
  saveClaimsEvidence: DIALOG,
  saveFindings: DIALOG,
  saveReviewMarkdown: DIALOG,
  cancelOpen: 'a race with an open on its way: open_cancel.rs, open-phases.spec.ts',
  onOpenPhase: 'heard as events, whose time differs: open_cancel.rs, open-phases.spec.ts',
  initialFile: 'the run’s own start on the desktop; none in a browser',
  dispose: 'ends the core',
  ...Object.fromEntries(['answer', 'listen', 'server', 'set', 'setChallenges', 'setFindingsCap', 'state', 'tell', 'tellPatterns', 'withdrawAlways', 'withdrawLibrary'].map((name) => [`agents.${name}`, AGENTS])),
  ...Object.fromEntries(['library.list', 'library.open', 'library.remove', 'library.text', 'recent.clear', 'recent.list', 'recent.open', 'recent.remember'].map((name) => [name, KEPT])),
};
