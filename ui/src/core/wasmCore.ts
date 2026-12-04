// The browser's core: crates/af-wasm, built by `pnpm wasm` into src/wasm/.

import { fakeAgents } from './fakeAgents';
import init, { WasmCore } from '../wasm/af_wasm';
import { reviewName } from '../reviewFile';
import type {
  AcpChoices,
  AcpRemoval,
  LineRemoval,
  CseRegister,
  EvidenceRegister,
  Glossary,
  Guidelines,
  Proposing,
  ReviewOpened,
  ReviewWrite,
  PacketResult,
  Review,
  ReviewResult,
  GlossaryUses,
  TermUses,
  AddChoices,
  AwayChoices,
  Core,
  DiagramAt,
  EditResult,
  ElementDetails,
  History,
  OpenResult,
  Outline,
  Package,
  Problems,
  RelationshipDetails,
  ConnectTargets,
  MoveTargets,
  MultiplicityChoices,
  Removal,
  SaveResult,
  WriteResult,
} from './Core';
import { inOrder } from './inOrder';
import { createWebRecent } from './webRecent';
import { createWebRecovery, indexedDbRecovery } from './webRecovery';
import { StartError, type FontBytes } from './start';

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

export async function createWasmCore(fonts: FontBytes, language: string): Promise<Core> {
  await init();
  let core: WasmCore;
  try {
    core = new WasmCore(fonts.sansRegular, fonts.sansSemiBold, fonts.japaneseRegular, fonts.japaneseSemiBold, fonts.monoRegular, language);
  } catch (error) {
    // af-wasm refuses a face as `font-unreadable:<FaceName>`.
    const match = /font-unreadable:(\w+)/.exec(String(error));
    throw match ? new StartError('font-unreadable', match[1]) : new StartError('core');
  }
  const slowTexts = import.meta.env.MODE === 'e2e' ? Number(new URLSearchParams(location.search).get('slowTexts') ?? 0) || 0 : 0;
  const parse = <T>(json: string | undefined): T | null => (json === undefined ? null : (JSON.parse(json) as T));
  const recovery = createWebRecovery(core, indexedDbRecovery);
  // Opening, a new case and closing each give up the case open, waiting
  // for its copy to go (R3), and then replace it in the core: one at a
  // time, in the order asked, so a replacement asked first cannot reach
  // the core last and leave it holding another case than the page shows.
  const replacing = inOrder();
  // Opening a file gives up the one open, after the page asked about its
  // changes: their copy goes (R3).
  const open = (bytes: Uint8Array) =>
    replacing(async () => {
      await recovery.giveUp();
      return JSON.parse(core.open(bytes)) as OpenResult;
    });
  return {
    open,
    // The browser keeps no file of it: Save downloads it as `name`. It
    // has no recovery copy (NC3): every new case shares that name.
    newCase: (_name, caseName, packageName) =>
      replacing(async () => {
        await recovery.giveUp();
        recovery.unplaced();
        return JSON.parse(core.newCase(caseName, packageName)) as OpenResult;
      }),
    // A new pattern, as a new case: no file, and no recovery copy (NC3).
    newPattern: (_name, patternName, packageName, identifier, version) =>
      replacing(async () => {
        await recovery.giveUp();
        recovery.unplaced();
        return JSON.parse(core.newPattern(patternName, packageName, identifier, version)) as OpenResult;
      }),
    newCaseShortcut: false,
    // The methods below throw `core-serialize` if the core's answer cannot be
    // written, which is the core's failure, not the file's.
    close: () =>
      replacing(async () => {
        await recovery.giveUp();
        core.close();
      }),
    diagram: async () => parse<DiagramAt>(core.diagram()),
    element: async (id) => parse<ElementDetails>(core.element(id)),
    relationship: async (id) => parse<RelationshipDetails>(core.relationship(id)),
    outline: async () => parse<Outline>(core.outline()),
    packages: async () => JSON.parse(core.packages()) as Package[],
    evidence: async () => parse<EvidenceRegister>(core.evidence()),
    setEvidenceLocation: async (evidence, resource, newPackageName, text) =>
      JSON.parse(core.setEvidenceLocation(evidence, resource ?? undefined, newPackageName, text)) as EditResult,
    cse: async () => parse<CseRegister>(core.cse()),
    glossary: async () => parse<Glossary>(core.glossary()),
    guidelines: async () => parse<Guidelines>(core.guidelines()),
    review: async () => parse<Review>(core.review()),
    fileFinding: async (node, guidelines, problem, repair, reviewer, at) =>
      JSON.parse(core.fileFinding(node, guidelines, problem, repair ?? undefined, reviewer ?? undefined, at)) as ReviewResult,
    editFinding: async (id, guidelines, problem, repair, at) =>
      JSON.parse(core.editFinding(id, guidelines, problem, repair ?? undefined, at)) as ReviewResult,
    resolveFinding: async (id, by, note, at) => JSON.parse(core.resolveFinding(id, by ?? undefined, note ?? undefined, at)) as ReviewResult,
    reopenFinding: async (id) => JSON.parse(core.reopenFinding(id)) as ReviewResult,
    confirmFinding: async (id) => JSON.parse(core.confirmFinding(id)) as ReviewResult,
    removeFinding: async (id) => JSON.parse(core.removeFinding(id)) as ReviewResult,
    packet: async (node, intent) => JSON.parse(core.packet(node, intent ?? undefined)) as PacketResult,
    markNothingFound: async (node, pass, by, at) => JSON.parse(core.markNothingFound(node, pass ?? undefined, by ?? undefined, at)) as ReviewResult,
    removeMark: async (node, pass) => JSON.parse(core.removeMark(node, pass ?? undefined)) as ReviewResult,
    askReview: async (scope, nodes, by, at) => JSON.parse(core.askReview(scope, nodes, by ?? undefined, at)) as ReviewResult,
    withdrawReviewRequest: async (id, at) => JSON.parse(core.withdrawReviewRequest(id, at)) as ReviewResult,
    dismissReviewRequest: async (id, at) => JSON.parse(core.dismissReviewRequest(id, at)) as ReviewResult,
    startProposal: async (answers, by, at) => JSON.parse(core.startProposal(answers ?? undefined, by ?? undefined, at)) as EditResult,
    openProposal: async (id) => JSON.parse(core.openProposal(id)) as EditResult,
    closeProposal: async (at) => JSON.parse(core.closeProposal(at)) as EditResult,
    acceptProposal: async (id, resolve, by, at) => JSON.parse(core.acceptProposal(id, resolve ?? undefined, by ?? undefined, at)) as EditResult,
    acceptChain: async (ids, resolve, by, at) => JSON.parse(core.acceptChain(ids, JSON.stringify(resolve), by ?? undefined, at)) as EditResult,
    rejectProposal: async (id, by, note, at) => JSON.parse(core.rejectProposal(id, by ?? undefined, note ?? undefined, at)) as ReviewResult,
    remakeProposal: async (id, at) => JSON.parse(core.remakeProposal(id, at)) as ReviewResult,
    removeProposal: async (id, at) => JSON.parse(core.removeProposal(id, at)) as EditResult,
    proposing: async () => parse<Proposing>(core.proposing()),
    termUses: async () => parse<TermUses>(core.termUses()),
    glossaryUses: async (id) => parse<GlossaryUses>(core.glossaryUses(id)),
    addTerm: async (packageId, newPackageName, name, text) =>
      JSON.parse(core.addTerm(packageId ?? undefined, newPackageName, name, text)) as EditResult,
    setTermText: async (id, field, text) => JSON.parse(core.setTermText(id, field, text)) as EditResult,
    setTermCategories: async (id, categories) => JSON.parse(core.setTermCategories(id, categories)) as EditResult,
    removeTerm: async (id) => JSON.parse(core.removeTerm(id)) as EditResult,
    addCategory: async (packageId, newPackageName, name) =>
      JSON.parse(core.addCategory(packageId ?? undefined, newPackageName, name)) as EditResult,
    setCategoryName: async (id, name) => JSON.parse(core.setCategoryName(id, name)) as EditResult,
    removeCategory: async (id) => JSON.parse(core.removeCategory(id)) as EditResult,
    addModule: async (beside, name) => JSON.parse(core.addModule(beside ?? undefined, name)) as EditResult,
    renameModule: async (id, name) => JSON.parse(core.renameModule(id, name)) as EditResult,
    removeModule: async (id, revision) => JSON.parse(core.removeModule(id, revision)) as EditResult,
    problems: async () => parse<Problems>(core.problems()),
    addChoices: async (parent) => parse<AddChoices>(core.addChoices(parent ?? undefined)),
    challengeChoices: async (at, line) => parse<AddChoices>(core.challengeChoices(at, line?.from, line?.to)),
    challenge: async (at, line, kind, revision) => JSON.parse(core.challenge(at, line?.from, line?.to, kind, revision)) as EditResult,
    multiplicityChoices: async (relationship, line) => parse<MultiplicityChoices>(core.multiplicityChoices(relationship, line.from, line.to)),
    setMultiplicity: async (relationship, line, kind, revision) =>
      JSON.parse(core.setMultiplicity(relationship, line.from, line.to, kind ?? undefined, revision)) as EditResult,
    acpChoices: async (relationship, line) => parse<AcpChoices>(core.acpChoices(relationship, line.from, line.to)),
    acpNodeRefusal: async (id) => core.acpNodeRefusal(id) ?? null,
    addAcp: async (relationship, line, kind, packageName, revision) =>
      JSON.parse(core.addAcp(relationship, line.from, line.to, kind, packageName, revision)) as EditResult,
    linkAcp: async (relationship, line, claim, revision) =>
      JSON.parse(core.linkAcp(relationship, line.from, line.to, claim, revision)) as EditResult,
    add: async (parent, kind, revision) => JSON.parse(core.add(parent ?? undefined, kind, revision)) as EditResult,
    awayChoices: async (parent) => parse<AwayChoices>(core.awayChoices(parent)),
    addAway: async (parent, kind, cites, asContext, revision) => JSON.parse(core.addAway(parent, kind, cites, asContext, revision)) as EditResult,
    removal: async (id) => parse<Removal>(core.removal(id)),
    remove: async (id, revision) => JSON.parse(core.remove(id, revision)) as EditResult,
    acpRemoval: async (relationship, claim) => parse<AcpRemoval>(core.acpRemoval(relationship, claim)),
    removeAcp: async (relationship, claim, withArgument, revision) =>
      JSON.parse(core.removeAcp(relationship, claim, withArgument, revision)) as EditResult,
    lineRemoval: async (relationship, line) => parse<LineRemoval>(core.lineRemoval(relationship, line.from, line.to)),
    removeLine: async (relationship, line, revision) =>
      JSON.parse(core.removeLine(relationship, line.from, line.to, revision)) as EditResult,
    renumber: async (elements, revision) => JSON.parse(core.renumber(elements, revision)) as EditResult,
    foldStrategy: async (id, revision) => JSON.parse(core.foldStrategy(id, revision)) as EditResult,
    setEvidenceArtifact: async (evidence, artifact, newPackageName, field, text) =>
      JSON.parse(core.setEvidenceArtifact(evidence, artifact ?? undefined, newPackageName, field, text)) as EditResult,
    removeResource: async (resource, revision) => JSON.parse(core.removeResource(resource, revision)) as EditResult,
    moveTargets: async (id) => parse<MoveTargets>(core.moveTargets(id)),
    moveNode: async (id, to, revision) => JSON.parse(core.moveNode(id, to ?? undefined, revision)) as EditResult,
    connectTargets: async (id) => parse<ConnectTargets>(core.connectTargets(id)),
    connectNode: async (id, to, revision) => JSON.parse(core.connectNode(id, to, revision)) as EditResult,
    showPackage: async (id) => core.showPackage(id ?? undefined),
    moveToLine: async (id, line, revision) => JSON.parse(core.moveToLine(id, line.relationship, line.from, line.to, revision)) as EditResult,
    setUndeveloped: async (id, undeveloped, revision) => JSON.parse(core.setUndeveloped(id, undeveloped, revision)) as EditResult,
    setUninstantiated: async (id, uninstantiated, revision) => JSON.parse(core.setUninstantiated(id, uninstantiated, revision)) as EditResult,
    addTermContext: async (node, term, revision) => JSON.parse(core.addTermContext(node, term, revision)) as EditResult,
    repairJoin: async (id, relationship, revision) => JSON.parse(core.repairJoin(id, relationship, revision)) as EditResult,
    setText: async (id, field, text) => {
      const answer = JSON.parse(core.setText(id, field, text)) as EditResult;
      // The browser tests stand in the desktop's slower answer, in a build
      // made for them, to try what a click does while one is on its way.
      if (slowTexts > 0) await new Promise((resolve) => setTimeout(resolve, slowTexts));
      return answer;
    },
    undo: async () => JSON.parse(core.undo()) as EditResult,
    redo: async () => JSON.parse(core.redo()) as EditResult,
    history: async () => JSON.parse(core.history()) as History,
    // The browser downloads what the core wrote and checked (plan decision S7).
    // It cannot tell whether the user kept the download: the page says it
    // was downloaded, not saved.
    save: async (name, revision): Promise<SaveResult> => {
      const written = JSON.parse(core.write()) as WriteResult;
      if (written.result === 'refused') return written;
      if (written.revision !== revision) return { result: 'refused', code: 'AF-SAVE-006' };
      download(written.xmi, name);
      if (!core.markSaved(written.revision)) return { result: 'refused', code: 'AF-SAVE-006' };
      // The changes are in the download: their copy goes (R3).
      await recovery.saved(name);
      return { result: 'saved', revision: written.revision, name };
    },
    saveAs: null,
    // A review report is downloaded beside wherever the browser keeps
    // downloads (RR7): the page says downloaded, not saved.
    saveReview: async (caseName, revision, reviewRevision, at): Promise<SaveResult> => {
      const history = JSON.parse(core.history()) as History;
      const written = JSON.parse(core.writeReview(caseName, at)) as ReviewWrite;
      if (written.result === 'refused') return written;
      if (history.revision !== revision || written.reviewRevision !== reviewRevision) return { result: 'refused', code: 'AF-REPORT-009' };
      const name = reviewName(caseName, 'json');
      download(written.json, name);
      if (!core.markReviewSaved(written.reviewRevision)) return { result: 'refused', code: 'AF-REPORT-009' };
      // With the case saved too, nothing is left for a copy to keep (RR8).
      if (!history.modified) await recovery.saved(caseName);
      return { result: 'saved', revision: written.reviewRevision, name };
    },
    saveReviewAs: null,
    openReviewDialog: null,
    openReviewBytes: async (bytes, at) => JSON.parse(core.openReview(bytes, at)) as ReviewOpened,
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
    setLanguage: async (language) => core.setLanguage(language),
    setCseProblems: async (on) => core.setCseProblems(on),
    setStyle: async (style) =>
      core.setStyle(style.textSize, style.textLineHeight, style.identifierSize, style.identifierLineHeight),
    dispose: () => core.free(),
    // A page has no command line, and chooses a file with a file input.
    initialFile: async () => null,
    openDialog: null,
    recent: createWebRecent(open),
    recovery,
  };
}
