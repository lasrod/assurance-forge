// The desktop application's core: crates/af-desktop, through Tauri commands.
// The commands are the browser core's, so the interface is the same code on
// both (plan decision D1).

import { invoke, isTauri } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type {
  AcceptedSaved,
  AgentFiled,
  AgentSaved,
  Agents,
  AgentServer, AgentTool,
  AcpChoices,
  AddChoices,
  DefeatChoice,
  AwayChoices,
  FindConnections,
  Found,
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
  FoundRecovery,
  History,
  ImportOpened,
  ImportQuestions,
  KeepResult,
  OpenedFile,
  OpenPhase,
  OpenResult,
  Legend,
  Outline,
  Overview,
  OverviewPicture,
  Package,
  ExportSplitOffer,
  Problems,
  RecentFile,
  LibrarySource,
  ModuleLine,
  RelationshipDetails,
  ConnectTargets,
  ModuleTargets,
  MoveTargets,
  MultiplicityChoices,
  Removal,
  AcpRemoval,
  LineRemoval,
  CseRegister,
  EvidenceRegister,
  CaseInputs,
  CitableEvidence,
  Glossary,
  GlossaryUses,
  Guidelines,
  Proposing,
  ReviewOpened,
  ChangeImpact,
  ChangesOpened,
  PacketResult,
  Rebasing,
  Review,
  ReviewResult,
  RecordResult,
  TermUses,
  SaveResult,
  PatternFormResult,
  InstantiateFormResult,
  PatternSummaryResult,
  PatternPreview,
  PickedPattern,
} from './Core';
import { StartError, type FontBytes } from './start';

/** Whether the page runs in the desktop application's window. */
export function inDesktop(): boolean {
  return isTauri();
}

/** The five faces as one body, in the order `Fonts::new` takes them, and their lengths. */
export function packFonts(fonts: FontBytes): { body: Uint8Array; lengths: string } {
  const faces = [fonts.sansRegular, fonts.sansSemiBold, fonts.japaneseRegular, fonts.japaneseSemiBold, fonts.monoRegular];
  const body = new Uint8Array(faces.reduce((total, face) => total + face.length, 0));
  let offset = 0;
  for (const face of faces) {
    body.set(face, offset);
    offset += face.length;
  }
  return { body, lengths: faces.map((face) => face.length).join(',') };
}

/**
 * The core in the desktop shell. The page hands it the fonts it loaded, once,
 * as one body: the same bytes the canvas draws with.
 */
