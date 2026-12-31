// The browser's core as its worker answers the page (serveCore.ts): the
// calls of `Core` that reach af-wasm, with the recovery copy beside them in
// the worker (P5 of docs/roadmap/responsiveness.md). The page keeps what only
// it can do (wasmCore.ts): downloads, recent files, the agents' stand-in.

import type { WasmCore } from '../wasm/af_wasm';
import type {
  FindConnections,
  Found,
  KeptReview,
  LibraryPattern,
  AgentAnswer,
  ReviewAsk,
  ShellAgents,
  AcpChoices,
  AcpRemoval,
  LineRemoval,
  CseRegister,
  EvidenceRegister,
  CaseInputs,
  CitableEvidence,
  Glossary,
  Guidelines,
  Proposing,
  ReviewOpened,
  ChangeImpact,
  ChangesOpened,
  ReviewWrite,
  PacketResult,
  Rebasing,
  Review,
  ReviewResult,
  RecordResult,
  GlossaryUses,
  TermUses,
  AddChoices,
  DefeatChoice,
  AwayChoices,
  LinkedFile,
  LinkResult,
  ContractParticipants,
  ContractTable,
  Core,
  DiagramAt,
  EditLanguages,
  SecondLanguage,
  UntaggedTexts,
  EditResult,
  ElementDetails,
  History,
  ImportQuestions,
  ImportResult,
  OpenResult,
  Legend,
  Outline,
  Overview,
  OverviewPicture,
  Package,
  ExportSplitOffer,
  Problems,
  ModuleLine,
  RelationshipDetails,
  ConnectTargets,
  ModuleTargets,
  MoveTargets,
  MultiplicityChoices,
  Removal,
  SaveResult,
  SvgExport,
  PageExport,
  WriteResult,
  PatternFormResult,
  InstantiateFormResult,
  PatternSummaryResult,
  PatternPreview,
} from './Core';
import { reviewName } from './reviewFile';
import { inOrder } from './inOrder';
import { JsonText } from './workerLink';
import { newId, tabsOf } from './tabLock';
import { createWebRecovery, indexedDbRecovery } from './webRecovery';

/** What the page serves itself, or serves with its own work after the worker's: wasmCore.ts. */
type OnThePage =
  | 'newCaseShortcut'
  | 'saveAs'
  | 'acceptProposalSaving'
  | 'acceptChainSaving'
  | 'saveReviewAs'
  | 'openReviewDialog'
  | 'openChangesDialog'
  | 'reviewBeside'
  | 'closeGuard'
  | 'openAddress'
  | 'openProductAddress'
  | 'agents'
  | 'recent'
  | 'library'
  | 'recovery'
  | 'handedOver'
  | 'dispose'
  | 'initialFile'
  | 'openDialog'
  | 'pickPatternFile'
  | 'readLinkedFile'
  | 'saveReviewMarkdown'
  | 'saveFindings'
  | 'saveClaimsEvidence'
  | 'exportSvg'
  | 'exportPage'
  | 'save'
  | 'saveReview'
  | 'importGsnMetamodel'
  | 'onOpenPhase'
  | 'cancelOpen'
  // The Japanese faces' fetch (#1124): facesOnDemand.ts.
  | 'japaneseFaces';

/** The calls of `Core` the worker answers as `Core` names them, by the same name and arguments. */
export type Forwarded = Exclude<keyof Core, OnThePage>;

/**
 * A save's first half, in the worker: the text the page downloads as
 * `name`, at `revision`, written from the case opened as `opening`; or why
 * there is none.
 */
export type Written = { result: 'written'; revision: number; opening: number; name: string; text: string } | { result: 'refused'; code: string };

/** A file the core made for the page to download (`Core.exportSvg`), or why there is none. */
export type Exported = { result: 'exported'; name: string; bytes: Uint8Array } | { result: 'refused'; code: string };

/**
 * An export af-wasm drew, its faces not yet embedded (`af_export::Export` as
 * JSON), packed by the export module (crates/af-export-wasm), which the
 * worker loads the first time someone exports (DX3).
 */
export type Pack = (unpacked: string) => Promise<Exported>;

/**
 * The SHA-256 digest of a case's file, in hex: which case a report the
 * browser keeps from File ▸ Save is for (SG5). Null where the browser has
 * no digest to give (a page not in a secure context): the report is kept
 * by the case's name alone.
 */
export async function caseDigest(bytes: Uint8Array): Promise<string | null> {
  try {
    const digest = new Uint8Array(await crypto.subtle.digest('SHA-256', bytes as Uint8Array<ArrayBuffer>));
    return Array.from(digest, (byte) => byte.toString(16).padStart(2, '0')).join('');
  } catch {
    return null;
  }
}

