// What both runtimes are asked, the same calls in the same order: a user
// who opens cases, reads all there is of them, edits, is refused, takes
// back, reviews and saves. Nothing here says what an answer should be: the
// core's own tests do. The two runtimes' answers are compared.

import type { Core, EditResult, ElementKind, FindingShown, LineEnds, OpenedFile } from '../src/core/Core';

/** A time told to the core, which has no clock: the same on both. */
const AT = 1_764_000_000_000;

export interface Runtime {
  /** Opens the case the run saves over, as the runtime opens a file it can save. */
  placed(core: Core): Promise<OpenedFile | null>;
  /** A sample's bytes, by its file's name. */
  sample(name: string): Promise<Uint8Array>;
  /** A change file's bytes, by its name. */
  changes(name: string): Promise<Uint8Array>;
}

/** The revision after `result`, or before it. */
const after = (result: EditResult | null, before: number) =>
  result && (result.result === 'applied' || result.result === 'shown') ? result.revision : before;

/** Everything there is to read of a case, and of each node and line drawn. */
async function readAll(core: Core): Promise<void> {
  await core.history();
  const diagram = await core.diagram();
  await core.outline();
  await core.overview();
  await core.legend();
  await core.packages();
  await core.evidence();
  await core.citableEvidence();
  await core.caseInputs();
  await core.cse();
  await core.glossary();
  await core.termUses();
  await core.review();
  await core.proposing();
  await core.problems();
  for (const typed of ['G1', 'the system', 'sytem', 'systems', '故障', 'x'.repeat(301)]) await core.find(typed, 5, { kinds: [], states: [], modules: [], languages: [], under: [] }, null);
  await core.find('', 5, { kinds: ['goal'], states: ['undeveloped'], modules: [], languages: ['en'], under: [] }, null);
  await core.linkedFiles();
  await core.contractParticipants();
  await core.editLanguages();
  await core.untaggedTexts(null);
  await core.changeImpact();
  await core.importQuestions();
  await core.rebaseNext();
  await core.exportSplitOffer('case.sacm.xmi');
  await core.addChoices(null);
  const nodes = [...new Set(diagram?.diagram.nodes.map((node) => node.id) ?? [])];
  await core.overviewPictures(nodes.slice(0, 2));
  for (const id of nodes) {
    await core.element(id);
    await core.connections(id);
    await core.addChoices(id);
    await core.awayChoices(id);
    await core.challengeChoices(id, null);
    await core.defeatChoice(id, null);
    await core.acpNodeRefusal(id);
    await core.removal(id);
    await core.moveTargets(id);
    await core.moduleTargets(id);
    await core.connectTargets(id);
    await core.connectChildren(id);
    await core.instantiateForm(id);
    await core.packet(id, null);
    await core.glossaryUses(id);
  }
  for (const edge of diagram?.diagram.edges ?? []) {
    const line: LineEnds = { from: edge.from, to: edge.to };
    await core.relationship(edge.relationship);
    await core.moduleLine(edge.relationship);
    await core.challengeChoices(edge.relationship, line);
    await core.defeatChoice(edge.relationship, line);
    await core.acpChoices(edge.relationship, line);
    await core.multiplicityChoices(edge.relationship, line);
    await core.lineRemoval(edge.relationship, line);
  }
}

/** The case that is saved: opened as a file, edited, reviewed, saved over, and closed. */
export async function saved(core: Core, runtime: Runtime): Promise<void> {
  const opened = await runtime.placed(core);
  if (opened === null) throw new Error('the case to save did not open');
  const { name } = opened;
  await core.recovery.found(name);
  await core.recovery.restore();
  await core.recovery.next?.();
  let revision = (await core.history()).revision;
  revision = after(await core.setText('G1', 'statement', 'Saved by either runtime: 安全 & <sound>.', 'en'), revision);
  await core.fileFinding('G1', ['CL.1'], 'Two claims. 二つの主張。', 'Split it.', 'Ana', AT);
  const review = await core.review();
  // Of a revision that is no longer the case's: nothing may be written.
  await core.save(name, revision - 1, null);
  await core.save(name, revision, review?.revision ?? null);
  await core.history();
  await core.resolveFinding('F1', await shownOf(core, 'F1'), 'Ana', 'Split.', AT);
  await core.saveReview(name, revision, (await core.review())?.revision ?? 0, AT);
  await core.history();
  await core.setText('G1', 'name', 'Not saved', 'en');
  // A state the case has not reached is not saved as though it had.
  await core.save(name, 99_999, null);
  await core.recovery.keep(name, revision);
  await core.recovery.keep(name, (await core.history()).revision);
  await core.history();
  await core.undo();
  await core.history();
  await core.recovery.keep(name, (await core.history()).revision);
  await core.close();
  await core.recovery.discard();
  await core.history();
  await core.diagram();
}

