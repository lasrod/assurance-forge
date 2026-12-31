// A proposal's changes in words (PP10 of ARCHITECTURE.md):
// the core sends each command's name, the kind it adds, the text it sets and
// the elements it names, in the order of the command's fields; the words are
// made here. A node is named by its identifier as the view draws it; one the
// view does not draw is one an earlier change of the proposal added, when it
// is not open, or one the case has lost since. A term or category is named
// from the glossary shown. In a proposal's detail, a text it writes, and a
// pattern's name its words quote, is in its own language (WCAG 3.1.2, #1190):
// the one its command writes it in.

import type { ArtifactField, ProblemElement, ProposalChange, ReviewFinding, ReviewProposal, TextField } from '../core/Core';
import { heldLineName } from '../diagram/addMenu';
import { languageName } from '../design';
import { PATTERN_TOPICS } from '../patterns/patternEditor';
import type { Language, MessageKey } from '../i18n/messages';
import type { ReactNode } from 'react';
import { quoting, slot, type Quoted } from '../shared/caseText';
import { kindName } from '../shared/nodeNames';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/**
 * The name the glossary shown gives a term or category, or null; with the
 * name's language, where it is known, which a proposal's detail gives it
 * (#1190): null for a name with none, read as English (#1307); `IN_NO_LANGUAGE` for a term shown by its text, in no language (LG7).
 */
export type TermName = (id: string) => string | { name: string; language: string | null } | null;

/** `termName`, which also names a category the proposal itself adds, as it adds it: the glossary shown does not have it yet (#1657). */
function withAdded(proposal: ReviewProposal, termName: TermName): TermName {
  const made = new Map<string, { name: string; language: string | null }>();
  for (const change of proposal.changes) {
    // Last: a glossary made for it comes before it.
    const id = change.command === 'addCategory' ? change.created.at(-1) : undefined;
    if (id !== undefined && change.texts[0]) made.set(id, { name: change.texts[0], language: textLanguage(change, 0) ?? null });
  }
  return (id) => termName(id) ?? made.get(id) ?? null;
}

/** What a `setText` sets, in words. */
const SET_TEXT: Record<TextField, MessageKey> = {
  identifier: 'proposalChangeSetIdentifier',
  name: 'proposalChangeSetName',
  statement: 'proposalChangeSetStatement',
  multiplicityLabel: 'proposalChangeSetMultiplicityLabel',
  participant: 'proposalChangeSetParticipant',
};

/** The number a further description's label shows, from its place (1 for the second, "Description 2"; #1364). */
function descriptionNumber(index: string | undefined): string {
  const place = Number.parseInt(index ?? '', 10);
  return Number.isFinite(place) ? String(place + 1) : '';
}

/** How a change names a node, in words. */
type NodeWords = (element: ProblemElement | undefined) => string;

/** How a change sets a text it quotes among its words, in its language: as it is, unless the words are cut into parts. */
type QuoteWords = (text: string, language: string | null | undefined) => string;

const asItIs: QuoteWords = (text) => text;

/** The language a change writes its `index`th text in: undefined when the core has not said. */
function textLanguage(change: ProposalChange, index: number): string | null | undefined {
  return change.textLanguages?.[index];
}

/**
 * Text a proposal brings from outside, as a file or an agent wrote it, made
 * safe to set among the words: without control characters, among them the
 * mark that stands for a link (`MARK`), without those that hold a quoted
 * text's place (`slot`), and without the characters that reorder text
 * around them (#884 review).
 */
export function clean(text: string): string {
  return text.replace(/[\p{Cc}\u{E000}-\u{E00B}\u061C\u200E\u200F\u202A-\u202E\u2066-\u2069]/gu, '');
}

/** Stands for a text that holds nothing the words can show, as Unicode's replacement character does. */
const NOT_SHOWN = '\uFFFD';

/**
 * A text a proposal writes or takes out, as the words quote it: `clean`,
 * each run of line breaks and tabs one space, so that the words around it
 * stay apart. Only an empty text is empty: one with nothing to show is
 * `NOT_SHOWN`, one of characters drawn as nothing among them, as zero-width
 * spaces and blank Braille are (#1779).
 */
function said(text: string): string {
  const shown = clean(text.replace(/[\t\n\v\f\r\u0085\u2028\u2029]+/g, ' '));
  const drawn = shown.replace(/[\p{Default_Ignorable_Code_Point}\u2800]/gu, '');
  return text !== '' && drawn.trim() === '' ? NOT_SHOWN : shown;
}

/** `said`, and at most `most` characters, an ellipsis for the rest. */
function capped(text: string, most: number): string {
  const characters = [...said(text)];
  return characters.length > most ? `${characters.slice(0, most - 1).join('')}…` : characters.join('');
}

/**
 * An element a change of a proposal made: the change by its place among them,
 * from 1, null where it is not known; the identifier the proposal gives it;
 * whether that change adds a pattern's nodes, of which this is one; and,
 * where later changes name several nodes of that change that have no
 * identifier, which of them this is, from 1 in the order named (#1816).
 */
interface Made {
  change: number | null;
  identifier?: string;
  among?: boolean;
  node?: number;
}

/** The `n`th letter, from 1, and after Z: AA. A number would be taken for a place in the pattern. */
function letters(n: number): string {
  return n > 26 ? letters(Math.floor((n - 1) / 26)) + letters(((n - 1) % 26) + 1) : String.fromCharCode(64 + n);
}