/** What the worker answers, by name: the calls of `Core`, a save's two halves and the recovery copy's. */
export interface WasmCalls extends Pick<Core, Forwarded> {
  /** `Core.save`'s first half: the case written and checked, at `revision`; nothing is marked saved. */
  write(name: string, revision: number): Promise<Written>;
  /** `Core.importGsnMetamodel`'s first half: the case made and checked, for the page to download and open. */
  importMade(): Promise<ImportResult>;
  /**
   * Its second half, once the page has downloaded what was written at
   * `revision` of `opening`: marked saved, its copy gone (R3).
   * `reviewAnswered`: the case alone, from the closing question, where the
   * review was saved or given up: no copy keeps it.
   */
  saved(name: string, revision: number, opening: number, reviewAnswered?: boolean): Promise<SaveResult>;
  /** `Core.saveReview`'s first half: the review written and checked; nothing is marked saved. */
  writeReview(caseName: string, revision: number, reviewRevision: number, at: number): Promise<Written>;
  /**
   * Its second half, once the page has downloaded the report at
   * `reviewRevision`. `handedOver`: the report's `savedAt` when it was the
   * second download of the case's Save (SG5), which is kept until the
   * review is saved beyond doubt; null for Save Review.
   */
  reviewSaved(caseName: string, reviewRevision: number, opening: number, handedOver: number | null): Promise<SaveResult>;
  /** `Core.handedOver.waiting`: the reports kept for the case opened as `name`. */
  handedOverWaiting(name: string): Promise<KeptReview[]>;
  /** `Core.handedOver.open`: its review brought back with changes not saved, as no file may hold it; the report kept goes. */
  handedOverOpen(id: string, at: number): Promise<ReviewOpened>;
  /** `Core.handedOver.discard`. */
  handedOverDiscard(id: string): Promise<void>;
  /** `Core.handedOver.keeps`. */
  handedOverKeeps(): Promise<boolean>;
  /** `Core.exportSvg`'s file, which the page downloads. */
  exportSvgFile(request: SvgExport): Promise<Exported>;
  /** `Core.exportPage`'s file, which the page downloads. */
  exportPageFile(request: PageExport): Promise<Exported>;
  recoveryFound: Core['recovery']['found'];
  recoveryRestore: Core['recovery']['restore'];
  recoveryDiscard: Core['recovery']['discard'];
  recoveryNext: NonNullable<Core['recovery']['next']>;
  recoveryKeep: Core['recovery']['keep'];
  /** The web link (milestone 5, step 3, WL9): af-mcp's call answered on the core as the desktop answers it; `AgentReplied` as JSON text. */
  agentReply(instance: string, call: string): Promise<string>;
  /** The agents, with the page's own `on`, `listening` and `failed` (DL10). */
  agentsState(on: boolean, listening: boolean, failed: string | null): Promise<ShellAgents>;
  /** Agents (MCP) on or off, with the clients always allowed to file (DL5, DL7). */
  setAgents(on: boolean, always: string[]): Promise<void>;
  /** The user's answer to an agent's question (DL6, DL7), with whether they included their pattern library (TP15, #900). */
  answerAgent(id: string, answer: AgentAnswer, library: boolean): Promise<void>;
  /** The user stops sharing their pattern library with a client (TP15, #900). */
  withdrawAgentLibrary(client: string): Promise<void>;
  /** The user withdraws Always for this client from a client (#1280). */
  withdrawAgentAlways(client: string): Promise<void>;
  /** af-mcp's session ended: what it asked and the user has not answered is withdrawn (#1761), and what was allowed it alone ends (#1815). */
  agentSessionEnded(session: string): Promise<void>;
  /** How many findings an agent files before the user is asked (#1151). */
  setAgentFindingsCap(cap: number): Promise<void>;
  /** The review request, the node selected and the case's name, for `review_request` and the answers (DL16). */
  tellAgents(asked: ReviewAsk | null, selected: string | null, caseName: string | null): Promise<void>;
  /** The library's patterns, for an agent's `patterns` and `pattern` over the web link (TP15, #900). */
  tellAgentsPatterns(patterns: LibraryPattern[]): Promise<void>;
  /** The two Japanese faces, fetched once a text needs them (#1124): refused as `font-unreadable:<face>`. */
  addJapanese(regular: Uint8Array, semiBold: Uint8Array): Promise<void>;
}

/**
 * The calls on `core`, started; `tell` hears each phase of an open as it
 * starts (RS9), with the open's number: the opens (a file, a new case or
 * pattern) are counted from 1 as they arrive, in the order the page sent
 * them, so the page knows whose phase it is. In the browser tests' build only, `slowTexts` delays a
 * text's answer, `slowChecks` makes each derived read (the problem list,
 * the registers, the glossary, the term uses, the proposal open, the
 * review, a proposal made again) hold the worker that long first, as a
 * long check holds the core (P6), and `slowOpen` makes each phase of an
 * open hold it that long, as a large case's does (P7).
 */