/** Each edit a node, a line, a term or a module has, with what refuses them. */
async function edits(core: Core): Promise<void> {
  await core.newCase('new.sacm.xmi', 'A new case', 'Its argument');
  let revision = (await core.history()).revision;
  const did = async (result: Promise<EditResult>): Promise<string | null> => {
    const answer = await result;
    revision = after(answer, revision);
    return answer !== null && answer.result === 'applied' ? answer.element : null;
  };
  const add = async (parent: string | null, kind: ElementKind) => (await did(core.add(parent, kind, revision))) ?? '';

  const top = (await core.diagram())?.diagram.nodes[0]?.id ?? '';
  await did(core.setText(top, 'statement', 'The system is safe.', 'en'));
  await did(core.setText(top, 'statement', 'システムは安全である。', 'ja'));
  const strategy = await add(top, 'strategy');
  const first = await add(strategy, 'goal');
  const second = await add(strategy, 'goal');
  const solution = await add(first, 'solution');
  const context = await add(top, 'context');
  const assumption = await add(top, 'assumption');
  const justification = await add(strategy, 'justification');
  // Refused: a revision that is past, a place GSN does not allow, an id there is not, a text XML cannot hold.
  await did(core.add(first, 'goal', revision - 1));
  await did(core.add(solution, 'goal', revision));
  await did(core.add('nothing', 'goal', revision));
  await did(core.setText(first, 'statement', 'a\u0000b', 'en'));
  await did(core.remove('nothing', revision));

  await did(core.setText(first, 'name', 'First', undefined));
  await did(core.setText(first, 'identifier', 'G20', undefined));
  await did(core.renumber([first], revision));
  await did(core.setStatementLanguage(top, 'ja', 'de', 'refuse'));
  await did(core.removeStatementText(top, 'de'));
  await did(core.addDescription(top, 'Another description.', 'en'));
  const description = (await core.element(top))?.furtherDescriptionKeys[0] ?? '';
  await did(core.setDescriptionText(top, description, 'Reworded.', 'en'));
  await did(core.removeDescription(top, 'nothing'));
  await did(core.removeDescription(top, description));
  await did(core.setUndeveloped(second, true, revision));
  await did(core.setUninstantiated(second, true, revision));
  await did(core.setPublic(first, true, revision));
  await did(core.setPublic(first, false, revision, 'nothing'));
  await did(core.setSupportedByContract(second, true, revision));
  await did(core.setSupportedByContract(second, false, revision));
  await did(core.challenge(first, null, 'goal', revision));
  await did(core.setDefeated(assumption, null, true, revision));
  await did(core.connectNode(second, top, false, revision));
  await did(core.connectChild(top, context, true, revision));
  await did(core.moveNode(justification, top, revision));
  await did(core.moveNode(second, null, revision));

  const line = (await core.diagram())?.diagram.edges.find((edge) => edge.from === strategy && edge.to === first);
  if (line) {
    const ends = { from: line.from, to: line.to };
    await did(core.addAcp(line.relationship, ends, 'description', 'Confidence', revision));
    const claim = (await core.diagram())?.diagram.edges.find((edge) => edge.relationship === line.relationship)?.acps[0];
    await core.acpRemoval(line.relationship, claim?.claim ?? '');
    await did(core.removeAcp(line.relationship, claim?.claim ?? '', true, revision));
    await did(core.linkAcp(line.relationship, ends, first, revision));
    await did(core.setMultiplicity(line.relationship, ends, 'many', revision));
    await did(core.setMultiplicity(line.relationship, ends, null, revision));
    await did(core.setDefeated(line.relationship, ends, true, revision));
    await did(core.clearDeclaration(line.relationship, revision));
    await did(core.setText(line.relationship, 'statement', 'Why the premise is enough.', 'en'));
    await core.relationship(line.relationship);
    await did(core.moveToLine(second, { relationship: line.relationship, ...ends }, revision));
    await did(core.repairJoin(first, line.relationship, revision));
    await did(core.removeLine(line.relationship, ends, revision));
  }

  const term = await did(core.addTerm(null, 'Glossary', 'free from unacceptable risk', 'With no risk that is unacceptable.', 'en', []));
  const category = await did(core.addCategory(null, 'Glossary', 'Safety terms', 'en'));
  if (category !== null) {
    const within = await did(core.addTerm(null, 'Glossary', 'residual risk', '', 'en', [category]));
    if (within !== null) await did(core.removeTerm(within));
  }
  if (term !== null && category !== null) {
    await did(core.setTermText(term, 'definition', '受容できないリスクがないこと', 'ja'));
    await did(core.setTermCategories(term, [category]));
    await did(core.setCategoryName(category, 'Terms of safety', 'en'));
    await did(core.addTermContext(first, term, revision));
    await core.glossaryUses(term);
    await did(core.removeCategory(category));
    await did(core.removeTerm(term));
  }
  const standards = await did(core.addGlossary('Standards', 'en'));
  if (standards !== null) await did(core.setGlossaryName(standards, 'Standards cited', 'en'));

  await did(core.setEvidenceLocation(solution, null, 'Evidence', 'reports/test.pdf#3', 'en'));
  await core.evidence();
  await did(core.setEvidenceArtifact(solution, null, 'Evidence', 'version', '1.2', undefined));
  await did(core.setEvidenceArtifact(solution, null, 'Evidence', 'owner', 'Test team', undefined));
  await did(core.setEvidenceArtifact(solution, null, 'Evidence', 'status', 'Approved', undefined));
  const held = (await core.citableEvidence())?.rows ?? [];
  const [cited, resource] = ['Artifact', 'Resource'].map((of) => held.find((each) => each.class === of)?.id ?? '');
  await did(core.setCovers(cited, 'system', 'The system', 'en', '4.3'));
  await did(core.stopCiting(solution, cited));
  await did(core.citeEvidence(solution, cited));
  // Refused while cited, or asked of something else; then removed.
  await did(core.removeArtifact(cited, revision));
  await did(core.removeResource(solution, revision));
  for (const { id } of held) await did(core.stopCiting(solution, id));
  await did(core.removeArtifact(cited, revision));
  await did(core.removeResource(resource, revision));

  const module = await did(core.addModule(null, 'Braking'));
  if (module !== null) {
    await did(core.renameModule(module, 'Braking function'));
    await did(core.setPackageDescription(module, 'What braking does.', 'en'));
    await did(core.addModuleInside(module, 'Inside'));
    await core.showPackage(module);
    await core.diagram();
    await did(core.moveToModule(second, module, revision));
    await core.showArchitecture(null);
    await core.diagram();
    await core.showPackage(null);
    await did(core.addAway(top, 'goal', second, false, null, revision));
    await did(core.addModuleReference(top, module, false, revision));
    await did(core.removeModule(module, revision));
  }
  const root = (await core.packages())?.find((each) => each.theCase)?.id ?? '';
  await did(core.setCaseName(root, 'Renamed', 'en', revision));
  await did(core.foldStrategy(strategy, revision));
  await did(core.addChoice(strategy, revision));
  await did(core.removeChoice(strategy, revision));
  await did(core.tagUntagged('en', revision));
  await core.chooseSecondLanguage('ja');
  await core.clearSecondLanguage();
  await did(core.remove(first, revision));

  await readAll(core);
  for (let undone = 0; undone < 5; undone += 1) await did(core.undo());
  for (let redone = 0; redone < 6; redone += 1) await did(core.redo());
  await core.history();

  // In another language, and drawn otherwise.
  await core.setLanguage('ja');
  await core.element(top);
  await core.setLanguage('en');
  await core.readIn('ja');
  await core.editLanguages();
  await core.diagram();
  await core.element(top);
  await core.readIn('en');
  await core.setSharedLeaves(true);
  await core.setStyle({ textSize: 18, textLineHeight: 24, identifierSize: 14, identifierLineHeight: 18 });
  await core.diagram();
  await core.setStyle({ textSize: 13, textLineHeight: 18, identifierSize: 11, identifierLineHeight: 14 });
  await core.setSharedLeaves(false);
}