/** What the changes of a proposal so far made, by id: an id made again is what made it last. */
type Added = Map<string, Made>;

/** A node by its identifier as the view draws it, or as what the proposal added, by the change that adds it where it has no identifier (#1779), or as lost. */
function plainNode(t: T, added: ReadonlyMap<string, Made>): NodeWords {
  return (element) => {
    if (element?.identifier) return said(element.identifier);
    const made = element && added.get(element.id);
    if (!made) return t('proposalNodeNotInCase');
    const { change, identifier, among, node } = made;
    if (identifier) return t('proposalNodeAddedNamed', { identifier: said(identifier) });
    if (change === null) return t('proposalNodeAdded');
    if (node !== undefined) return t('proposalNodeAddedByChangeOneOf', { change, letter: letters(node) });
    return t(among ? 'proposalNodeAddedByChangeAmong' : 'proposalNodeAddedByChange', { change });
  };
}

/**
 * A change of a proposal in words; `added` holds what the proposal's earlier
 * changes created.
 */
export function changeWords(change: ProposalChange, t: T, termName: TermName, added: ReadonlySet<string> = new Set()): string {
  return wordsWith(change, t, termName, plainNode(t, new Map([...added].map((id) => [id, { change: null }]))));
}

function wordsWith(change: ProposalChange, t: T, termName: TermName, node: NodeWords, quote: QuoteWords = asItIs): string {
  const [a, b, c, d] = change.elements;
  const kind = change.kind ? kindName(change.kind, t) : '';
  const term = (element: ProblemElement | undefined) => {
    const named = element ? termName(element.id) : null;
    if (named === null) return null;
    return typeof named === 'string' ? said(named) : quote(said(named.name), named.language);
  };
  // A module by its identifier, else its id; what a file says, made safe.
  const module = (element: ProblemElement | undefined) => clean(element?.identifier ?? element?.id ?? '');
  const texts = change.texts.map(said);
  // A term or category the glossary does not have is said without a name.
  const named = (key: MessageKey, generic: MessageKey, element: ProblemElement | undefined) => {
    const name = term(element);
    return name === null ? t(generic) : t(key, { term: name });
  };
  switch (change.command) {
    case 'add':
      return a ? t('proposalChangeAdd', { kind, node: node(a) }) : t('proposalChangeAddTop', { kind });
    case 'addAway':
      // The node it goes under, then the element of another module it cites (W60).
      return t(change.asContext ? 'proposalChangeAddAwayContext' : 'proposalChangeAddAway', { kind, node: node(a), cited: node(b) });
    case 'addModuleReference':
      // The node it goes under, then the module it names (W68).
      return t(change.asContext ? 'proposalChangeAddModuleReferenceContext' : 'proposalChangeAddModuleReference', { node: node(a), module: node(b) });
    case 'setText':
      // A line's description (W109): its relationship, then the nodes it is between, as below.
      if (b && change.field === 'statement') {
        const line = heldLineName({ from: node(b), to: change.elements.slice(2).map(node) }, t);
        // No diagram shows the text it had, so it is said here.
        if (change.replaced === null) return t(texts[0] ? 'proposalChangeSetLineDescription' : 'proposalChangeRemoveLineDescriptionUnsaid', { line });
        const replaced = quote(said(change.replaced), textLanguage(change, 0));
        return t(texts[0] ? 'proposalChangeReplaceLineDescription' : 'proposalChangeRemoveLineDescription', { line, replaced });
      }
      // Emptied, its statement in that language is removed, in words that name the language (#1776).
      if (change.field === 'statement' && change.texts[0] === '') {
        const language = textLanguage(change, 0);
        // A choice's label, in a case: every language of it goes, and its bound (`choice::set_label`, #1779).
        const choice = a?.kind === 'choice';
        if (choice && language) return t('proposalChangeRemoveChoiceLabel', { node: node(a), language: languageName(clean(language), t('interfaceLanguageTag')) });
        if (choice && language === null) return t('proposalChangeRemoveChoiceLabelNone', { node: node(a) });
        if (language) return t('proposalChangeRemoveStatementText', { node: node(a), language: languageName(clean(language), t('interfaceLanguageTag')) });
        if (language === null) return t('proposalChangeRemoveStatementTextNone', { node: node(a) });
        // Which language is not known: that a text goes is (#1816).
        return t(choice ? 'proposalChangeRemoveChoiceLabelUnsaid' : 'proposalChangeRemoveStatementTextUnsaid', { node: node(a) });
      }
      return t(SET_TEXT[change.field ?? 'statement'], { node: node(a) });
    case 'setPatternText':
      // A record with no topic says only that it changes the pattern.
      return change.patternTopic ? t('proposalChangeSetPatternText', { topic: t(PATTERN_TOPICS[change.patternTopic].label) }) : t('proposalChangeOther');
    case 'remove':
      return t('proposalChangeRemove', { node: node(a) });
    case 'move':
      return b ? t('proposalChangeMove', { node: node(a), to: node(b) }) : t('proposalChangeMoveTop', { node: node(a) });
    case 'moveToModule':
      // The node, and the module it goes into by its identifier (W105, #1359).
      return t('proposalChangeMoveToModule', { node: node(a), module: module(b) });
    case 'connect':
      // The node, and the node it is now also under; as context, its first (W47; #1324).
      return t(change.asContext ? 'proposalChangeConnectContext' : 'proposalChangeConnect', { node: node(a), to: node(b) });
    case 'connectChild':
      // The parent, then what is connected under it (W96; #1324).
      return t(change.asContext ? 'proposalChangeConnectChildContext' : 'proposalChangeConnectChild', { node: node(b), to: node(a) });
    case 'moveToLine':
      // The element, the line's relationship, and the nodes it runs from and to.
      return t('proposalChangeMoveToLine', { node: node(a), from: node(c), to: node(d) });
    case 'setUndeveloped':
      return t('proposalChangeUndeveloped', { node: node(a) });
    case 'setUninstantiated':
      return t('proposalChangeUninstantiated', { node: node(a) });
    case 'setPublic':
      // In one module of several, by its identifier (W107).
      return b ? t('proposalChangePublicIn', { node: node(a), module: module(b) }) : t('proposalChangePublic', { node: node(a) });
    case 'setSupportedByContract':
      return t('proposalChangeContract', { node: node(a) });
    case 'clearAwayText':
      // An away element's own text cleared (W95, #742): it then repeats what it cites.
      return t('proposalChangeClearAwayText', { node: node(a) });
    case 'setDefeated':
      // A line is named by its relationship, then the nodes it runs from and to.
      return c ? t('proposalChangeDefeatedLine', { from: node(b), to: node(c) }) : t('proposalChangeDefeated', { node: node(a) });
    case 'clearDeclaration':
      // The line's relationship, then the node its lines leave and its
      // premises, named as a refusal names it (W89, #940).
      return t('proposalChangeClearDeclaration', { line: heldLineName({ from: node(b), to: change.elements.slice(2).map(node) }, t) });
    case 'tagUntagged': {
      // The language tag the texts with none are given (#1195), named in
      // the interface's language; a tag an agent wrote, made safe.
      const tag = clean(change.texts[0] ?? '');
      return t('proposalChangeTagUntagged', { language: languageName(tag, t('interfaceLanguageTag')), tag });
    }
    case 'setStatementLanguage': {
      // The languages by their tags, named in the interface's language, and
      // what happens to a text already in the one it moves to (#1307, W94).
      const [from = '', to = '', whenHeld = 'refuse'] = change.texts.map(clean);
      const named = (tag: string) => languageName(tag, t('interfaceLanguageTag'));
      const values = { node: node(a), from: named(from), to: named(to) };
      if (!from) return t(whenHeld === 'replace' ? 'proposalChangeStatementLanguageNoneReplace' : 'proposalChangeStatementLanguageNone', values);
      return t(whenHeld === 'swap' ? 'proposalChangeStatementLanguageSwap' : whenHeld === 'replace' ? 'proposalChangeStatementLanguageReplace' : 'proposalChangeStatementLanguage', values);
    }
    // A node's further descriptions (#1364): numbered as Element Properties
    // labels them, the second description "Description 2".
    case 'addDescription':
      return t('proposalChangeAddDescription', { node: node(a) });
    case 'setDescriptionText':
      // No diagram shows the text it had, so it is said, as a line's is (#1750).
      if (change.replaced !== null) {
        const replaced = quote(said(change.replaced), textLanguage(change, 0));
        return t(texts[0] ? 'proposalChangeReplaceDescriptionText' : 'proposalChangeRemoveDescriptionText', { node: node(a), n: descriptionNumber(change.texts[1]), replaced });
      }
      // An empty text removes one, also where the one it had is not known.
      return t(texts[0] ? 'proposalChangeSetDescriptionText' : 'proposalChangeRemoveDescriptionTextUnsaid', { node: node(a), n: descriptionNumber(change.texts[1]) });
    case 'removeDescription': {
      const n = descriptionNumber(change.texts[0]);
      if (change.replaced === null) return t('proposalChangeRemoveDescription', { node: node(a), n });
      return t('proposalChangeRemoveDescriptionSaying', { node: node(a), n, replaced: quote(said(change.replaced), textLanguage(change, 0)) });
    }
    case 'removeStatementText': {
      const language = clean(change.texts[0] ?? '');
      return language
        ? t('proposalChangeRemoveStatementText', { node: node(a), language: languageName(language, t('interfaceLanguageTag')) })
        : t('proposalChangeRemoveStatementTextNone', { node: node(a) });
    }
    case 'setMultiplicity':
      // The line's relationship, and the nodes it runs from and to (W55).
      return t(change.multiplicity === 'many' ? 'proposalChangeMultiplicityMany' : change.multiplicity === 'optional' ? 'proposalChangeMultiplicityOptional' : 'proposalChangeMultiplicityNone', {
        from: node(b),
        to: node(c),
      });
    case 'repairJoin':
      return t('proposalChangeRepairJoin', { node: node(a) });
    case 'addTermContext': {
      const name = term(b);
      return name === null ? t('proposalChangeTermContextGeneric', { node: node(a) }) : t('proposalChangeTermContext', { node: node(a), term: name });
    }
    case 'challenge':
      // A line is named by its relationship, then the nodes it runs from and to.
      return c ? t('proposalChangeChallengeLine', { kind, from: node(b), to: node(c) }) : t('proposalChangeChallenge', { kind, node: node(a) });
    case 'addAcp':
      return t('proposalChangeAddAcp', { from: node(b), to: node(c) });
    case 'linkAcp':
      return t('proposalChangeLinkAcp', { claim: node(d), from: node(b), to: node(c) });
    case 'removeAcp':
      return t('proposalChangeRemoveAcp', { claim: node(b) });
    case 'removeLine':
      return t('proposalChangeRemoveLine', { from: node(b), to: node(c) });
    case 'renumber':
      return t('proposalChangeRenumber', { nodes: change.elements.map(node).join(t('listSeparator')) });
    case 'foldStrategy':
      return t('proposalChangeFold', { node: node(a) });
    case 'addTerm':
      // Its categories by name, else by id (#1657).
      return change.elements.length === 0
        ? t('proposalChangeAddTerm')
        : t('proposalChangeAddTermIn', { categories: change.elements.map((each) => term(each) ?? clean(each.id)).join(t('listSeparator')) });
    case 'declareParameter':
      // Its token, then its definition, as the command gives them (W79).
      return t('proposalChangeDeclareParameter', { token: texts[0] ?? '' });
    case 'setTermText':
      return named('proposalChangeSetTerm', 'proposalChangeTermGeneric', a);
    case 'setTermCategories':
      return named('proposalChangeTermCategories', 'proposalChangeTermGeneric', a);
    case 'removeTerm':
      return named('proposalChangeRemoveTerm', 'proposalChangeTermGeneric', a);
    case 'addGlossary':
      return t('proposalChangeAddGlossary');
    case 'setGlossaryName':
      // By the name it has, else its id: the case may have several (W111).
      return t('proposalChangeRenameGlossary', { glossary: term(a) ?? clean(a?.id ?? '') });
    case 'addCategory':
      return t('proposalChangeAddCategory');
    case 'setCategoryName':
      return named('proposalChangeRenameCategory', 'proposalChangeCategoryGeneric', a);
    case 'removeCategory':
      return named('proposalChangeRemoveCategory', 'proposalChangeCategoryGeneric', a);
    case 'addModule':
      return t('proposalChangeAddModule');
    case 'addModuleInside':
      // Inside the module it names, by its module identifier (MX5, MX21 a).
      return t('proposalChangeAddModuleInside', { module: module(a) });
    case 'addContractModule':
      // The modules it relates, by their module identifiers (W71).
      return t('proposalChangeAddContractModule', { modules: change.elements.map(module).join(t('listSeparator')) });
    case 'renameModule':
      // By its module identifier (MX5), which the core gives from the case
      // and the proposals it is built on; else by its id.
      return t('proposalChangeRenameModule', { module: module(a) });
    case 'setCaseName':
      // The case itself (W93): the words quote its new name, in its language.
      return t('proposalChangeRenameCase');
    case 'setPackageDescription':
      // The case as the case, by the core's word (W102); a module or
      // contract module by its module identifier (MX5), else its id, one
      // an earlier change makes included. The words quote the text.
      return change.theCase ? t('proposalChangeDescribeCase') : t('proposalChangeDescribeModule', { module: module(a) });
    case 'removeModule':
      return t('proposalChangeRemoveModule', { module: module(a) });
    case 'usePattern': {
      // The pattern by its name, else its identifier, and its version, as
      // its file says them, quoted: they are the file's words, not these
      // (#884 review); the Goal it is used on, or a new top-level one. A
      // file that names neither: a pattern, unnamed.
      const [name = '', identifier = '', version = ''] = change.texts;
      const called = capped(name, PATTERN_NAME_MOST) || capped(identifier, PATTERN_NAME_MOST);
      if (!called) return a ? t('proposalChangeUsePatternUnnamed', { node: node(a) }) : t('proposalChangeUsePatternUnnamedTop');
      // The identifier, where the file has no name, is in no text's language: the interface's.
      const pattern = patternNamed(quote(called, capped(name, PATTERN_NAME_MOST) ? textLanguage(change, 0) : undefined), capped(version, PATTERN_VERSION_MOST), t);
      return a ? t('proposalChangeUsePattern', { pattern, node: node(a) }) : t('proposalChangeUsePatternTop', { pattern });
    }
    case 'instantiate':
      // The pattern drawn in the case at the node named (T10): its branch
      // becomes a pattern of the case, used where it was.
      return t('proposalChangeInstantiate', { node: node(a) });
    case 'removePattern': {
      // The copy by its pattern's name and version, as the core reads them
      // from the case (W82), quoted as a use's are.
      const [name = '', version = ''] = change.texts;
      const called = capped(name, PATTERN_NAME_MOST);
      const pattern = patternNamed(called ? quote(called, textLanguage(change, 0)) : clean(a?.id ?? ''), capped(version, PATTERN_VERSION_MOST), t);
      return t('proposalChangeRemovePattern', { pattern });
    }
    case 'setEvidenceLocation':
      return t('proposalChangeLocation', { node: node(a) });
    case 'setEvidenceArtifact': {
      // A first one makes the Artifact the evidence then cites (W53): said, as nothing draws it.
      const words = ARTIFACT_WORDS[change.artifactField ?? 'version'];
      return t(change.created.length > 0 ? words.made : words.set, { node: node(a) });
    }
    case 'citeEvidence':
      // The element cited is drawn by nothing: named by its id (W101).
      return t('proposalChangeCite', { node: node(a), element: clean(change.elements[1]?.id ?? '') });
    case 'stopCiting':
      // As a citation: the element is named by its id (W104).
      return t('proposalChangeStopCiting', { node: node(a), element: clean(change.elements[1]?.id ?? '') });
    case 'setCovers': {
      // Nothing draws the report: it is named by its id. What it covers by
      // its name, the file's words, so quoted (W106, #1489).
      const [name = '', version = '', key = ''] = change.texts;
      const called = t('proposalQuoted', { text: quote(capped(name, PATTERN_NAME_MOST), textLanguage(change, 0)) });
      // The key is what a change file names it by, so a wrong one is to be seen.
      const covered = key && key !== name ? t('proposalCoveredKey', { covered: called, key: capped(key, PATTERN_NAME_MOST) }) : called;
      const artifact = clean(a?.id ?? '');
      return version ? t('proposalChangeCovers', { artifact, covered, version: capped(version, PATTERN_VERSION_MOST) }) : t('proposalChangeStopCovering', { artifact, covered });
    }
    case 'removeResource':
      // Nothing draws a resource: it is named by its id.
      return t('proposalChangeRemoveResource', { resource: clean(a?.id ?? '') });
    case 'removeArtifact':
      // Nor an artifact (W103, #1380).
      return t('proposalChangeRemoveArtifact', { artifact: clean(a?.id ?? '') });
    default:
      return t('proposalChangeOther');
  }
}