export async function createTauriCore(fonts: FontBytes, language: string): Promise<Core> {
  const { body, lengths } = packFonts(fonts);
  try {
    await invoke('start', body, { headers: { 'af-font-lengths': lengths, 'af-language': language } });
  } catch (error) {
    // af-desktop refuses a face as `font-unreadable:<FaceName>`, as af-wasm does.
    const match = /font-unreadable:(\w+)/.exec(String(error));
    throw match ? new StartError('font-unreadable', match[1]) : new StartError('core');
  }
  // The open on its way, by the ticket the page gave it: its phases are
  // heard, and Cancel names it (RS8, RS9). Unique to this page's load, so a
  // ticket of a page loaded before is never this one's.
  let ticket: string | null = null;
  let tickets = 0;
  const loaded = Math.random().toString(36).slice(2);
  /** Runs the open `run`, numbered by a new ticket while it is on its way. */
  const numbered = <T>(run: (ticket: string) => Promise<T>): Promise<T> => {
    tickets += 1;
    const mine = `${loaded}-${tickets}`;
    ticket = mine;
    return run(mine).finally(() => {
      if (ticket === mine) ticket = null;
    });
  };
  return {
    // The name goes in a header, percent-encoded: an agent's answers name
    // the case by it (DL13).
    open: (bytes, name) =>
      numbered((mine) =>
        invoke<OpenResult>('open', bytes, {
          headers: { 'x-open-ticket': mine, ...(name ? { 'x-file-name': encodeURIComponent(name) } : {}) },
        }),
      ),
    // The phases of the open on its way alone: one heard after its answer is no one's.
    onOpenPhase: (heard) => {
      const stopping = listen<{ ticket: string; phase: OpenPhase; name: string | null }>('af-open-phase', (event) => {
        if (event.payload.ticket === ticket) heard({ phase: event.payload.phase, name: event.payload.name });
      });
      return () => void stopping.then((stop) => stop(), () => undefined);
    },
    // Recorded on the main thread, not behind the open; the open refuses
    // itself at its next phase (RS8).
    cancelOpen: async () => {
      if (ticket) await invoke('cancel_open', { ticket });
    },
    // No path: the shell's Save is Save As… starting at `name`, and an
    // agent's answers name the case by it (DL13).
    newCase: (name, caseName, packageName) => invoke<OpenResult>('new_case', { name, caseName, packageName }),
    newPattern: (name, patternName, packageName, identifier, version) =>
      invoke<OpenResult>('new_pattern', { name, patternName, packageName, identifier, version }),
    newCaseShortcut: true,
    close: () => invoke('close'),
    diagram: () => invoke<DiagramAt | null>('diagram'),
    element: (id) => invoke<ElementDetails | null>('element', { id }),
    relationship: (id) => invoke<RelationshipDetails | null>('relationship', { id }),
    moduleLine: (id) => invoke<ModuleLine | null>('module_line', { id }),
    outline: () => invoke<Outline | null>('outline'),
    overview: () => invoke<Overview | null>('overview'),
    overviewPictures: (ids) => invoke<OverviewPicture[] | null>('overview_pictures', { ids }),
    legend: () => invoke<Legend | null>('legend'),
    packages: () => invoke<Package[]>('packages'),
    exportSplitOffer: (file) => invoke<ExportSplitOffer | null>('export_split_offer', { file }),
    evidence: () => invoke<EvidenceRegister | null>('evidence'),
    setEvidenceLocation: (evidence, resource, newPackageName, text, language) =>
      invoke<EditResult>('set_evidence_location', { evidence, resource, newPackageName, text, language }),
    cse: () => invoke<CseRegister | null>('cse'),
    glossary: () => invoke<Glossary | null>('glossary'),
    guidelines: () => invoke<Guidelines | null>('guidelines'),
    review: () => invoke<Review | null>('review'),
    rebaseNext: () => invoke<Rebasing | null>('rebase_next'),
    settleProposal: (id) => invoke<Rebasing | null>('settle_proposal', { id }),
    fileFinding: (node, guidelines, problem, repair, reviewer, at) =>
      invoke<ReviewResult>('file_finding', { node, guidelines, problem, repair, reviewer, at }),
    editFinding: (id, shown, guidelines, problem, repair, at) => invoke<ReviewResult>('edit_finding', { id, shown, guidelines, problem, repair, at }),
    resolveFinding: (id, shown, by, note, at) => invoke<ReviewResult>('resolve_finding', { id, shown, by, note, at }),
    reopenFinding: (id) => invoke<ReviewResult>('reopen_finding', { id }),
    confirmFinding: (id, shown) => invoke<ReviewResult>('confirm_finding', { id, shown }),
    confirmNoLonger: (id, shown, by, at) => invoke<ReviewResult>('confirm_no_longer', { id, shown, by, at }),
    confirmTogether: (each, by, at) => invoke<ReviewResult>('confirm_together', { each, by, at }),
    takeBackFinding: (id) => invoke<ReviewResult>('take_back_finding', { id }),
    removeFinding: (id) => invoke<ReviewResult>('remove_finding', { id }),
    packet: (node, intent) => invoke<PacketResult>('packet', { node, intent }),
    markNothingFound: (node, pass, by, at) => invoke<ReviewResult>('mark_nothing_found', { node, pass, by, at }),
    removeMark: (node, pass) => invoke<ReviewResult>('remove_mark', { node, pass }),
    removeAssessment: (node, guideline) => invoke<ReviewResult>('remove_assessment', { node, guideline }),
    askReview: (scope, nodes, by, at) => invoke<ReviewResult>('ask_review', { scope, nodes, by, at }),
    askChallenge: (scope, nodes, by, at) => invoke<ReviewResult>('ask_challenge', { scope, nodes, by, at }),
    fileChallenge: (node, guidelines, problem, repair, doubt, reviewer, at) =>
      invoke<ReviewResult>('file_challenge', { node, guidelines, problem, repair, doubt, reviewer, at }),
    resolveChallenge: (id, shown, ending, by, note, at) => invoke<ReviewResult>('resolve_challenge', { id, shown, ending, by, note, at }),
    recordChallenge: (id, shown, by, note, at, revision) => invoke<RecordResult>('record_challenge', { id, shown, by, note, at, revision }),
    recordRefutation: (id, shown, by, note, at, revision) => invoke<RecordResult>('record_refutation', { id, shown, by, note, at, revision }),
    withdrawReviewRequest: (id, at) => invoke<ReviewResult>('withdraw_review_request', { id, at }),
    dismissReviewRequest: (id, at) => invoke<ReviewResult>('dismiss_review_request', { id, at }),
    startProposal: (answers, by, at) => invoke<EditResult>('start_proposal', { answers, by, at }),
    openProposal: (id) => invoke<EditResult>('open_proposal', { id }),
    closeProposal: (at) => invoke<EditResult>('close_proposal', { at }),
    acceptProposal: (id, resolve, findings, by, at) => invoke<EditResult>('accept_proposal', { id, resolve, findings, by, at }),
    acceptChain: (ids, resolve, findings, by, at) => invoke<EditResult>('accept_chain', { ids, resolve, findings, by, at }),
    acceptProposalSaving: (id, resolve, findings, by, at) => invoke<AcceptedSaved>('accept_proposal_saving', { id, resolve, findings, by, at }),
    acceptChainSaving: (ids, resolve, findings, by, at) => invoke<AcceptedSaved>('accept_chain_saving', { ids, resolve, findings, by, at }),
    acceptPatternProposal: (id, resolve, findings, by, at) => invoke<ReviewResult>('accept_pattern_proposal', { id, resolve, findings, by, at }),
    openProposedPattern: (name, id) => invoke<OpenResult>('open_proposed_pattern', { name, id }),
    rejectProposal: (id, by, note, at) => invoke<ReviewResult>('reject_proposal', { id, by, note, at }),
    setProposalWhy: (id, why) => invoke<ReviewResult>('set_proposal_why', { id, why }),
    reopenProposal: (id) => invoke<ReviewResult>('reopen_proposal', { id }),
    remakeProposal: (id, at) => invoke<ReviewResult>('remake_proposal', { id, at }),
    removeProposal: (id, at) => invoke<EditResult>('remove_proposal', { id, at }),
    proposing: () => invoke<Proposing | null>('proposing'),
    termUses: () => invoke<TermUses | null>('term_uses'),
    glossaryUses: (id) => invoke<GlossaryUses | null>('glossary_uses', { id }),
    addTerm: (packageId, newPackageName, text, definition, language, categories) =>
      invoke<EditResult>('add_term', { package: packageId, newPackageName, text, definition, language, categories }),
    setTermText: (id, field, text, language) => invoke<EditResult>('set_term_text', { id, field, text, language }),
    setTermCategories: (id, categories) => invoke<EditResult>('set_term_categories', { id, categories }),
    removeTerm: (id) => invoke<EditResult>('remove_term', { id }),
    addGlossary: (name, language) => invoke<EditResult>('add_glossary', { name, language }),
    setGlossaryName: (id, name, language) => invoke<EditResult>('set_glossary_name', { id, name, language }),
    addCategory: (packageId, newPackageName, name, language) => invoke<EditResult>('add_category', { package: packageId, newPackageName, name, language }),
    setCategoryName: (id, name, language) => invoke<EditResult>('set_category_name', { id, name, language }),
    removeCategory: (id) => invoke<EditResult>('remove_category', { id }),
    addModule: (beside, name) => invoke<EditResult>('add_module', { beside, name }),
    addModuleInside: (inside, name) => invoke<EditResult>('add_module_inside', { inside, name }),
    contractParticipants: () => invoke<ContractParticipants | null>('contract_participants'),
    contractTable: (id) => invoke<ContractTable | null>('contract_table', { id }),
    addContractModule: (name, participants) => invoke<EditResult>('add_contract_module', { name, participants }),
    renameModule: (id, name) => invoke<EditResult>('rename_module', { id, name }),
    setCaseName: (id, name, language, revision) => invoke<EditResult>('set_case_name', { id, name, language, revision }),
    setPackageDescription: (id, text, language) => invoke<EditResult>('set_package_description', { id, text, language }),
    removeModule: (id, revision) => invoke<EditResult>('remove_module', { id, revision }),
    removePattern: (id, revision) => invoke<EditResult>('remove_pattern', { id, revision }),
    problems: () => invoke<Problems | null>('problems'),
    find: (typed, limit, filters, near) => invoke<Found | null>('find', { typed, limit, filters, near }),
    connections: (id) => invoke<FindConnections[] | null>('connections', { id }),
    findInProblems: (problems) => invoke<void>('find_in_problems', { problems }),
    addChoices: (parent) => invoke<AddChoices | null>('add_choices', { parent }),
    challengeChoices: (at, line) => invoke<AddChoices | null>('challenge_choices', { at, from: line?.from ?? null, to: line?.to ?? null }),
    challenge: (at, line, kind, revision) =>
      invoke<EditResult>('challenge', { at, from: line?.from ?? null, to: line?.to ?? null, kind, revision }),
    defeatChoice: (at, line) => invoke<DefeatChoice | null>('defeat_choice', { at, from: line?.from ?? null, to: line?.to ?? null }),
    setDefeated: (at, line, defeated, revision) =>
      invoke<EditResult>('set_defeated', { at, from: line?.from ?? null, to: line?.to ?? null, defeated, revision }),
    clearDeclaration: (relationship, revision) => invoke<EditResult>('clear_declaration', { relationship, revision }),
    multiplicityChoices: (relationship, line) =>
      invoke<MultiplicityChoices | null>('multiplicity_choices', { relationship, from: line.from, to: line.to }),
    setMultiplicity: (relationship, line, kind, revision) =>
      invoke<EditResult>('set_multiplicity', { relationship, from: line.from, to: line.to, kind, revision }),
    acpChoices: (relationship, line) => invoke<AcpChoices | null>('acp_choices', { relationship, from: line.from, to: line.to }),
    acpNodeRefusal: (id) => invoke<string | null>('acp_node_refusal', { id }),
    addAcp: (relationship, line, kind, packageName, revision) =>
      invoke<EditResult>('add_acp', { relationship, from: line.from, to: line.to, kind, packageName, revision }),
    linkAcp: (relationship, line, claim, revision) =>
      invoke<EditResult>('link_acp', { relationship, from: line.from, to: line.to, claim, revision }),
    add: (parent, kind, revision) => invoke<EditResult>('add', { parent, kind, revision }),
    linkedFiles: () => invoke<LinkedFile[]>('linked_files'),
    // The bytes the user picked, with the document part the case cites them by in a header.
    linkFailed: (document, code) => invoke<boolean>('link_failed', { document, code }),
    linkFile: (document, bytes) => invoke<LinkResult>('link_file', bytes, { headers: { 'x-linked-document': encodeURIComponent(document) } }),
    // Read from the case's folder by the shell, once the user chose to (SF2).
    readLinkedFile: (document) => invoke<LinkResult>('read_linked_file', { document }),
    awayChoices: (parent) => invoke<AwayChoices | null>('away_choices', { parent }),
    addAway: (parent, kind, cites, asContext, module, revision) => invoke<EditResult>('add_away', { parent, kind, cites, asContext, module, revision }),
    addModuleReference: (parent, module, asContext, revision) =>
      invoke<EditResult>('add_module_reference', { parent, module, asContext, revision }),
    removal: (id) => invoke<Removal | null>('removal', { id }),
    remove: (id, revision) => invoke<EditResult>('remove', { id, revision }),
    acpRemoval: (relationship, claim) => invoke<AcpRemoval | null>('acp_removal', { relationship, claim }),
    removeAcp: (relationship, claim, withArgument, revision) =>
      invoke<EditResult>('remove_acp', { relationship, claim, withArgument, revision }),
    lineRemoval: (relationship, line) => invoke<LineRemoval | null>('line_removal', { relationship, from: line.from, to: line.to }),
    removeLine: (relationship, line, revision) =>
      invoke<EditResult>('remove_line', { relationship, from: line.from, to: line.to, revision }),
    renumber: (elements, revision) => invoke<EditResult>('renumber', { elements, revision }),
    foldStrategy: (id, revision) => invoke<EditResult>('fold_strategy', { id, revision }),
    addChoice: (id, revision) => invoke<EditResult>('add_choice', { id, revision }),
    removeChoice: (id, revision) => invoke<EditResult>('remove_choice', { id, revision }),
    setEvidenceArtifact: (evidence, artifact, newPackageName, field, text, language) =>
      invoke<EditResult>('set_evidence_artifact', { evidence, artifact, newPackageName, field, text, language }),
    removeResource: (resource, revision) => invoke<EditResult>('remove_resource', { resource, revision }),
    removeArtifact: (artifact, revision) => invoke<EditResult>('remove_artifact', { artifact, revision }),
    citableEvidence: () => invoke<CitableEvidence | null>('citable_evidence'),
    citeEvidence: (evidence, element) => invoke<EditResult>('cite_evidence', { evidence, element }),
    stopCiting: (evidence, element) => invoke<EditResult>('stop_citing', { evidence, element }),
    caseInputs: () => invoke<CaseInputs | null>('case_inputs'),
    setCovers: (artifact, key, name, language, version) => invoke<EditResult>('set_covers', { artifact, key, name, language, version }),
    moveTargets: (id) => invoke<MoveTargets | null>('move_targets', { id }),
    moveNode: (id, to, revision) => invoke<EditResult>('move_node', { id, to, revision }),
    moduleTargets: (id) => invoke<ModuleTargets | null>('module_targets', { id }),
    moveToModule: (id, module, revision) => invoke<EditResult>('move_to_module', { id, module, revision }),
    connectTargets: (id) => invoke<ConnectTargets | null>('connect_targets', { id }),
    connectNode: (id, to, asContext, revision) => invoke<EditResult>('connect_node', { id, to, asContext, revision }),
    connectChildren: (parent) => invoke<ConnectTargets | null>('connect_children', { parent }),
    connectChild: (parent, child, asContext, revision) => invoke<EditResult>('connect_child', { parent, child, asContext, revision }),
    showPackage: (id) => invoke<boolean>('show_package', { package: id }),
    showArchitecture: (id) => invoke<boolean>('show_architecture', { of: id }),
    moveToLine: (id, line, revision) =>
      invoke<EditResult>('move_to_line', { id, relationship: line.relationship, from: line.from, to: line.to, revision }),
    setUndeveloped: (id, undeveloped, revision) => invoke<EditResult>('set_undeveloped', { id, undeveloped, revision }),
    setUninstantiated: (id, uninstantiated, revision) => invoke<EditResult>('set_uninstantiated', { id, uninstantiated, revision }),
    setPublic: (id, isPublic, revision, module) => invoke<EditResult>('set_public', { id, public: isPublic, module: module ?? null, revision }),
    clearAwayText: (id, revision) => invoke<EditResult>('clear_away_text', { id, revision }),
    setSupportedByContract: (id, supportedByContract, revision) =>
      invoke<EditResult>('set_supported_by_contract', { id, supportedByContract, revision }),
    addTermContext: (node, term, revision) => invoke<EditResult>('add_term_context', { node, term, revision }),
    repairJoin: (id, relationship, revision) => invoke<EditResult>('repair_join', { id, relationship, revision }),
    setText: (id, field, text, language) => invoke<EditResult>('set_text', { id, field, text, language }),
    setStatementLanguage: (id, from, to, whenHeld) => invoke<EditResult>('set_statement_language', { id, from, to, whenHeld }),
    removeStatementText: (id, language) => invoke<EditResult>('remove_statement_text', { id, language }),
    addDescription: (id, text, language) => invoke<EditResult>('add_description', { id, text, language }),
    setDescriptionText: (id, key, text, language) => invoke<EditResult>('set_description_text', { id, key, text, language }),
    removeDescription: (id, key) => invoke<EditResult>('remove_description', { id, key }),
    editLanguages: () => invoke<EditLanguages | null>('edit_languages'),
    chooseSecondLanguage: (language) => invoke<SecondLanguage>('choose_second_language', { language }),
    clearSecondLanguage: () => invoke<SecondLanguage>('clear_second_language'),
    untaggedTexts: (language) => invoke<UntaggedTexts | null>('untagged_texts', { language }),
    tagUntagged: (language, revision) => invoke<EditResult>('tag_untagged', { language, revision }),
    setPatternText: (topic, text, language) => invoke<EditResult>('set_pattern_text', { topic, text, language }),
    declareParameter: (token, definition, newPackageName) => invoke<EditResult>('declare_parameter', { token, definition, newPackageName }),
    patternForm: (text) => invoke<PatternFormResult>('pattern_form', { text }),
    instantiateForm: (id) => invoke<InstantiateFormResult>('instantiate_form', { id }),
    patternSummary: (text) => invoke<PatternSummaryResult>('pattern_summary', { text }),
    importQuestions: () => invoke<ImportQuestions>('import_questions'),
    // Numbered as an open: the file written opens in place of the file
    // read-only, its phases told and its Cancel heard (RS8, RS9).
    importGsnMetamodel: (name) => numbered((mine) => invoke<ImportOpened>('import_gsn_metamodel', { name, ticket: mine })),
    usePattern: (text, ask, revision) => invoke<EditResult>('use_pattern', { text, ask, revision }),
    patternPreview: (text, ask) => invoke<PatternPreview>('pattern_preview', { text, ask }),
    pickPatternFile: () => invoke<PickedPattern | null>('pick_pattern_file'),
    undo: (revision) => invoke<EditResult>('undo', { revision: revision ?? null }),
    redo: () => invoke<EditResult>('redo'),
    history: () => invoke<History>('history'),
    save: (name, revision, reviewRevision) => invoke<SaveResult>('save', { name, revision, reviewRevision }),
    saveAs: (name, revision, reviewRevision) => invoke<SaveResult>('save_as', { name, revision, reviewRevision }),
    // The shell names the report beside the case; the page's name is for the browser.
    saveReview: (_caseName, revision, reviewRevision, at) => invoke<SaveResult>('save_review', { revision, reviewRevision, at }),
    saveReviewAs: (_caseName, revision, reviewRevision, at) => invoke<SaveResult>('save_review_as', { revision, reviewRevision, at }),
    openReviewDialog: (at) => invoke<ReviewOpened | null>('open_review_dialog', { at }),
    openChangesDialog: () => invoke<ChangesOpened | null>('open_changes_dialog'),
    openChangesBytes: (bytes) => invoke<ChangesOpened>('open_changes_bytes', bytes),
    closeChanges: () => invoke<boolean>('close_changes'),
    changeImpact: () => invoke<ChangeImpact | null>('change_impact'),
    decideChange: (artifact, question, verdict, reason, by, at) => invoke<ReviewResult>('decide_change', { artifact, question, verdict, reason, by, at }),
    dismissSuggestion: (artifact, question, made) => invoke<ReviewResult>('dismiss_suggestion', { artifact, question, made }),
    acceptSuggestion: (artifact, question, made, by, at) => invoke<ReviewResult>('accept_suggestion', { artifact, question, made, by, at }),
    undecideChange: (artifact, question) => invoke<ReviewResult>('undecide_change', { artifact, question }),
    openReviewBytes: (bytes, at) => invoke<ReviewOpened>('open_review_bytes', bytes, { headers: { 'af-at': String(at) } }),
    reviewBeside: {
      exists: () => invoke<boolean>('review_beside'),
      open: (at) => invoke<ReviewOpened | null>('open_review_beside', { at }),
    },
    saveReviewMarkdown: (_caseName, revision, text) => invoke<SaveResult>('save_review_markdown', { text, revision }),
    saveFindings: (_caseName, revision, text, format) => invoke<SaveResult>('save_findings', { text, revision, format }),
    saveClaimsEvidence: (_caseName, revision, text) => invoke<SaveResult>('save_claims_evidence', { text, revision }),
    exportSvg: (request) => invoke<SaveResult>('export_svg', { request }),
    exportPage: (request) => invoke<SaveResult>('export_page', { request }),
    // The shell holds the window's close while changes are not saved
    // (af-desktop's CLOSE_REQUESTED), and closes it on `quit`.
    closeGuard: {
      // Rust is told the page heard, so a page that has stopped does not
      // hold the window open for good.
      listen: (ask) =>
        listen('af-close-requested', () => {
          void invoke('close_heard').catch(() => undefined);
          ask();
        }),
      quit: () => invoke('quit'),
    },
    openAddress: (href) => invoke('open_address', { address: href }),
    openProductAddress: (href) => invoke('open_product_address', { address: href }),
    agents: {
      web: false,
      state: () => invoke<Agents>('agents'),
      server: () => invoke<AgentServer | null>('agents_server'),
      openFile: (which) => invoke('open_agent_file', { which }),
      tools: {
        look: () => invoke<AgentTool[]>('agent_tools'),
        connect: (tool, seen) => invoke('connect_agent_tool', { tool, seen }),
        disconnect: (tool, seen) => invoke('disconnect_agent_tool', { tool, seen }),
      },
      set: (on, always) => invoke<Agents>('set_agents', { on, always }),
      answer: (id, answer, library) => invoke<Agents>('answer_agent', { id, answer, library }),
      withdrawLibrary: (client) => invoke<Agents>('withdraw_agent_library', { client }),
      withdrawAlways: (client) => invoke<Agents>('withdraw_agent_always', { client }),
      setFindingsCap: (cap) => invoke('set_agent_findings_cap', { cap }),
      tell: (asked, selected) => invoke('tell_agents', { asked, selected }),
      tellPatterns: (patterns) => invoke('tell_agents_patterns', { patterns }),
      listen: async (changed, filed, saved) => {
        const stops = await Promise.all([
          listen('af-agents-changed', () => changed()),
          listen<AgentFiled>('af-review-changed', (event) => filed(event.payload)),
          listen<AgentSaved>('af-agent-saved', (event) => saved?.(event.payload)),
        ]);
        return () => stops.forEach((stop) => stop());
      },
    },
    setLanguage: (language) => invoke('set_language', { language }),
    readIn: (language) => invoke('read_in', { language }),
    setSharedLeaves: (once) => invoke('set_shared_leaves', { once }),
    setStyle: (style) => invoke('set_style', { style }),
    // The core lives as long as the window.
    dispose: () => undefined,
    initialFile: () => invoke<OpenedFile | null>('initial_file'),
    openDialog: () => numbered((mine) => invoke<OpenedFile | null>('open_dialog', { ticket: mine })),
    // The shell keeps the paths of the files it read itself, and reads them again.
    recent: {
      list: () => invoke<RecentFile[]>('recent_files'),
      // The shell reads the file and opens it in one command, and runs
      // commands in the order they are sent: `wanted` is asked before.
      open: async (id, wanted) => (wanted() ? numbered((mine) => invoke<OpenedFile | null>('open_recent', { id, ticket: mine })) : null),
      clear: async () => {
        for (const file of await invoke<RecentFile[]>('recent_files')) await invoke('forget_recent', { id: file.id });
      },
      remember: async () => undefined,
      keepsCopies: false,
    },
    // The pattern library's folders (TP9): the shell keeps their paths, lists
    // the files in them with their stamps, and reads or opens only a file of
    // a folder it keeps.
    library: {
      list: async () =>
        (await invoke<Omit<LibrarySource, 'kind'>[]>('pattern_library')).map((folder): LibrarySource => ({ ...folder, kind: 'folder' })),
      text: (id) => invoke<string | null>('library_text', { id }),
      addFolder: () => invoke<string | null>('add_pattern_folder'),
      addFiles: null,
      remove: (id) => invoke('remove_pattern_folder', { id }),
      open: async (id, wanted) => (wanted() ? numbered((mine) => invoke<OpenedFile | null>('open_library_file', { id, ticket: mine })) : null),
    },
    // The desktop writes the report itself: nothing is handed over.
    handedOver: null,
    // The shell keeps the copy in the working folder beside the file, and
    // knows which file is open: the name is the page's, for the browser.
    recovery: {
      found: () => invoke<FoundRecovery | null>('recovery_found'),
      restore: () => invoke<EditResult>('restore_recovery'),
      discard: () => invoke('discard_recovery'),
      next: () => invoke<FoundRecovery | null>('recovery_next'),
      keep: (_name, revision) => invoke<KeepResult>('keep_recovery', { revision }),
    },
  };
}