/** The finding `id` as a form shows it. */
async function shownOf(core: Core, id: string): Promise<FindingShown> {
  const finding = (await core.review())?.findings.find((each) => each.id === id);
  if (!finding) throw new Error(`no ${id}`);
  const { node, guidelines, problem, repair, doubt, status, noLongerApplies } = finding;
  const resolved = status.status === 'resolved' ? { by: status.by, note: status.note, outcome: status.outcome ?? null } : null;
  return { node: node.id, guidelines, problem, repair, doubt: doubt ?? null, resolved, noLongerApplies: noLongerApplies && { at: noLongerApplies.at, by: noLongerApplies.by, client: noLongerApplies.client, reason: noLongerApplies.reason, against: noLongerApplies.against } };
}

/** A review of a sample: findings, marks, requests, challenges and proposals, to an accept and its undo. */
async function reviewed(core: Core, runtime: Runtime): Promise<void> {
  await core.open(await runtime.sample('prechecks.sacm.xmi'), 'prechecks.sacm.xmi');
  await core.guidelines();
  await core.fileFinding('G3', ['CL.1'], 'Two claims.', 'Split it.', 'Ana', AT);
  await core.fileFinding('G3', ['No.1'], 'Of a guideline there is not.', null, null, AT);
  await core.fileFinding('G4', ['CL.5'], 'Unbounded.', null, null, AT + 1);
  await core.editFinding('F1', await shownOf(core, 'F1'), ['CL.2'], 'Two claims in one.', null, AT + 2);
  const shown = await shownOf(core, 'F1');
  // Found with the case, and a problem in the words handed in for it.
  const { revision } = await core.history();
  await core.findInProblems({ revision, problems: [{ place: 0, code: 'UNSUPPORTED', severity: 'warning', text: 'G3 has no support.', elements: ['G3'] }] });
  for (const typed of ['two claims', 'no support', 'F1']) await core.find(typed, 5, { kinds: [], states: [], modules: [], languages: [], under: [] }, null);
  // Of what it does not say: refused (#1800).
  await core.resolveFinding('F1', { ...shown, problem: 'Two claims.' }, 'Bo', 'Split.', AT + 3);
  await core.resolveFinding('F1', shown, 'Bo', 'Split.', AT + 3);
  // Resolved since it was shown: refused, and again as it is now.
  await core.resolveFinding('F1', shown, 'Bo', 'Split again.', AT + 3);
  await core.resolveFinding('F1', await shownOf(core, 'F1'), 'Bo', 'Split again.', AT + 3);
  await core.reopenFinding('F1');
  await core.confirmFinding('F1', await shownOf(core, 'F1'));
  // No agent's word is on it, and what was said last of it is taken back or not (#1929).
  await core.confirmNoLonger('F1', await shownOf(core, 'F1'), 'Bo', AT + 3);
  const unsaid = await shownOf(core, 'F1');
  // Together, all or none: with no word on it, with one it does not have, and of none.
  await core.confirmTogether([{ id: 'F1', shown: unsaid }], 'Bo', AT + 3);
  const word = { at: AT + 3, by: null, client: 'an agent', reason: 'It was split.', against: null };
  await core.confirmTogether([{ id: 'F1', shown: { ...unsaid, noLongerApplies: word } }, { id: 'F9', shown: unsaid }], null, AT + 3);
  await core.confirmTogether([], 'Bo', AT + 3);
  // Nothing said of how: refused.
  await core.resolveFinding('F1', await shownOf(core, 'F1'), 'Bo', null, AT + 3);
  await core.resolveFinding('F1', await shownOf(core, 'F1'), 'Bo', 'Split.', AT + 3);
  await core.takeBackFinding('F1');
  await core.takeBackFinding('F1');
  await core.removeFinding('F2');
  await core.markNothingFound('G5', 'wording', 'Ana', AT + 4);
  await core.removeMark('G5', 'wording');
  await core.markNothingFound('G5', 'reasoning', null, AT + 5);
  // One guideline's result (#1397): none is recorded alone here, which each says alike.
  await core.removeAssessment('G5', 'LF.1');
  await core.askReview('branch', ['G3'], 'Ana', AT + 6);
  await core.withdrawReviewRequest('R1', AT + 7);
  await core.askChallenge('element', ['G4'], null, AT + 8);
  await core.dismissReviewRequest('R2', AT + 9);
  await core.fileChallenge('G4', ['CL.5'], 'It may not hold in rain.', null, 'rebutting', 'Bo', AT + 10);
  const challenge = (await core.review())?.findings.at(-1)?.id ?? '';
  const doubted = await shownOf(core, challenge);
  await core.recordChallenge(challenge, doubted, 'Bo', 'So.', AT + 11, (await core.history()).revision);
  await core.recordRefutation(challenge, doubted, 'Ana', null, AT + 12, (await core.history()).revision);
  await core.resolveChallenge(challenge, doubted, 'refuted', 'Ana', 'It does.', AT + 13);
  await core.review();

  // What a proposal changes is not the case's until it is accepted.
  const started = await core.startProposal('F1', 'Ana', AT + 14);
  const proposal = started !== null && started.result === 'shown' ? (started.proposal ?? '') : '';
  await core.setText('G3', 'statement', 'Proposed.', 'en');
  await core.proposing();
  await core.closeProposal(AT + 15);
  await core.element('G3');
  await core.setProposalWhy(proposal, 'It says one thing.');
  await core.openProposal(proposal);
  await core.closeProposal(AT + 16);
  await core.acceptProposal(proposal, 'Done.', [], 'Ana', AT + 17);
  // In the case, it is not opened again.
  await core.reopenProposal(proposal);
  // Decided once: neither accepted nor rejected again.
  await core.acceptProposal(proposal, null, [], null, AT + 18);
  await core.rejectProposal(proposal, null, null, AT + 19);
  const past = await core.history();
  await core.element('G3');
  // Undone, it is open again with the undo; asked at that revision again, nothing is.
  await core.undo(past.revision);
  await core.undo(past.revision);
  await core.element('G3');
  await core.settleProposal(proposal);
  await core.remakeProposal(proposal, AT + 20);
  await core.reopenProposal(proposal);
  await core.reopenProposal('P9');
  await core.review();
  await core.redo();

  await core.startProposal(null, null, AT + 21);
  await core.setText('G4', 'statement', 'Proposed too.', 'en');
  await core.closeProposal(AT + 22);
  const other = (await core.review())?.proposals.at(-1)?.id ?? '';
  await core.acceptChain([other, 'P9'], [null, null], [], null, AT + 23);
  await core.rejectProposal(other, 'Bo', 'No.', AT + 24);
  await core.reopenProposal(other);
  await core.review();
  await core.rejectProposal(other, 'Bo', 'No.', AT + 24);
  await core.removeProposal(other, AT + 25);
  await core.acceptPatternProposal('P9', null, [], null, AT + 26);
  await core.openProposedPattern('p.sacm.xmi', 'P9');
  await core.openReviewBytes(new TextEncoder().encode('{"format": "something-else"}'), AT + 27);
  await core.openChangesBytes(new TextEncoder().encode('{}'));
  await core.closeChanges();
  await readAll(core);
}