/** The words of a `setEvidenceArtifact` by the field it sets (W53; the name, #1362): set in the Artifact cited, or in a new one. */
const ARTIFACT_WORDS: Record<ArtifactField, { set: MessageKey; made: MessageKey }> = {
  name: { set: 'proposalChangeArtifactName', made: 'proposalChangeNewArtifactName' },
  version: { set: 'proposalChangeVersion', made: 'proposalChangeNewVersion' },
  date: { set: 'proposalChangeDate', made: 'proposalChangeNewDate' },
  owner: { set: 'proposalChangeOwner', made: 'proposalChangeNewOwner' },
  status: { set: 'proposalChangeStatus', made: 'proposalChangeNewStatus' },
};

/** The most characters of a pattern's name or identifier, and of its version, said in a change's words. */
const PATTERN_NAME_MOST = 80;
const PATTERN_VERSION_MOST = 24;

/** A new pattern's name as its file says it, made safe as every text from a file (#1779), with its language; else its identifier, else `id`, which are no case text. */
export function newPatternName(pattern: NonNullable<ReviewProposal['pattern']>, id: string): Quoted {
  if (pattern.name !== null) return { text: said(pattern.name), language: pattern.nameLanguage };
  return { text: said(pattern.identifier ?? id), language: undefined };
}