export function createWasmCalls(
  core: WasmCore,
  pack: Pack,
  slowTexts: number,
  slowChecks = 0,
  slowOpen = 0,
  tell: (phase: string, open: number) => void = () => undefined,
  tab = newId(),
): WasmCalls {
  // An answer the worker only passes on crosses to the page as the core's
  // JSON text, and the page parses it (wasmCore.ts): a string is copied at
  // once, where a large answer copied as objects (the diagram, the problem
  // list) took longer than the page's own parse of it.
  const answered = <T>(json: string): T => new JsonText(json) as unknown as T;
  const parse = <T>(json: string | undefined): T | null => (json === undefined ? null : answered<T>(json));
  const recovery = createWebRecovery(core, indexedDbRecovery, tabsOf(tab));
  // An export af-wasm drew, packed by the export module; or why there is none.
  const packDrawn = async (drawn: { refused?: string | null; unpacked: string; free(): void }): Promise<Exported> => {
    let unpacked: string;
    try {
      if (drawn.refused !== undefined && drawn.refused !== null) return { result: 'refused', code: drawn.refused };
      unpacked = drawn.unpacked;
    } finally {
      drawn.free();
    }
    return pack(unpacked);
  };
  // Holds the worker, as the core's own long work does: nothing else runs meanwhile.
  const hold = (ms: number) => {
    const until = performance.now() + ms;
    while (performance.now() < until);
  };
  const checked = <T>(read: () => T): T => {
    if (slowChecks > 0) hold(slowChecks);
    return read();
  };
  // Each phase of the open numbered `open` told as it starts; in the
  // tests' build, held a while in it.
  const phase = (open: number) => (code: string) => {
    tell(code, open);
    if (slowOpen > 0) hold(slowOpen);
  };
  // The opens arrived, each numbered as it arrives.
  let opens = 0;
  // Opening, a new case and closing each give up the case open, waiting
  // for its copy to go (R3), and then replace it in the core: one at a
  // time, in the order asked, so a replacement asked first cannot reach
  // the core last and leave it holding another case than the page shows.
  const replacing = inOrder();
  // Counts the cases opened (a file, a new case or pattern) and closed: a
  // save's second half names the opening its first half wrote from, and is
  // refused for another. The review's revision starts again with each case,
  // so it alone could take an old download for another case's review.
  let opening = 0;
  // The review's report written last, until its download is said: what the
  // case's Save hands over is kept from it (SG5).
  let lastReport: { reviewRevision: number; savedAt: number; text: string } | null = null;
  // The digest of the case's file last written by Save, and of the file
  // opened: which case a report kept is for (SG5).
  let lastCase: { revision: number; digest: Promise<string | null> } | null = null;
  let openedDigest: Promise<string | null> = Promise.resolve(null);
  return {
    // Opening a file gives up the one open, after the page asked about its
    // changes: their copy goes (R3).
    open: (bytes) => {
      const open = (opens += 1);
      return replacing(async () => {
        await recovery.giveUp();
        opening += 1;
        openedDigest = caseDigest(bytes);
        // In its phases, the diagram laid out as the last (RS9).
        return answered<OpenResult>(core.openWatched(bytes, phase(open)));
      });
    },
    // The browser keeps no file of it: Save downloads it as `name`. It
    // has no recovery copy (NC3): every new case shares that name.
    newCase: (_name, caseName, packageName) => {
      opens += 1;
      return replacing(async () => {
        await recovery.giveUp();
        recovery.unplaced();
        opening += 1;
        return answered<OpenResult>(core.newCase(caseName, packageName));
      });
    },
    // A new pattern, as a new case: no file, and no recovery copy (NC3).
    newPattern: (_name, patternName, packageName, identifier, version) => {
      opens += 1;
      return replacing(async () => {
        await recovery.giveUp();
        recovery.unplaced();
        opening += 1;
        return answered<OpenResult>(core.newPattern(patternName, packageName, identifier, version));
      });
    },
    // The methods below throw `core-serialize` if the core's answer cannot be
    // written, which is the core's failure, not the file's.
    close: () =>
      replacing(async () => {
        await recovery.giveUp();
        opening += 1;
        core.close();
      }),
    diagram: async () => parse<DiagramAt>(core.diagram()),
    element: async (id) => parse<ElementDetails>(core.element(id)),
    relationship: async (id) => parse<RelationshipDetails>(core.relationship(id)),
    moduleLine: async (id) => parse<ModuleLine>(core.moduleLine(id)),
    outline: async () => parse<Outline>(core.outline()),
    overview: async () => parse<Overview>(core.overview()),
    overviewPictures: async (ids) => parse<OverviewPicture[]>(core.overviewPictures(ids)),
    legend: async () => parse<Legend>(core.legend()),
    exportSplitOffer: async (file) => parse<ExportSplitOffer>(core.exportSplitOffer(file)),
    packages: async () => answered<Package[]>(core.packages()),
    evidence: async () => checked(() => parse<EvidenceRegister>(core.evidence())),
    setEvidenceLocation: async (evidence, resource, newPackageName, text, language) =>
      answered<EditResult>(core.setEvidenceLocation(evidence, resource ?? undefined, newPackageName, text, language)),
    cse: async () => checked(() => parse<CseRegister>(core.cse())),
    glossary: async () => checked(() => parse<Glossary>(core.glossary())),
    guidelines: async () => parse<Guidelines>(core.guidelines()),
    review: async () => checked(() => parse<Review>(core.review())),
    rebaseNext: async () => checked(() => parse<Rebasing>(core.rebaseNext())),
    settleProposal: async (id) => parse<Rebasing>(core.settleProposal(id)),
    fileFinding: async (node, guidelines, problem, repair, reviewer, at) =>
      answered<ReviewResult>(core.fileFinding(node, guidelines, problem, repair ?? undefined, reviewer ?? undefined, at)),
    editFinding: async (id, shown, guidelines, problem, repair, at) =>
      answered<ReviewResult>(core.editFinding(id, JSON.stringify(shown), guidelines, problem, repair ?? undefined, at)),
    resolveFinding: async (id, shown, by, note, at) => answered<ReviewResult>(core.resolveFinding(id, JSON.stringify(shown), by ?? undefined, note ?? undefined, at)),
    reopenFinding: async (id) => answered<ReviewResult>(core.reopenFinding(id)),
    confirmFinding: async (id, shown) => answered<ReviewResult>(core.confirmFinding(id, JSON.stringify(shown))),
    confirmNoLonger: async (id, shown, by, at) => answered<ReviewResult>(core.confirmNoLonger(id, JSON.stringify(shown), by ?? undefined, at)),
    confirmTogether: async (each, by, at) => answered<ReviewResult>(core.confirmTogether(JSON.stringify(each), by ?? undefined, at)),
    takeBackFinding: async (id) => answered<ReviewResult>(core.takeBackFinding(id)),
    removeFinding: async (id) => answered<ReviewResult>(core.removeFinding(id)),
    packet: async (node, intent) => answered<PacketResult>(core.packet(node, intent ?? undefined)),
    markNothingFound: async (node, pass, by, at) => answered<ReviewResult>(core.markNothingFound(node, pass ?? undefined, by ?? undefined, at)),
    removeMark: async (node, pass) => answered<ReviewResult>(core.removeMark(node, pass ?? undefined)),
    removeAssessment: async (node, guideline) => answered<ReviewResult>(core.removeAssessment(node, guideline)),
    askReview: async (scope, nodes, by, at) => answered<ReviewResult>(core.askReview(scope, nodes, by ?? undefined, at)),
    askChallenge: async (scope, nodes, by, at) => answered<ReviewResult>(core.askChallenge(scope, nodes, by ?? undefined, at)),
    fileChallenge: async (node, guidelines, problem, repair, doubt, reviewer, at) =>
      answered<ReviewResult>(core.fileChallenge(node, guidelines, problem, repair ?? undefined, doubt, reviewer ?? undefined, at)),
    resolveChallenge: async (id, shown, ending, by, note, at) => answered<ReviewResult>(core.resolveChallenge(id, JSON.stringify(shown), ending, by ?? undefined, note ?? undefined, at)),
    recordChallenge: async (id, shown, by, note, at, revision) => answered<RecordResult>(core.recordChallenge(id, JSON.stringify(shown), by ?? undefined, note ?? undefined, at, revision)),
    recordRefutation: async (id, shown, by, note, at, revision) => answered<RecordResult>(core.recordRefutation(id, JSON.stringify(shown), by ?? undefined, note ?? undefined, at, revision)),
    withdrawReviewRequest: async (id, at) => answered<ReviewResult>(core.withdrawReviewRequest(id, at)),
    dismissReviewRequest: async (id, at) => answered<ReviewResult>(core.dismissReviewRequest(id, at)),
    startProposal: async (answers, by, at) => answered<EditResult>(core.startProposal(answers ?? undefined, by ?? undefined, at)),
    openProposal: async (id) => answered<EditResult>(core.openProposal(id)),
    closeProposal: async (at) => answered<EditResult>(core.closeProposal(at)),
    acceptProposal: async (id, resolve, findings, by, at) => answered<EditResult>(core.acceptProposal(id, resolve ?? undefined, JSON.stringify(findings), by ?? undefined, at)),
    acceptChain: async (ids, resolve, findings, by, at) => answered<EditResult>(core.acceptChain(ids, JSON.stringify(resolve), JSON.stringify(findings), by ?? undefined, at)),
    acceptPatternProposal: async (id, resolve, findings, by, at) =>
      answered<ReviewResult>(core.acceptPatternProposal(id, resolve ?? undefined, JSON.stringify(findings), by ?? undefined, at)),
    // A new pattern an agent proposed, opened as a new pattern is: no file,
    // and no recovery copy until it changes (NC3; TP18 b).
    openProposedPattern: (_name, id) => {
      opens += 1;
      return replacing(async () => {
        await recovery.giveUp();
        recovery.unplaced();
        opening += 1;
        return answered<OpenResult>(core.openProposedPattern(id));
      });
    },
    rejectProposal: async (id, by, note, at) => answered<ReviewResult>(core.rejectProposal(id, by ?? undefined, note ?? undefined, at)),
    setProposalWhy: async (id, why) => answered<ReviewResult>(core.setProposalWhy(id, why ?? undefined)),
    reopenProposal: async (id) => answered<ReviewResult>(core.reopenProposal(id)),
    remakeProposal: async (id, at) => answered<ReviewResult>(core.remakeProposal(id, at)),
    removeProposal: async (id, at) => answered<EditResult>(core.removeProposal(id, at)),
    proposing: async () => checked(() => parse<Proposing>(core.proposing())),
    termUses: async () => checked(() => parse<TermUses>(core.termUses())),
    glossaryUses: async (id) => parse<GlossaryUses>(core.glossaryUses(id)),
    addTerm: async (packageId, newPackageName, text, definition, language, categories) =>
      answered<EditResult>(core.addTerm(packageId ?? undefined, newPackageName, text, definition, language, categories)),
    setTermText: async (id, field, text, language) => answered<EditResult>(core.setTermText(id, field, text, language)),
    setTermCategories: async (id, categories) => answered<EditResult>(core.setTermCategories(id, categories)),
    removeTerm: async (id) => answered<EditResult>(core.removeTerm(id)),
    addGlossary: async (name, language) => answered<EditResult>(core.addGlossary(name, language)),
    setGlossaryName: async (id, name, language) => answered<EditResult>(core.setGlossaryName(id, name, language)),
    addCategory: async (packageId, newPackageName, name, language) =>
      answered<EditResult>(core.addCategory(packageId ?? undefined, newPackageName, name, language)),
    setCategoryName: async (id, name, language) => answered<EditResult>(core.setCategoryName(id, name, language)),
    removeCategory: async (id) => answered<EditResult>(core.removeCategory(id)),
    addModule: async (beside, name) => answered<EditResult>(core.addModule(beside ?? undefined, name)),
    addModuleInside: async (inside, name) => answered<EditResult>(core.addModuleInside(inside, name)),
    contractParticipants: async () => parse<ContractParticipants>(core.contractParticipants()),
    contractTable: async (id) => parse<ContractTable>(core.contractTable(id)),
    addContractModule: async (name, participants) => answered<EditResult>(core.addContractModule(name, participants)),
    renameModule: async (id, name) => answered<EditResult>(core.renameModule(id, name)),
    setCaseName: async (id, name, language, revision) => answered<EditResult>(core.setCaseName(id, name, language, revision)),
    setPackageDescription: async (id, text, language) => answered<EditResult>(core.setPackageDescription(id, text, language)),
    removeModule: async (id, revision) => answered<EditResult>(core.removeModule(id, revision)),
    removePattern: async (id, revision) => answered<EditResult>(core.removePattern(id, revision)),
    problems: async () => checked(() => parse<Problems>(core.problems())),
    find: async (typed, limit, filters, near) => parse<Found>(core.find(typed, limit, JSON.stringify(filters), near ?? undefined)),
    connections: async (id) => parse<FindConnections[]>(core.connections(id)),
    findInProblems: async (problems) => core.findInProblems(JSON.stringify(problems)),
    addChoices: async (parent) => parse<AddChoices>(core.addChoices(parent ?? undefined)),
    challengeChoices: async (at, line) => parse<AddChoices>(core.challengeChoices(at, line?.from, line?.to)),
    challenge: async (at, line, kind, revision) => answered<EditResult>(core.challenge(at, line?.from, line?.to, kind, revision)),
    defeatChoice: async (at, line) => parse<DefeatChoice>(core.defeatChoice(at, line?.from, line?.to)),
    setDefeated: async (at, line, defeated, revision) => answered<EditResult>(core.setDefeated(at, line?.from, line?.to, defeated, revision)),
    clearDeclaration: async (relationship, revision) => answered<EditResult>(core.clearDeclaration(relationship, revision)),
    multiplicityChoices: async (relationship, line) => parse<MultiplicityChoices>(core.multiplicityChoices(relationship, line.from, line.to)),
    setMultiplicity: async (relationship, line, kind, revision) =>
      answered<EditResult>(core.setMultiplicity(relationship, line.from, line.to, kind ?? undefined, revision)),
    acpChoices: async (relationship, line) => parse<AcpChoices>(core.acpChoices(relationship, line.from, line.to)),
    acpNodeRefusal: async (id) => core.acpNodeRefusal(id) ?? null,
    addAcp: async (relationship, line, kind, packageName, revision) =>
      answered<EditResult>(core.addAcp(relationship, line.from, line.to, kind, packageName, revision)),
    linkAcp: async (relationship, line, claim, revision) =>
      answered<EditResult>(core.linkAcp(relationship, line.from, line.to, claim, revision)),
    add: async (parent, kind, revision) => answered<EditResult>(core.add(parent ?? undefined, kind, revision)),
    linkedFiles: async () => parse<LinkedFile[]>(core.linkedFiles()) ?? [],
    linkFailed: async (document, code) => core.linkFailed(document, code),
    linkFile: async (document, bytes) => answered<LinkResult>(core.linkFile(document, bytes)),
    awayChoices: async (parent) => parse<AwayChoices>(core.awayChoices(parent)),
    addAway: async (parent, kind, cites, asContext, module, revision) => answered<EditResult>(core.addAway(parent, kind, cites, asContext, module, revision)),
    addModuleReference: async (parent, module, asContext, revision) =>
      answered<EditResult>(core.addModuleReference(parent, module, asContext, revision)),
    removal: async (id) => parse<Removal>(core.removal(id)),
    remove: async (id, revision) => answered<EditResult>(core.remove(id, revision)),
    acpRemoval: async (relationship, claim) => parse<AcpRemoval>(core.acpRemoval(relationship, claim)),
    removeAcp: async (relationship, claim, withArgument, revision) =>
      answered<EditResult>(core.removeAcp(relationship, claim, withArgument, revision)),
    lineRemoval: async (relationship, line) => parse<LineRemoval>(core.lineRemoval(relationship, line.from, line.to)),
    removeLine: async (relationship, line, revision) =>
      answered<EditResult>(core.removeLine(relationship, line.from, line.to, revision)),
    renumber: async (elements, revision) => answered<EditResult>(core.renumber(elements, revision)),
    foldStrategy: async (id, revision) => answered<EditResult>(core.foldStrategy(id, revision)),
    addChoice: async (id, revision) => answered<EditResult>(core.addChoice(id, revision)),
    removeChoice: async (id, revision) => answered<EditResult>(core.removeChoice(id, revision)),
    setEvidenceArtifact: async (evidence, artifact, newPackageName, field, text, language) =>
      answered<EditResult>(core.setEvidenceArtifact(evidence, artifact ?? undefined, newPackageName, field, text, language)),
    removeResource: async (resource, revision) => answered<EditResult>(core.removeResource(resource, revision)),
    removeArtifact: async (artifact, revision) => answered<EditResult>(core.removeArtifact(artifact, revision)),
    citableEvidence: async () => checked(() => parse<CitableEvidence>(core.citableEvidence())),
    citeEvidence: async (evidence, element) => answered<EditResult>(core.citeEvidence(evidence, element)),
    stopCiting: async (evidence, element) => answered<EditResult>(core.stopCiting(evidence, element)),
    caseInputs: async () => checked(() => parse<CaseInputs>(core.caseInputs())),
    setCovers: async (artifact, key, name, language, version) =>
      answered<EditResult>(core.setCovers(artifact, key, name ?? undefined, language ?? undefined, version ?? undefined)),
    moveTargets: async (id) => parse<MoveTargets>(core.moveTargets(id)),
    moveNode: async (id, to, revision) => answered<EditResult>(core.moveNode(id, to ?? undefined, revision)),
    moduleTargets: async (id) => parse<ModuleTargets>(core.moduleTargets(id)),
    moveToModule: async (id, module, revision) => answered<EditResult>(core.moveToModule(id, module, revision)),
    connectTargets: async (id) => parse<ConnectTargets>(core.connectTargets(id)),
    connectNode: async (id, to, asContext, revision) => answered<EditResult>(core.connectNode(id, to, asContext ?? undefined, revision)),
    connectChildren: async (parent) => parse<ConnectTargets>(core.connectChildren(parent)),
    connectChild: async (parent, child, asContext, revision) => answered<EditResult>(core.connectChild(parent, child, asContext ?? undefined, revision)),
    showPackage: async (id) => core.showPackage(id ?? undefined),
    showArchitecture: async (id) => core.showArchitecture(id ?? undefined),
    moveToLine: async (id, line, revision) => answered<EditResult>(core.moveToLine(id, line.relationship, line.from, line.to, revision)),
    setUndeveloped: async (id, undeveloped, revision) => answered<EditResult>(core.setUndeveloped(id, undeveloped, revision)),
    setUninstantiated: async (id, uninstantiated, revision) => answered<EditResult>(core.setUninstantiated(id, uninstantiated, revision)),
    setPublic: async (id, isPublic, revision, module) => answered<EditResult>(core.setPublic(id, isPublic, module, revision)),
    clearAwayText: async (id, revision) => answered<EditResult>(core.clearAwayText(id, revision)),
    setSupportedByContract: async (id, supportedByContract, revision) =>
      answered<EditResult>(core.setSupportedByContract(id, supportedByContract, revision)),
    addTermContext: async (node, term, revision) => answered<EditResult>(core.addTermContext(node, term, revision)),
    repairJoin: async (id, relationship, revision) => answered<EditResult>(core.repairJoin(id, relationship, revision)),
    editLanguages: async () => answered<EditLanguages | null>(core.editLanguages()),
    chooseSecondLanguage: async (language) => answered<SecondLanguage>(core.chooseSecondLanguage(language ?? undefined)),
    clearSecondLanguage: async () => answered<SecondLanguage>(core.clearSecondLanguage()),
    untaggedTexts: async (language) => answered<UntaggedTexts | null>(core.untaggedTexts(language ?? undefined)),
    tagUntagged: async (language, revision) => answered<EditResult>(core.tagUntagged(language, revision)),
    setText: async (id, field, text, language) => {
      const answer = answered<EditResult>(core.setText(id, field, text, language));
      // The browser tests stand in the desktop's slower answer, in a build
      // made for them, to try what a click does while one is on its way.
      if (slowTexts > 0) await new Promise((resolve) => setTimeout(resolve, slowTexts));
      return answer;
    },
    setStatementLanguage: async (id, from, to, whenHeld) => answered<EditResult>(core.setStatementLanguage(id, from, to, whenHeld)),
    removeStatementText: async (id, language) => answered<EditResult>(core.removeStatementText(id, language)),
    addDescription: async (id, text, language) => answered<EditResult>(core.addDescription(id, text, language)),
    setDescriptionText: async (id, key, text, language) => answered<EditResult>(core.setDescriptionText(id, key, text, language)),
    removeDescription: async (id, key) => answered<EditResult>(core.removeDescription(id, key)),
    setPatternText: async (topic, text, language) => answered<EditResult>(core.setPatternText(topic, text, language)),
    declareParameter: async (token, definition, newPackageName) => answered<EditResult>(core.declareParameter(token, definition, newPackageName)),
    patternForm: async (text) => answered<PatternFormResult>(core.patternForm(text)),
    instantiateForm: async (id) => answered<InstantiateFormResult>(core.instantiateForm(id)),
    patternSummary: async (text) => answered<PatternSummaryResult>(core.patternSummary(text)),
    importQuestions: async () => answered<ImportQuestions>(core.importQuestions()),
    importMade: async () => answered<ImportResult>(core.importGsnMetamodel()),
    usePattern: async (text, ask, revision) => answered<EditResult>(core.usePattern(text, JSON.stringify(ask), revision)),
    patternPreview: async (text, ask) => answered<PatternPreview>(core.patternPreview(text, JSON.stringify(ask))),
    undo: async (revision) => answered<EditResult>(core.undo(revision ?? undefined)),
    redo: async () => answered<EditResult>(core.redo()),
    history: async () => answered<History>(core.history()),
    // The browser downloads what the core wrote and checked (plan decision
    // S7), in two calls: written here, downloaded by the page, then marked
    // saved here, its copy removed, only once the download is on its way.
    // A change that came between is not marked saved (AF-SAVE-006): it is
    // not in the download. The page cannot tell whether the user kept the
    // download: it says downloaded, not saved.
    write: async (name, revision): Promise<Written> => {
      const written = JSON.parse(core.write()) as WriteResult;
      if (written.result === 'refused') return written;
      if (written.revision !== revision) return { result: 'refused', code: 'AF-SAVE-006' };
      lastCase = { revision: written.revision, digest: caseDigest(new TextEncoder().encode(written.xmi)) };
      return { result: 'written', revision: written.revision, opening, name, text: written.xmi };
    },
    saved: async (name, revision, from, reviewAnswered = false): Promise<SaveResult> => {
      // Another case was opened since it was written: nothing of it is this one's.
      if (from !== opening) return { result: 'refused', code: 'AF-SAVE-006' };
      // When, by the page's clock: what an agent is told (#1045).
      if (!core.markSaved(revision, Date.now())) return { result: 'refused', code: 'AF-SAVE-006' };
      // The changes are in the download: their copy goes (R3). A report
      // kept for this case follows it to the file downloaded.
      await recovery.saved(name, reviewAnswered);
      // Unless another case opened meanwhile: its reports are not this one's.
      if (from === opening && lastCase?.revision === revision) await recovery.caseSaved(name, lastCase.digest);
      return { result: 'saved', revision, name };
    },
    // A review report is downloaded beside wherever the browser keeps
    // downloads (RR7), in two calls as a case is: the page says downloaded,
    // not saved.
    writeReview: async (caseName, revision, reviewRevision, at): Promise<Written> => {
      lastReport = null;
      // The review as the page shows it: checked before the core makes its
      // proposals again on the case, which may move its revision (RS6).
      const history = JSON.parse(core.history()) as History;
      const shown = history.revision === revision && core.reviewRevision() === reviewRevision;
      const written = JSON.parse(core.writeReview(caseName, at)) as ReviewWrite;
      if (written.result === 'refused') return written;
      if (!shown) return { result: 'refused', code: 'AF-REPORT-009' };
      lastReport = { reviewRevision: written.reviewRevision, savedAt: at, text: written.json };
      return { result: 'written', revision: written.reviewRevision, opening, name: reviewName(caseName, 'json'), text: written.json };
    },
    reviewSaved: async (caseName, reviewRevision, from, handedOver): Promise<SaveResult> => {
      const name = reviewName(caseName, 'json');
      if (from !== opening) return { result: 'refused', code: 'AF-REPORT-009' };
      const report = lastReport;
      lastReport = null;
      if (handedOver !== null) {
        // The second download of the case's Save may be blocked unseen
        // (Chromium asks before a page's second download): the report is
        // kept until the review is saved beyond doubt, and offered when the
        // case opens again, its file as that Save downloaded it (SG5,
        // decided by the user on 11 December 2026). The review is marked
        // saved only once that is kept (I1).
        // Not the report written, or the review changed since (an agent's
        // finding meanwhile): refused, as the desktop and Save Review are.
        if (report === null || report.savedAt !== handedOver || report.reviewRevision !== reviewRevision || core.reviewRevision() !== reviewRevision) {
          return { result: 'refused', code: 'AF-REPORT-009' };
        }
        // Kept nowhere (a new case, a browser that keeps nothing): it is
        // downloaded and still not saved, and Save Review saves it. Said
        // so, as a review not saved (AF-REPORT-014): the status bar still
        // says "Review not saved", and the closing question still asks.
        if (!(await recovery.handOver(caseName, report.text, handedOver, lastCase?.digest ?? null))) return { result: 'refused', code: 'AF-REPORT-014' };
        // Another case opened while it was kept, whose review may be at the
        // same revision: that one is not marked saved, and this one stays
        // kept for its own (#1803), whole and the latest of its review, in
        // place of the one kept before it.
        if (from !== opening) {
          await recovery.reviewStands();
          return { result: 'refused', code: 'AF-REPORT-009' };
        }
      }
      // Marked saved at the report's own time, when it is the case's Save's.
      let marked: boolean;
      try {
        marked = core.markReviewSaved(reviewRevision, handedOver ?? Date.now());
      } catch (error) {
        if (handedOver !== null) await recovery.withdrawn();
        throw error;
      }
      if (!marked) {
        // The review moved during the awaits: the report just kept is not
        // the review's, and is not offered as the last Save's: the one kept
        // before it is.
        if (handedOver !== null) await recovery.withdrawn();
        return { result: 'refused', code: 'AF-REPORT-009' };
      }
      if (handedOver === null) await recovery.confirmed();
      else await recovery.reviewStands();
      // With the case saved too, nothing is left for a copy to keep (RR8).
      const history = JSON.parse(core.history()) as History;
      if (!history.modified) await recovery.saved(caseName);
      return { result: 'saved', revision: reviewRevision, name };
    },
    exportSvgFile: async (request): Promise<Exported> => packDrawn(core.exportSvg(JSON.stringify(request))),
    exportPageFile: async (request): Promise<Exported> => packDrawn(core.exportPage(JSON.stringify(request))),
    openChangesBytes: async (bytes) => answered<ChangesOpened>(core.openChanges(bytes)),
    closeChanges: async () => core.closeChanges(),
    changeImpact: async () => parse<ChangeImpact>(core.changeImpact()),
    decideChange: async (artifact, question, verdict, reason, by, at) => answered<ReviewResult>(core.decideChange(artifact, question, verdict, reason ?? undefined, by ?? undefined, at)),
    dismissSuggestion: async (artifact, question, made) => answered<ReviewResult>(core.dismissSuggestion(artifact, question, made)),
    acceptSuggestion: async (artifact, question, made, by, at) => answered<ReviewResult>(core.acceptSuggestion(artifact, question, made, by, at)),
    undecideChange: async (artifact, question) => answered<ReviewResult>(core.undecideChange(artifact, question)),
    openReviewBytes: async (bytes, at) => {
      const json = core.openReview(bytes, at);
      // The report handed over with the case's Save, opened from where the
      // browser put it: it was kept, and the one kept here goes (SG5).
      if ((JSON.parse(json) as ReviewOpened).result === 'opened') await recovery.reportOpened(new TextDecoder().decode(bytes));
      return answered<ReviewOpened>(json);
    },
    handedOverWaiting: (name) => recovery.waiting(name, openedDigest),
    handedOverOpen: async (id, at) => {
      const refused = (code: string) => answered<ReviewOpened>(JSON.stringify({ result: 'refused', code, arguments: [] }));
      let kept: Awaited<ReturnType<typeof recovery.report>>;
      try {
        kept = await recovery.report(id);
      } catch {
        // The browser did not answer, asked twice: not known to be gone (#1821).
        return refused('AF-REPORT-019');
      }
      // Gone since it was offered (Discard or Save Review in another tab).
      if (kept === null) return refused('AF-REPORT-013');
      // No file may hold it: the review comes back with changes not saved,
      // so its usual protections hold (the status bar, the closing question,
      // the recovery copy), and the next Save hands it over again. The
      // report kept goes: it is in the review now.
      const json = core.openReviewUnsaved(new TextEncoder().encode(kept.report), at);
      if ((JSON.parse(json) as ReviewOpened).result === 'opened') await recovery.broughtBack(id);
      return answered<ReviewOpened>(json);
    },
    handedOverDiscard: (id) => recovery.discarded(id),
    handedOverKeeps: async () => recovery.keepsReports(),
    setLanguage: async (language) => core.setLanguage(language),
    readIn: async (language) => core.readIn(language),
    addJapanese: async (regular, semiBold) => core.addJapanese(regular, semiBold),
    setSharedLeaves: async (once) => core.setSharedLeaves(once),
    setStyle: async (style) =>
      core.setStyle(style.textSize, style.textLineHeight, style.identifierSize, style.identifierLineHeight),
    recoveryFound: (name) => recovery.found(name),
    recoveryRestore: () => recovery.restore(),
    recoveryDiscard: () => recovery.discard(),
    recoveryNext: async () => (await recovery.next?.()) ?? null,
    recoveryKeep: (name, revision) => recovery.keep(name, revision),
    agentReply: async (instance, call) => core.agentReply(instance, call),
    agentsState: async (on, listening, failed) => answered<ShellAgents>(core.agentsState(on, listening, failed ?? undefined)),
    setAgents: async (on, always) => core.setAgents(on, JSON.stringify(always)),
    answerAgent: async (id, answer, library) => core.answerAgent(id, answer, library),
    withdrawAgentLibrary: async (client) => core.withdrawAgentLibrary(client),
    withdrawAgentAlways: async (client) => core.withdrawAgentAlways(client),
    agentSessionEnded: async (session) => core.agentSessionEnded(session),
    setAgentFindingsCap: async (cap) => core.setAgentFindingsCap(cap),
    tellAgents: async (asked, selected, caseName) =>
      core.tellAgents(asked ? JSON.stringify(asked) : undefined, selected ?? undefined, caseName ?? undefined),
    tellAgentsPatterns: async (patterns) => core.tellAgentsPatterns(JSON.stringify(patterns)),
  };
}