/** Patterns: made, used, instantiated, and a text that is none. */
async function patterns(core: Core, runtime: Runtime): Promise<void> {
  const text = new TextDecoder().decode(await runtime.sample('pattern-hazards.sacm.xmi'));
  await core.patternSummary(text);
  await core.patternForm(text);
  await core.patternForm('not a pattern');
  await core.newPattern('p.sacm.xmi', 'A pattern', 'Its argument', 'a-pattern', '1.0');
  await core.setPatternText('intent', 'To argue over each hazard.', 'en');
  await core.declareParameter('{system}', 'The system argued over.', 'Glossary');
  await readAll(core);
  await core.open(await runtime.sample('sample.sacm.xmi'), 'sample.sacm.xmi');
  const ask = {
    goal: 'G2',
    values: [{ token: '{software}', value: 'The control software' }],
    balls: [],
    choices: [],
    takeStatement: true,
    instantiate: false,
  };
  await core.patternPreview(text, ask);
  await core.usePattern(text, ask, (await core.history()).revision);
  const copy = (await core.packages())?.find((each) => each.pattern)?.id ?? 'nothing';
  await core.removePattern(copy, (await core.history()).revision);
}

/** A change file opened on the case it is of: each report it asks about decided, or refused, and one taken back. */
async function changeDecided(core: Core, runtime: Runtime): Promise<void> {
  await core.open(await runtime.sample('assurance-forge-braking-example.sacm.xmi'), 'braking.sacm.xmi');
  await core.openChangesBytes(await runtime.changes('braking-baseline-4.3.changes.json'));
  const reports = (await core.changeImpact())?.reports ?? [];
  for (const [index, report] of reports.entries()) {
    await core.decideChange(report.artifact, report.question, index % 2 === 0 ? 'stillValid' : 'needsUpdate', index === 0 ? null : 'As tested.', 'Ana', AT + index);
  }
  await core.decideChange(reports[0]?.artifact ?? '', 'another question', 'stillValid', 'Why.', null, AT);
  // With no agent here to have suggested one, each is refused alike.
  for (const report of reports.slice(0, 2)) {
    await core.acceptSuggestion(report.artifact, report.question, AT, 'Ana', AT + 1);
    await core.dismissSuggestion(report.artifact, report.question, AT);
  }
  await core.changeImpact();
  for (const report of reports.slice(0, 3)) await core.undecideChange(report.artifact, report.question);
  await core.changeImpact();
  await core.review();
  await core.closeChanges();
}