/** A new pattern's identifier and version, made safe as its name is (#1779); null where its file has no identifier. */
export function newPatternVersion(pattern: NonNullable<ReviewProposal['pattern']>, t: T): string | null {
  return pattern.identifier ? t('proposalPatternVersion', { identifier: said(pattern.identifier), version: said(pattern.version ?? '') }) : null;
}

/** A pattern named in a change's words: its name quoted, and its version, if any. */
function patternNamed(name: string, version: string, t: T): string {
  const quoted = t('proposalQuoted', { text: name });
  return version ? t('instanceOfVersion', { name: quoted, version }) : quoted;
}

/**
 * What a change quotes in the detail. A use's texts name its pattern, which
 * the words say; it writes its answers, each value asked once and each
 * instance's values, which are quoted. A removal writes nothing. Every
 * other change quotes the words it writes.
 */
function quotesOf(change: ProposalChange, t: T): Quoted[] {
  if (change.command === 'usePattern' || change.command === 'instantiate') {
    // An answer is the interface's words around a token and a value: its language is not one text's.
    return [...change.patternValues, ...change.patternInstances.flat()].map(({ token, value }) => ({
      text: t('proposalPatternAnswer', { token: said(token), value: said(value) }),
      language: undefined,
    }));
  }
  // The tag a case's texts are given is named in the words, and is no text of it (#1195).
  // So are the languages a statement's text is moved between, and what happens to one there (#1307).
  if (change.command === 'removePattern' || change.command === 'tagUntagged' || change.command === 'setStatementLanguage' || change.command === 'removeStatementText') return [];
  // A further description's place is in the words, not quoted (#1364).
  if (change.command === 'removeDescription') return [];
  // What a report covers, and its version, are in the words (W106, #1489).
  if (change.command === 'setCovers') return [];
  if (change.command === 'setDescriptionText') {
    const text = said(change.texts[0] ?? '');
    return text === '' ? [] : [{ text, language: textLanguage(change, 0) }];
  }
  return change.texts.map((text, index) => ({ text: said(text), language: textLanguage(change, index) })).filter(({ text }) => text !== '');
}