/** Samples read whole, and files that are refused or read-only. */
async function read(core: Core, runtime: Runtime): Promise<void> {
  for (const name of ['assurance-forge-example', 'contract', 'linked-case', 'untagged']) {
    await core.open(await runtime.sample(`${name}.sacm.xmi`), `${name}.sacm.xmi`);
    await readAll(core);
    for (const each of (await core.packages()) ?? []) await core.contractTable(each.id);
  }
  await core.open(await runtime.sample('linked-case.sacm.xmi'), 'linked-case.sacm.xmi');
  await core.linkFile('linked-steering.sacm.xmi', await runtime.sample('linked-steering.sacm.xmi'));
  await core.linkFile('not-cited.sacm.xmi', new Uint8Array([1, 2]));
  await core.linkFailed('linked-steering.sacm.xmi', 'AF-LINKED-001');
  await core.linkedFiles();
  await changeDecided(core, runtime);
  await core.open(await runtime.sample('architecture.sacm.xmi'), 'architecture.sacm.xmi');
  await core.showArchitecture(null);
  await core.legend();
  for (const line of (await core.diagram())?.diagram.edges ?? []) await core.moduleLine(line.relationship);
  await core.open(await runtime.sample('modular.sacm.xmi'), 'modular.sacm.xmi');
  await core.addContractModule('A contract', ((await core.contractParticipants())?.modules ?? []).map((each) => each.id).slice(0, 2));
  await core.clearAwayText('nothing', (await core.history()).revision);
  // The case that was open is closed by an open that is refused.
  await core.open(new TextEncoder().encode('<not xml'), 'broken.sacm.xmi');
  await core.diagram();
  await core.open(new Uint8Array(), 'empty.sacm.xmi');
  await core.open(await runtime.sample('gsn-metamodel.xmi'), 'gsn-metamodel.xmi');
  await core.add(null, 'goal', (await core.history()).revision);
  await core.save('gsn-metamodel.xmi', (await core.history()).revision, null);
  await core.importQuestions();
  await core.history();
  await core.close();
}

/** Every part, each named as it starts. */
export async function run(core: Core, part: (name: string) => void, runtime: Runtime): Promise<void> {
  const parts = { saved, edits, reviewed, patterns, read };
  for (const [name, steps] of Object.entries(parts)) {
    part(name);
    await steps(core, runtime);
  }
}