/** A piece of a change in words: text, a node the case draws, which the detail makes a link, or a text it quotes, in its language. */
export type WordPart = string | { node: string; label: string } | Quoted;

/**
 * A line of a proposal's detail: the changes it says, by their places among
 * the proposal's, from 1, as everything else that names a change counts them
 * (#1816); the change in words; and the words it writes, quoted, each in its
 * language.
 */
export interface ProposalLine {
  changes: number[];
  parts: WordPart[];
  quotes: ProposalQuote[];
}

/** A text a line quotes; `field` says in words which of a new node's texts it is, where its line quotes its name and its statement (#1779). */
export interface ProposalQuote extends Quoted {
  field?: string;
}

/** Stands for a node in a sentence until it is cut into parts: no translation holds it. */
const MARK = String.fromCharCode(1);

/** Stands for a quoted text in a sentence until it is cut into parts, as `MARK` for a node. */
const QUOTE = String.fromCharCode(2);

/**
 * The texts an add's line quotes, and so takes into it: a node's other
 * texts, a participant description or a multiplicity label, are lines of
 * their own, so nothing is accepted unseen.
 */
function isFolded(field: TextField | null): field is 'identifier' | 'name' | 'statement' {
  return field === 'identifier' || field === 'name' || field === 'statement';
}

/** The texts folded into the line of a node a proposal adds: a name is one text (LG6), a statement one in each language. */
interface AddedTexts {
  identifier?: string;
  name?: Quoted;
  statements: Quoted[];
}

/**
 * What a proposal's adds made: for each add or challenge, the texts later
 * changes set on the node it made, its first id created, until that id is
 * made again, the last of its identifier and name and its statement's last in
 * each language (#1776); and those changes, `folded` into its line, each with the one it is said with. Once a
 * change moves or removes a statement's text of the node, or may give one a
 * language, its next statements are lines of their own, in order, as is one
 * that empties a text of a language not known: what they write over depends
 * on it. An id made again by any change is that change's, and no longer the
 * node's (#1816). The Goal added first under a new Strategy is given by its own add,
 * which takes the Strategy's placeholder (W3), not by the Strategy's. A text
 * set on what else a change created, as what an ACP or a term made, is not
 * among them.
 */
function addedTexts(proposal: ReviewProposal) {
  const setOn = new Map<ProposalChange, AddedTexts>();
  const folded = new Map<ProposalChange, ProposalChange>();
  const nodes = new Map<string, { by: ProposalChange; texts: AddedTexts; open: boolean }>();
  for (const change of proposal.changes) {
    const [made] = change.created;
    change.created.forEach((id) => nodes.delete(id));
    if ((change.command === 'add' || change.command === 'challenge') && made !== undefined) {
      const texts: AddedTexts = { statements: [] };
      setOn.set(change, texts);
      nodes.set(made, { by: change, texts, open: true });
      continue;
    }
    if (change.command === 'tagUntagged') {
      for (const node of nodes.values()) if (node.texts.statements.some(({ language }) => !language)) node.open = false;
    }
    const node = nodes.get(change.elements[0]?.id ?? '');
    if (!node) continue;
    const { texts } = node;
    if (change.command === 'setStatementLanguage' || change.command === 'removeStatementText') node.open = false;
    const [text] = change.texts;
    if (change.command !== 'setText' || !isFolded(change.field) || text === undefined) continue;
    const language = textLanguage(change, 0);
    if (change.field === 'identifier') texts.identifier = text;
    else if (change.field === 'name') texts.name = { text, language };
    else {
      const unknown = language === undefined || texts.statements.some((each) => each.language === undefined);
      if (text === '' && unknown) node.open = false;
      if (!node.open) continue;
      if (language !== undefined) texts.statements = texts.statements.filter((each) => each.language !== language);
      if (text !== '') texts.statements.push({ text, language });
    }
    folded.set(change, node.by);
  }
  return { setOn, folded };
}

/**
 * What each change of a proposal made, by id, in the order of the changes:
 * the node of an add or a challenge with the identifier the proposal gives
 * it. Nodes of one change that later ones name, and that have no identifier,
 * are lettered where they are several, as those of a pattern used (#1816).
 */
function madeBy(proposal: ReviewProposal, setOn: ReadonlyMap<ProposalChange, AddedTexts>, t: T, termName: TermName): Added[] {
  const added: Added = new Map();
  const unnamed = new Map<number | null, Set<Made>>();
  const all = proposal.changes.map((change, index) => {
    // Said once for what its words name, which the elements alone do not tell: some are lines and terms.
    wordsWith(change, t, termName, (element) => {
      const one = element && !element.identifier ? added.get(element.id) : undefined;
      if (one && !one.identifier) unnamed.set(one.change, (unnamed.get(one.change) ?? new Set()).add(one));
      return '';
    });
    const identifier = setOn.get(change)?.identifier;
    const among = change.command === 'usePattern' || change.command === 'instantiate';
    const made: Added = new Map(change.created.map((id, at) => [id, { change: index + 1, among, ...(at === 0 && identifier && { identifier }) }]));
    made.forEach((one, id) => added.set(id, one));
    return made;
  });
  for (const nodes of unnamed.values()) {
    if (nodes.size > 1) [...nodes].forEach((one, at) => (one.node = at + 1));
  }
  return all;
}

/**
 * A proposal's changes as its detail shows them (PP10 as amended): a node it
 * adds and the texts it then sets on it are one line ("Adds a new goal under
 * G2", quoting what it says), as far as `addedTexts` folds them; every other change is a line of its own,
 * quoting the words it writes; each node the case draws is a link.
 */
export function proposalLines(proposal: ReviewProposal, t: T, termName: TermName): ProposalLine[] {
  const { setOn, folded } = addedTexts(proposal);
  const nameOf = withAdded(proposal, termName);
  const made = madeBy(proposal, setOn, t, nameOf);
  const added: Added = new Map();
  // A text set on what else a change created, as what an ACP or a term made, is a line of its own.
  const lines: ProposalLine[] = [];
  const lineOf = new Map<ProposalChange, ProposalLine>();
  proposal.changes.forEach((change, index) => {
    const into = folded.get(change);
    if (into) lineOf.get(into)?.changes.push(index + 1);
    else {
      const links: Array<{ node: string; label: string }> = [];
      const node: NodeWords = (element) => {
        if (element?.identifier) {
          links.push({ node: element.id, label: said(element.identifier) });
          return `${MARK}${links.length - 1}${MARK}`;
        }
        return plainNode(t, added)(element);
      };
      const quoted: Quoted[] = [];
      const quote: QuoteWords = (text, language) => {
        quoted.push({ text, language });
        return `${QUOTE}${quoted.length - 1}${QUOTE}`;
      };
      let words = wordsWith(change, t, nameOf, node, quote);
      let quotes: ProposalQuote[] = quotesOf(change, t);
      const texts = setOn.get(change);
      if (texts) {
        if (texts.identifier) words = `${words} (${said(texts.identifier)})`;
        const name = texts.name?.text ? [texts.name] : [];
        const both = name.length > 0 && texts.statements.length > 0;
        const quoteAs = (field: string) => ({ text, language }: Quoted) => ({ text: said(text), language, ...(both && { field }) });
        // Its statements in several languages, each with its own.
        const statement = ({ language }: Quoted) =>
          texts.statements.length > 1 && language
            ? t('proposalTextOf', { field: t('awayStatement'), language: languageName(clean(language), t('interfaceLanguageTag')) })
            : t('awayStatement');
        quotes = [...name.map(quoteAs(t('awayName'))), ...texts.statements.map((each) => quoteAs(statement(each))(each))];
      }
      const line = { changes: [index + 1], parts: cut(words, links, quoted), quotes };
      lines.push(line);
      lineOf.set(change, line);
    }
    made[index]?.forEach((one, id) => added.set(id, one));
  });
  return lines;
}

/** How a line's number is shown: "1–3, 5", or "1 to 3, 5" `said`; and whether it is of several runs of changes (#1816). */
export function changeNumbers({ changes }: ProposalLine, t: T): { shown: string; said: string; apart: boolean } {
  const runs: Array<[number, number]> = [];
  for (const number of changes) {
    const run = runs.at(-1);
    if (run && run[1] === number - 1) run[1] = number;
    else runs.push([number, number]);
  }
  const list = (range: (from: number, to: number) => string) => runs.map(([from, to]) => (from === to ? `${from}` : range(from, to))).join(t('listSeparator'));
  return {
    shown: list((from, to) => `${from}\u2013${to}`),
    said: list((from, to) => t('proposalChangeRange', { from, to })),
    apart: runs.length > 1,
  };
}

/** `words` cut at its marks into text, the links they stand for, and the texts they quote. */
function cut(words: string, links: ReadonlyArray<{ node: string; label: string }>, quoted: readonly Quoted[] = []): WordPart[] {
  return words
    .split(MARK)
    .flatMap((piece, index): WordPart[] =>
      index % 2 === 1
        ? [links[Number(piece)] ?? piece]
        : piece.split(QUOTE).map((part, at) => (at % 2 === 1 ? (quoted[Number(part)] ?? part) : part)),
    )
    .filter((piece) => piece !== '');
}

/** Every change of a proposal in words, in order, each knowing what the ones before it created, by their places. */
export function proposalWords(proposal: ReviewProposal, t: T, termName: TermName): string[] {
  // A node an earlier change added is named by the identifier the proposal gives it, as in its detail.
  const { setOn } = addedTexts(proposal);
  const nameOf = withAdded(proposal, termName);
  const made = madeBy(proposal, setOn, t, nameOf);
  const added: Added = new Map();
  return proposal.changes.map((change, index) => {
    const words = wordsWith(change, t, nameOf, plainNode(t, added));
    made[index]?.forEach((one, id) => added.set(id, one));
    return words;
  });
}

/**
 * A proposal's first change in words and how many more: its row in the Review tab and Element Properties, each
 * text of the case it quotes in its own language (#1190).
 */
export function proposalSummary(proposal: ReviewProposal, t: T, termName: TermName): ReactNode {
  const quoted: Quoted[] = [];
  const quote: QuoteWords = (text, language) => {
    quoted.push({ text, language });
    return slot(quoted.length - 1);
  };
  return quoting(summaryWith(proposal, t, termName, quote), quoted);
}

function summaryWith(proposal: ReviewProposal, t: T, termName: TermName, quote: QuoteWords): string {
  // A new pattern an agent proposed (TP18 b), by its name as its file says it, else by its identifier, which is no case text.
  if (proposal.pattern) {
    const { text, language } = newPatternName(proposal.pattern, proposal.id);
    return t('proposalSummaryPattern', { name: proposal.pattern.name !== null ? quote(text, language) : text });
  }
  const [first] = proposal.changes;
  if (!first) return t('proposalSummaryEmpty');
  const words = wordsWith(first, t, termName, plainNode(t, new Map()), quote);
  const more = proposal.changes.length - 1;
  return more === 0 ? t('proposalSummary', { first: words }) : t('proposalSummaryMore', { first: words, more });
}

/** Which findings `proposal` answers, as a tag says it: `for finding F1`, `for findings F1, F2` (#1929); null for none. */
export function answersTag(answers: readonly string[], t: T): string | null {
  const [first] = answers;
  if (first === undefined) return null;
  return answers.length === 1 ? t('proposalAnswersTag', { finding: first }) : t('proposalAnswersTagMany', { findings: answers.join(t('listSeparator')) });
}

/**
 * The open proposals that touch the node `node` (PP9): a change names it,
 * or it answers one of the node's findings.
 */
export function touching(proposals: readonly ReviewProposal[], findings: readonly ReviewFinding[], node: string): ReviewProposal[] {
  const onNode = new Set(findings.filter((finding) => finding.node.id === node).map((finding) => finding.id));
  return proposals.filter(
    (proposal) =>
      proposal.status.status === 'open' &&
      (proposal.changes.some((change) => change.elements.some((element) => element.id === node)) || proposal.answers.some((id) => onNode.has(id))),
  );
}

/** A proposal accepted, with who accepted it and when. */
export type AcceptedProposal = ReviewProposal & { status: Extract<ReviewProposal['status'], { status: 'accepted' }> };

/**
 * The accepted proposals that changed the node `node` (#1947): a change
 * names it, as {@link touching} says, or made it; the newest accept first.
 * Not one whose accept was undone, which changed nothing that is there now.
 */
export function acceptedOn(proposals: readonly ReviewProposal[], node: string): AcceptedProposal[] {
  return proposals
    .filter((proposal): proposal is AcceptedProposal => proposal.status.status === 'accepted' && !proposal.reopens)
    .filter((proposal) => proposal.changes.some((change) => change.created.includes(node) || change.elements.some((element) => element.id === node)))
    .sort((a, b) => b.status.at - a.status.at);
}

/** Who accepted a proposal and when; when alone where no name was recorded. */
export const acceptedWords = (status: AcceptedProposal['status'], t: T, language: Language): string =>
  t(status.by ? 'proposalAcceptedBy' : 'proposalAcceptedAnonymous', { reviewer: status.by ?? '', time: new Date(status.at).toLocaleString(language) });

/** Why a stale proposal is stale, in a tag: a linked file it was made with read otherwise (SF6), or the case edited since. */
export const staleTag = (proposal: Pick<ReviewProposal, 'held'>): 'proposalLinkedTag' | 'proposalUnnamedTag' | 'proposalStaleTag' =>
  proposal.held?.code === 'AF-REVIEW-044' ? 'proposalLinkedTag' : proposal.held?.code === 'AF-REVIEW-077' ? 'proposalUnnamedTag' : 'proposalStaleTag';

/**
 * Why proposal `id` cannot be checked against the case now because the one
 * it is built on, `after`, is rejected, removed or stale (AF-REVIEW-033,
 * AU4), said of `after` as it is in `proposals`: rejected or removed, it
 * cannot be made on it again. Stale because a proposal further up its chain
 * is rejected or removed, that one is named, as checking `after` would be
 * refused too; stale otherwise, `after` is checked first, and `id` with it.
 */
export function afterGoneWords(id: string, after: string, proposals: readonly ReviewProposal[], t: T): string {
  const find = (of: string) => proposals.find((each) => each.id === of);
  const built = find(after);
  if (!built) return t('reviewRefusedAfterRemoved', { id, after });
  if (built.status.status === 'rejected') return t('reviewRefusedAfterRejected', { id, after });
  if (built.status.status !== 'open' || built.state !== 'stale') return t('reviewRefusedAfter', { id, after });
  // Up the chain, never more steps than there are proposals.
  let at = built;
  for (let step = 0; step < proposals.length && at.after !== null; step += 1) {
    const root = at.after;
    const above = find(root);
    if (!above) return t('reviewRefusedAfterOnRemoved', { id, after, root });
    if (above.status.status === 'rejected') return t('reviewRefusedAfterOnRejected', { id, after, root });
    if (above.status.status !== 'open') break;
    at = above;
  }
  return t('reviewRefusedAfterStale', { id, after });
}

/**
 * Why the case's last change left a proposal stale (AU2), in words, or null
 * while it holds no reason (current, decided, or stale from a recovery copy).
 * A node is named by its identifier, a term or category by its name in the
 * glossary shown, and any other element as "an element".
 */
export function proposalHeldWords(proposal: ReviewProposal, t: T, termName: TermName): string | null {
  const held = proposal.held;
  if (!held) return null;
  const said = (id: string, identifier: string | undefined) => {
    const named = termName(id);
    return identifier ?? (typeof named === 'object' && named !== null ? named.name : named) ?? t('proposalHeldElement');
  };
  // The proposal's id comes first.
  const [, first, second, third] = held.arguments;
  switch (held.code) {
    case 'AF-REVIEW-030':
      return first ? t('proposalHeldConflict', { node: said(first, second) }) : null;
    case 'AF-REVIEW-031':
      if (!first) return null;
      return second ? t('proposalHeldReaches', { place: first, node: said(second, third) }) : t('proposalHeldDiffers', { place: first });
    case 'AF-REVIEW-014':
      return first ? t('proposalHeldNotMade', { place: first }) : null;
    case 'AF-REVIEW-017':
      return t('proposalHeldEmpty');
    case 'AF-REVIEW-033':
      return first ? t('proposalHeldAfter', { id: first }) : null;
    case 'AF-REVIEW-034':
      return first ? t('proposalHeldAfterEdited', { id: first }) : null;
    case 'AF-REVIEW-044':
      return first ? t('proposalHeldLinked', { file: first }) : null;
    case 'AF-REVIEW-077':
      return first ? t('proposalHeldUnnamed', { file: first }) : null;
    default:
      return null;
  }
}

/**
 * The nodes a proposal added that have another identifier now than when it
 * was proposed (AU3), each as "G6 is now G7"; the parts of a node, which have
 * no identifier, are not said.
 */
export function proposalRenamedWords(proposal: ReviewProposal, t: T): string[] {
  return proposal.renamed
    .filter((pair) => pair.wasIdentifier && pair.isIdentifier && pair.wasIdentifier !== pair.isIdentifier)
    .map((pair) => t('proposalRenamed', { was: pair.wasIdentifier ?? '', is: pair.isIdentifier ?? '' }));
}
