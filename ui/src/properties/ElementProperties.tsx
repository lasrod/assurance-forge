// The Element Properties panel: what the selected node or connection is, read
// from the core (`element(id)`, `relationship(id)`). An element's identifier,
// name and description are edited here; each change is a command of the core.
// The terms its description uses are listed, each opening the term in the
// Glossary (L6): the keyboard's way to them, where the canvas underlines them.
// Each can be added as a Context of the element (L7), or shows the Context it
// is already. A Solution's locations are given, changed and cleared here
// (EV10 of the evidence plan; W45, W46). The support marks of a Goal or a Strategy are one
// choice, and a node's public mark a checkbox (UT7, UT8 of the UI text
// plan); an away element reads as a citation of the element it repeats (R3).
// A node of a pattern's copy in the case reads as the pattern has it, read
// only (TP14): nothing there edits, files, proposes or asks for a review.

import { Fragment, useEffect, useId, useLayoutEffect, useMemo, useRef, useState, type FocusEvent, type KeyboardEvent, type RefObject, type ReactNode } from 'react';
import type { ArtifactField, Declaration, DiagramEdge, EdgeKind, EditLanguages, ElementDetails, ElementInstance, EvidenceRow, GlossaryTerm, Guidelines, LangText, ModuleLine, ModuleLineEnd, ModuleRelation, NodeKind, Problem, RelationshipDetails, RelationshipEnd, ReviewAssessment, ReviewFinding, ReviewMark, ReviewProposal, GuidelinePackage, TextField } from '../core/Core';
import { NotJudged, notJudgedIn, passStanding, standingText, usePassCommands, type PassStanding } from '../review/assessments';
import { edgeKey } from '../canvas/draw';
import { citesCell } from '../panels/EvidencePanel';
import { IN_NO_LANGUAGE, caseText, langOf, shownLanguage } from '../shared/caseText';
import { AddressLinks } from '../shared/AddressLinks';
import { distinctAddresses } from '../shared/AddressText';
import { AgentIcon, Button, Checkbox, Consequence, FieldCommand, FieldLabelRow, FieldMenu, HelpTip, MenuItem, MenuSection, Popover, PropertyGrid, PropertyRow, ReferenceLink, Section, SegmentedControl, LinkBroken, languageName } from '../design';
import type { AddressOpener } from '../shared/openAddress';
import { citerNames, heldLineName, publicOffered, reasonPhrase, refusalText } from '../diagram/addMenu';
import { promotionOf, promotionSaid, promotionText, publicAfter, withReferences } from '../modules/moduleSharing';
import type { Promotion } from '../document/documentState';
import { definitionOf } from '../panels/terms';
import { codeList, codePieces } from '../shared/codeList';
import { isMessageKey, type Language, type MessageKey } from '../i18n/messages';
import { roleText } from '../panels/GuidelinesPanel';
import { acceptedWords, proposalSummary, staleTag, type AcceptedProposal, type TermName } from '../review/proposalWords';
import { findingSummary } from '../shared/findingSummary';
import { findingMarkParts, findingTagParts } from '../review/ReviewPanel';
import { wordCandidate } from '../i18n/candidates';
import { findingOpen } from '../review/challenges';
import { TextProperty } from './TextProperty';
import { CoversFields, type OnCovers } from './Covers';
import { LabelledRow } from './LabelledRow';
import { NameInLanguages, TextInLanguages } from './LanguageFields';
import { LanguageSwitch } from '../languages/LanguageSwitch';
import { LanguageViewContext, type LanguageView } from '../languages/languageView';
import { FurtherDescriptions, type FurtherDescriptionEdits } from './FurtherDescriptions';
import { PackageProperties, type PackageShown } from './PackageProperties';
import type { LanguageAction, LanguageSource } from '../languages/languages';
import { LANGUAGES_UNKNOWN, languagesUnknown, textFields } from '../languages/languages';
import { FIELDS_OF, textNamed } from './keptDraft';
import type { TextAnswer, TextOutcome } from './textDraft';
import { applyShortcut } from '../shell/shortcuts';
import { choiceLabelShown, labelShown } from '../patterns/patternEditor';
import { useFreshness } from '../shell/checking';

/**
 * Sets a text of the element `id`, of kind `about`, and answers what the
 * core made of it. `marks`, the element's identifier, when the text also
 * marks it uninstantiated: a solid ball's label on an element not yet
 * marked (PT6), which the status says. `language`, one of the case's two
 * (LG2, LG7), which a name takes (LG6); `onMade` hears the revision an
 * applied edit made, for its Undo; `onRefused`, the code of a refusal as it
 * comes, or null where the core did not answer (#1812), answering whether
 * the field says it (#1300): if not, the status line does.
 */
export type OnText = (
  id: string,
  field: TextField,
  text: string,
  /** The node's kind, which a refusal names; null for a line's description. */
  about: NodeKind | null,
  marks?: string,
  language?: string,
  onMade?: (revision: number) => void,
  onRefused?: (code: string | null) => boolean,
) => Promise<TextOutcome>;

/** What the core made of a mark: applied, at the revision it made; or not. */
export interface MarkOutcome {
  outcome: TextOutcome;
  /** The revision the mark made, when it was applied. */
  revision: number | null;
}

/**
 * Marks the Goal or Strategy `id` undeveloped, or clears the mark, as asked at
 * `revision`, and answers what the core made of it. `atControl`: what it
 * replaced is said at the control too, so the status line, which shows it,
 * leaves saying it to the popup (#990).
 */
export type OnUndeveloped = (id: string, undeveloped: boolean, revision: number, identifier: string, wasContract?: boolean, atControl?: boolean) => Promise<MarkOutcome>;

/** Marks the Goal `id` to be supported by contract, or clears the mark (W70), as asked at `revision`; `wasUndeveloped`, the mark it replaces; `atControl`, as `OnUndeveloped`'s. */
export type OnContract = (id: string, contract: boolean, revision: number, identifier: string, wasUndeveloped: boolean, atControl?: boolean) => Promise<MarkOutcome>;

/**
 * Makes the node `id` public, or clears the mark (W67), as asked at
 * `revision`: `module`, the module that then shares only its public
 * elements, or all of them again (MX16); `cited`, the away elements that
 * narrowing reports, named; `atControl`, as `OnUndeveloped`'s.
 */
export type OnPublic = (id: string, isPublic: boolean, revision: number, identifier: string, about: NodeKind, module?: string, cited?: string, atControl?: boolean, into?: PublicInto, references?: string) => Promise<MarkOutcome>;

/** The module, of a node's `publicIn`, its mark is set in, and what that changes (W107). */
export interface PublicInto {
  module: string;
  promotion: Promotion;
}

/** Takes back the edit that made `revision`, if it is still the last one once the edits on their way are answered. */
export type OnUndo = (revision: number) => unknown;

/** How the marks Element Properties sets are set, and what decides where they are offered. */
export interface MarksShown {
  onUndeveloped: OnUndeveloped;
  onContract: OnContract;
  onPublic: OnPublic;
  /** The case's argument packages: with one, no other module could cite a node, so none is made public (MX16). */
  modules: number;
}

/**
 * What an edit made from a control changed besides what was clicked, said
 * at that control (UT3) until the next change: by the edit that made `made`,
 * on the element `id`.
 */
export interface Said {
  at: 'support' | 'public';
  id: string;
  made: number;
  text: MessageKey;
  values: Record<string, string>;
  /** After `text`: the module references it gives other goals, named (V16, #1771). */
  references?: string;
  /** In place of `text`: its public mark set in one module of several (W107). */
  promotion?: { identifier: string; isPublic: boolean; promotion: Promotion };
}

/**
 * Whether what an edit changed is still said beside its control, over the
 * details of `id` at `revision`: once they are of the revision it made, and
 * until the next change.
 */
export function consequenceShown(said: Pick<Said, 'id' | 'made'>, id: string, revision: number): boolean {
  return said.id === id && said.made === revision;
}

/** A mark a control asked for, of the element `id` at the revision `revision`. */
export interface Marking<V> {
  id: string;
  revision: number;
  value: V;
  /** The revision the mark made, once the core has applied it; null until it answers. */
  made: number | null;
}

/**
 * Whether a control still shows the mark it asked for, over the details of
 * `id` at `revision`: until the core answers, and once applied, until the
 * details are of the revision the mark made. Details of a revision before
 * it, as of a text left by the same click, which is applied first, may come
 * after the answer and still show the mark as it was.
 */
export function markingShown(marking: Marking<unknown>, id: string, revision: number): boolean {
  if (marking.id !== id) return false;
  return marking.made === null || (revision >= marking.revision && revision < marking.made);
}

/** A Goal's or a Strategy's support mark (UT7): none, undeveloped, or, a Goal's only, to be supported by contract. GSN makes the two marks exclusive (Table 1:4-1). */
export type Support = 'none' | 'undeveloped' | 'contract';

export function supportOf(details: Pick<ElementDetails, 'undeveloped' | 'supportedByContract'>): Support {
  if (details.supportedByContract) return 'contract';
  return details.undeveloped ? 'undeveloped' : 'none';
}

type SupportDetails = Pick<
  ElementDetails,
  'kind' | 'acpDescription' | 'away' | 'supported' | 'undeveloped' | 'undevelopedRefusal' | 'supportedByContract' | 'supportedByContractRefusal'
>;

/**
 * Whether the Support choice is shown (UT7, R1): on a Strategy, or a Goal of the module,
 * not an away one, whose declaration is free for a mark (not AF-EDIT-021),
 * and that has no support of its own; on a supported one only while a mark
 * is out of date (EP3), so it can be cleared.
 */
export function supportShown(details: SupportDetails): boolean {
  if ((details.kind !== 'goal' && details.kind !== 'strategy') || details.acpDescription || details.away !== null) return false;
  if (details.undevelopedRefusal === 'AF-EDIT-021') return false;
  return !details.supported || details.undeveloped || details.supportedByContract;
}

/** Whether the mark is out of date: it is supported (AF-GSN-010, AF-GSN-020). */
export function supportStale(details: Pick<ElementDetails, 'supported' | 'undeveloped' | 'supportedByContract'>): boolean {
  return details.supported && (details.undeveloped || details.supportedByContract);
}

/**
 * What the toggletip on the Support legend says (UT2): what the marks mean;
 * or, where a mark is out of date, a warning that it is (whose problem's
 * repair, or None, clears it).
 */
export function supportTip(stale: boolean, strategy = false): { tone: 'info' | 'warning'; label: MessageKey; text: MessageKey } {
  if (stale) return { tone: 'warning', label: 'supportWarningLabel', text: 'undevelopedStale' };
  return { tone: 'info', label: 'supportAbout', text: strategy ? 'supportTipStrategy' : 'supportTip' };
}

/**
 * Why Undeveloped cannot be chosen, or cleared (UT4): a supported element is not
 * undeveloped (AF-EDIT-022); a contract module's goal is not marked there
 * (AF-EDIT-079).
 */
export function undevelopedReason(refusal: string, t: T): string {
  if (refusal === 'AF-EDIT-022') return t('undevelopedSupported');
  if (refusal === 'AF-EDIT-079') return t('supportContractInContract');
  return isMessageKey(refusal) ? t(refusal) : refusal;
}

/**
 * Why By contract cannot be chosen (UT4): the Goal is supported
 * (AF-EDIT-077), a counter goal (AF-EDIT-078), or in a contract module,
 * where GSN does not use the mark (AF-EDIT-082).
 */
export function contractReason(refusal: string, t: T): string {
  if (refusal === 'AF-EDIT-077') return t('supportContractSupported');
  if (refusal === 'AF-EDIT-078') return t('supportContractCounter');
  if (refusal === 'AF-EDIT-082') return t('supportContractInContract');
  return isMessageKey(refusal) ? t(refusal) : refusal;
}

/**
 * Why each Support option cannot be chosen, or undefined where it can: a
 * mark is refused as the core refuses it, cleared (None) included: an
 * undeveloped mark in a contract module is neither set nor cleared there.
 */
export function supportReasons(details: SupportDetails, t: T): Record<Support, string | undefined> {
  return {
    none: details.undeveloped && details.undevelopedRefusal !== null ? undevelopedReason(details.undevelopedRefusal, t) : undefined,
    undeveloped: !details.undeveloped && details.undevelopedRefusal !== null ? undevelopedReason(details.undevelopedRefusal, t) : undefined,
    contract: !details.supportedByContract && details.supportedByContractRefusal !== null ? contractReason(details.supportedByContractRefusal, t) : undefined,
  };
}

/**
 * Whether the details shown are of an element no longer selected: another
 * node or line was selected, and its details are still being read, behind a
 * long check in the core (#737). Until they come, nothing in the panel is
 * acted on: what is typed or clicked there would change the element shown,
 * not the one the user has just chosen.
 */
export function behindSelection(details: Details, selected: string | null): boolean {
  if (details.type === 'element') return details.element.id !== selected;
  if (details.type === 'none') return details.selected !== selected;
  const { relationship, from, to } = details.edge;
  return relationship !== undefined && edgeKey({ relationship, from, to }) !== selected;
}

/** Shows the diagram of the argument package `pkg` with the element `cites` selected (MX14). */
export type OnOpenAway = (cites: string, pkg: string) => void;
/** Shows the diagram of the argument package `pkg`: a module reference's "Open module". */
export type OnOpenModule = (pkg: string) => void;

/**
 * The case's second language in Element Properties (#1322): a choice made in
 * File ▸ Second language… said at the new field, with Undo. Absent where
 * nothing is edited.
 */
export interface SecondShown {
  /** The language just chosen, said at its field until dismissed; `at` tells one choice from the next. */
  chosen: { language: string; at: number } | null;
  onUndo: () => void;
  onDismiss: () => void;
}

/**
 * A statement's language menu's action on the node `id` (#1307): the text
 * moved, swapped, made another's or removed. Answers the revision it made,
 * or null.
 */
export type OnStatementLanguage = (id: string, about: NodeKind, source: LanguageSource, action: LanguageAction, shownNow: string | undefined) => Promise<number | null>;

/** The test id of the statement's field in the second language, where the focus goes once one is chosen (#1322). */
export const SECOND_FIELD = 'element-statement-second';
/** The statement's first field, its only one while the case has no second language. */
export const FIRST_FIELD = 'element-statement';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/**
 * What is selected: a node of the diagram, or one of its lines with the SACM
 * relationship the line is drawn for, or a line of the architecture view,
 * which sums up what runs between two modules (#1684); `none` when the core
 * has nothing to say of it, or, `failed`, could not be asked.
 */
export type Details =
  | { type: 'element'; element: ElementDetails; revision: number }
  | {
      type: 'relationship';
      relationship: RelationshipDetails;
      edge: Pick<DiagramEdge, 'from' | 'to' | 'toRelationship'> & Partial<Pick<DiagramEdge, 'multiplicity' | 'relationship'>>;
      /** With a solid ball on the line, the element below it, which holds the ball's label (W56, #1579). */
      below?: ElementDetails | null;
      /** The revision the details are of, which Clear declaration is asked at (W89). */
      revision?: number;
    }
  | { type: 'moduleLine'; line: ModuleLine; edge: Pick<DiagramEdge, 'relationship' | 'from' | 'to'> }
  | { type: 'none'; selected: string; failed?: boolean };

/**
 * Clears the declaration of the relationship `relationship` (W89, #940), as
 * its details at `revision` show it: `line` names it in the status, and
 * `anchor`, the node its lines leave, is kept in place.
 */
export type OnClearDeclaration = (
  relationship: string,
  revision: number,
  line: { from: string; to: string[]; declaration: Declaration },
  anchor: string | null,
) => void;

const DECLARATIONS: Record<Declaration, MessageKey> = {
  asserted: 'declarationAsserted',
  needsSupport: 'declarationNeedsSupport',
  assumed: 'declarationAssumed',
  axiomatic: 'declarationAxiomatic',
  defeated: 'declarationDefeated',
  asCited: 'declarationAsCited',
};

/** A declaration in words (#940): never its SACM literal. */
export function declarationWords(declaration: Declaration, t: T): string {
  return t(DECLARATIONS[declaration]);
}

const KINDS: Record<NodeKind, MessageKey> = {
  goal: 'kindGoal',
  strategy: 'kindStrategy',
  solution: 'kindSolution',
  context: 'kindContext',
  assumption: 'kindAssumption',
  justification: 'kindJustification',
  moduleReference: 'kindModuleReference',
  contractReference: 'kindContractReference',
  choice: 'kindChoice',
  neutral: 'kindNeutral',
  module: 'kindModule',
  contract: 'kindContract',
};

const RELATIONSHIPS: Record<EdgeKind, MessageKey> = {
  supportedBy: 'relSupportedBy',
  inContextOf: 'relInContextOf',
  challenge: 'relChallenge',
  neutral: 'relNeutral',
};

const MODULE_RELATIONS: Record<ModuleRelation, MessageKey> = {
  supportedBy: 'relSupportedBy',
  inContextOf: 'relInContextOf',
  composite: 'relSupportedByAndInContextOf',
};

/** A11: what a node of a confidence argument is, such as "Confidence argument for ACP1, ACP2[Confidence]". */
export function confidenceFor(labels: readonly string[], t: T): string {
  return t('confidenceFor', { acps: labels.join(t('listSeparator')) });
}

/**
 * The kind by what the node is in the argument (#2018): an away element's,
 * which has a symbol of its own (GSN v3 Table 1:4-1), or a counter goal or
 * counter evidence, a Goal or Solution a challenge leaves (§1:6.2).
 */
function kindWords({ kind, away, counter }: Pick<ElementDetails, 'kind' | 'away' | 'counter'>, t: T): string {
  if (away) return t('connectAway', { kind: t(KINDS[kind]) });
  if (counter && kind === 'goal') return t('counterGoalItem');
  if (counter && kind === 'solution') return t('counterEvidenceItem');
  return t(KINDS[kind]);
}

/** The GSN kind in words, and whether it is undeveloped or to be supported by contract (R29, MX18). */
export function kindLabel(details: Pick<ElementDetails, 'kind' | 'undeveloped' | 'supportedByContract' | 'acpDescription' | 'away' | 'counter'>, t: T): string {
  // A confidence Claim an ACP shows: not a node of the argument.
  if (details.acpDescription) return t('acpDescription');
  const kind = kindWords(details, t);
  if (details.supportedByContract) return t('kindSupportedByContract', { kind });
  return details.undeveloped ? t('kindUndeveloped', { kind }) : kind;
}

/** An end as the diagram names it: a node's GSN identifier, or the relationship's id. */
export function endLabel(end: RelationshipEnd, t: T): string {
  if (end.identifier !== null) return end.identifier;
  return end.relationship ? t('endRelationship', { id: end.id }) : end.id;
}

/**
 * The ends of one line, as the diagram names them. The line's ends are among
 * its relationship's: its target, its sources and its Strategy.
 */
export function lineEnds(details: Extract<Details, { type: 'relationship' }>, t: T): { from: string; to: string } {
  const { relationship, edge } = details;
  const known = [relationship.target, ...relationship.otherTargets, relationship.reasoning, ...relationship.sources];
  const label = (id: string, isRelationship: boolean) => {
    const end = known.find((candidate) => candidate?.id === id);
    if (end) return endLabel(end, t);
    return isRelationship ? t('endRelationship', { id }) : id;
  };
  return { from: label(edge.from, false), to: label(edge.to, edge.toRelationship) };
}

/** The terms an element's statement uses, or null when the case has none at all. */
export interface TermsShown {
  terms: GlossaryTerm[] | null;
  /** Shows the term in the Glossary tab, its row focused. */
  onOpen: (term: string) => void;
  /** Adds the term as context of the element shown; answers what the core made of it. */
  onAdd: (term: string) => Promise<TextOutcome>;
  /** Selects the node, a term's context, and brings it into view. */
  onShowContext: (id: string) => void;
}

/**
 * The terms the statement uses (L6), each once in the order it first uses
 * them: the term as it is written, as a link to it in the Glossary; its name
 * when that differs; its whole definition; and the Context it is of the
 * element, or Add as Context (L7). A leaf takes no context, so it offers
 * none; where a Context cannot go for another reason, the button is
 * unavailable and says why (UT4). Not shown when the statement uses none.
 */
function TermsSection({
  terms,
  onOpen,
  onAdd,
  onShowContext,
  details,
  behind,
  t,
}: TermsShown & { terms: GlossaryTerm[]; details: ElementDetails; behind: boolean; t: T }) {
  const list = useRef<HTMLDListElement>(null);
  const ids = useId();
  // The term just added, and the node it was added to: its Context's link
  // takes the focus from the button it replaces, so the keyboard is not left
  // on nothing. Another node shown meanwhile is not that node.
  const [added, setAdded] = useState<{ node: string; term: string } | null>(null);
  const contextOf = (term: string) => details.termContexts.find((context) => context.term === term);
  const addedContext = added === null || added.node !== details.id ? undefined : contextOf(added.term);
  useEffect(() => {
    if (added && added.node !== details.id) setAdded(null);
  }, [added, details.id]);
  useEffect(() => {
    if (!addedContext) return;
    list.current?.querySelector<HTMLElement>(`[data-term="${CSS.escape(addedContext.term)}"] [data-testid="term-context"]`)?.focus();
    setAdded(null);
  }, [addedContext]);
  const refusal = details.termContextRefusal;
  // Not on a leaf, nor on a node of a pattern's copy, read only (TP14).
  const offered = !details.acpDescription && refusal !== 'AF-EDIT-001' && !details.editRefusal;
  const add = (term: GlossaryTerm) => {
    const node = details.id;
    void onAdd(term.id).then((outcome) => {
      if (outcome === 'applied') setAdded({ node, term: term.id });
    });
  };
  return (
    <Section title={t('sectionTerms')}>
      <span id={`${ids}-show`} hidden>
        {t('termShowInGlossary')}
      </span>
      <dl className="af-terms" data-testid="element-terms" ref={list}>
        {terms.map((term, at) => {
          const termId = `${ids}-term-${at}`;
          const name = term.name && term.name !== term.value ? term.name : null;
          const definition = definitionOf(term);
          const context = contextOf(term.id);
          return (
            <div className="af-term" key={term.id} data-term={term.id}>
              <dt>
                {/*
                 * A term's text is in no language (LG7); its name and definition in theirs (#1190). It is the
                 * link's name and describes what the row's other control does, whose name leaves it out: an
                 * accessible name holds no language of its own.
                 */}
                <ReferenceLink aria-describedby={`${ids}-show`} onClick={() => onOpen(term.id)}>
                  <span id={termId}>{caseText(term.value, IN_NO_LANGUAGE)}</span>
                </ReferenceLink>
                {name && (
                  <span className="datum-meta" lang={langOf(term.nameLanguage)}>
                    {name}
                  </span>
                )}
              </dt>
              <dd className="af-term-definition" data-none={definition ? undefined : ''} lang={definition ? langOf(shownLanguage(term.definitionTexts)) : undefined}>
                {definition ?? t('termNoDefinition')}
              </dd>
              {context ? (
                <dd className="af-term-context">
                  <ReferenceLink
                    mono
                    aria-describedby={termId}
                    onClick={() => onShowContext(context.context)}
                    data-testid="term-context"
                  >
                    {t('termIsContext', { identifier: context.identifier })}
                  </ReferenceLink>
                </dd>
              ) : (
                offered && (
                  <dd className="af-term-context">
                    <Button
                      variant="ghost"
                      unavailable={refusal !== null}
                      reason={refusal !== null ? refusalText(refusal, details.kind, t) : undefined}
                      aria-describedby={termId}
                      onClick={() => {
                        if (refusal === null && !behind) add(term);
                      }}
                      data-testid="term-add-context"
                    >
                      {t('termAddAsContext')}
                    </Button>
                  </dd>
                )
              )}
            </div>
          );
        })}
      </dl>
    </Section>
  );
}

/** The selected Solution's row of the evidence register, and how its location is set. */
export interface EvidenceShown {
  /** Null when the element selected is no Solution. */
  row: EvidenceRow | null;
  /** Every row of the register: which others cite a Resource (EV8). */
  rows: readonly EvidenceRow[];
  /** The register's revision: a field follows a newer register even when its text is the same (RS5). */
  revision: number | null;
  /**
   * Sets the location in the Resource `resource`, or in a new one; answers
   * what the core made of it. `shared`, when other evidence cites the
   * Resource too: every evidence whose location it is, said with the change (EV8).
   */
  onLocation: (evidence: string, resource: string | null, text: string, shared?: string[], language?: string, onMade?: OnMade) => Promise<TextOutcome>;
  /**
   * Sets the name, the version or the date of the Artifact `artifact`, or of
   * a new one (W53), as `onLocation` the location: a name in `language`
   * (LG6), `onMade` hearing the revision it made, for Undo.
   */
  onArtifact: (evidence: string, artifact: string | null, field: ArtifactField, text: string, shared?: string[], language?: string, onMade?: OnMade) => Promise<TextOutcome>;
  /** Opens a web address a location holds (#1038, CS7). */
  opener: AddressOpener;
  /** Opens Cite existing evidence… for the Solution `evidence` (W101, #1380); none where nothing is edited. */
  onCite?: (evidence: string) => void;
  /** Selects the evidence `id` another citer is, from "Shared with" (#1380). */
  onShowEvidence?: (id: string) => void;
  /**
   * The evidence `evidence` stops citing the Artifact or Resource `element`,
   * which stays in the file (W104, #1380); `said` what the status says of
   * it. None where nothing is edited.
   */
  onStopCiting?: (evidence: string, element: string, said: StopCitingSaid) => Promise<{ outcome: TextOutcome; code: string | null; publish: (() => void) | null }>;
  /** Records what a report covers, at another version or no longer (W106, #1489). None where nothing is edited. */
  onCovers?: (evidence: string, ...change: Parameters<OnCovers>) => ReturnType<OnCovers>;
  /** Opens "Add covered item…" for the report `artifact` the evidence cites. */
  onAddCovered?: (evidence: string, artifact: string) => void;
}

/** What the status says of a citation stopped (W104): who cites it still, and how it is named. */
export interface StopCitingSaid {
  kind: 'evidenceUncited';
  identifier: string;
  resource: boolean;
  name: string;
  language?: string | null;
  still: readonly string[];
}

/**
 * How a cited element is named on its Stop citing button and in the status
 * (W104), as Cite existing evidence… names it: its name, in its language,
 * else a Resource's location, else its id.
 */
export function citedName(row: EvidenceRow, element: string, resource: boolean): { text: string; language: string | null | undefined } {
  if (resource) {
    const cited = row.cites.find((each) => each.id === element);
    const name = cited?.name?.trim();
    if (name) return { text: name, language: cited?.nameLanguage };
    const location = row.locations.find((each) => each.resource === element)?.text.trim();
    if (location) return { text: location, language: undefined };
    return { text: element, language: undefined };
  }
  const artifact = row.artifacts.find((each) => each.artifact === element);
  const name = artifact?.name?.trim();
  if (name) return { text: name, language: artifact?.nameLanguage };
  return { text: element, language: undefined };
}

/**
 * Which cited element's first field takes the focus once `gone` is no
 * longer cited (W104): the next one shown, Resources first and then
 * Artifacts as the section draws them, else the one before it; null for
 * none left, when Cite existing evidence… takes it.
 */
export function nextCited(order: readonly string[], gone: string): string | null {
  const at = order.indexOf(gone);
  if (at < 0) return null;
  return order[at + 1] ?? order[at - 1] ?? null;
}

/** A piece of evidence that shares what this one cites (EV8): its id, which selects it, and its identifier. */
export interface Citer {
  id: string;
  identifier: string;
}

/** How many citers "Shared with" names before "and N more" (#1380). */
export const SHARED_SHOWN = 5;

/**
 * Under a shared Artifact's or Resource's fields (EV8): each other citer a
 * link that selects it, the first five, then "and N more", which opens the
 * whole list (#1380); never "and 1 more", where the one fits as well.
 */
export function SharedWith({ citers, onShow, t, ...rest }: { citers: readonly Citer[]; onShow?: (id: string) => void; t: T; 'data-testid': string }) {
  // In the popover, it closes first: the citer chosen is shown where the focus goes.
  const link = (citer: Citer, close?: () => void) =>
    onShow ? (
      <ReferenceLink
        mono
        inline
        onClick={() => {
          close?.();
          onShow(citer.id);
        }}
        data-testid="shared-citer"
      >
        {citer.identifier}
      </ReferenceLink>
    ) : (
      <span className="datum-mono">{citer.identifier}</span>
    );
  const shown = citers.length > SHARED_SHOWN + 1 ? citers.slice(0, SHARED_SHOWN) : citers;
  const more = citers.length - shown.length;
  const list = (
    <>
      {shown.map((citer, index) => (
        <Fragment key={citer.id}>
          {index > 0 && t('listSeparator')}
          {link(citer)}
        </Fragment>
      ))}
      {more > 0 && (
        <>
          {t('sharedWithMoreBefore')}
          <Popover
            label={t('sharedWithAll')}
            description={t('sharedWithAll')}
            trigger={
              <ReferenceLink inline data-testid="shared-more">
                {t('sharedWithMore', { count: more })}
              </ReferenceLink>
            }
          >
            {(close) => (
              <ul className="af-shared-all" data-testid="shared-all">
                {citers.map((citer) => (
                  <li key={citer.id}>{link(citer, close)}</li>
                ))}
              </ul>
            )}
          </Popover>
        </>
      )}
    </>
  );
  // The sentence's words around the list, in the interface's order.
  const [before, after] = t('sharedWith', { identifiers: '\u0000' }).split('\u0000');
  return (
    <p className="datum-meta af-location-shared" data-testid={rest['data-testid']}>
      {before}
      {list}
      {after}
    </p>
  );
}

/** The first of `held` in `created`, what the edits of a set with none named created: the one it made (W45, W53); null while none has appeared. */
export function firstMade(held: readonly (string | null)[], created: ReadonlySet<string>): string | null {
  return held.find((each): each is string => each !== null && created.has(each)) ?? null;
}

/** A field's key: "new" for the empty field and for the one its set made, so it stays; its element's id for every other (#1380). */
export function fieldKey(held: string | null, made: string | null): string {
  return held === null || held === made ? 'new' : held;
}

/** The approval statuses offered for an Artifact: SCCG's own examples (EV.7), written in the interface's language. */
const STATUS_WORDS = ['statusDraft', 'statusInReview', 'statusApproved', 'statusReleased'] as const;

/** The name, version, date, owner and status of an Artifact the evidence cites (null for a first one, made by the first set), and the others citing it. */
export interface ArtifactFields {
  artifact: string | null;
  /** Its name (null for none or an empty one) and the name's `lang` (null for none), as a node's (LG6). */
  name: string | null;
  nameLanguage: string | null;
  version: string;
  date: string;
  /** The person or team responsible for it, and its approval status (V38, #1416). */
  owner: string;
  status: string;
  sharedWith: Citer[];
}

/**
 * The name, version, date, owner and status of each `Artifact` a row cites,
 * in the order cited, each set in its own `Artifact` (W53; the name, #1362;
 * the owner and the status, W112); with none cited, all empty, any of which gives a new one. Under each, the
 * identifiers of the other rows citing that `Artifact` (EV8).
 */
export function artifactFields(row: EvidenceRow, rows: readonly EvidenceRow[]): ArtifactFields[] {
  if (row.artifacts.length === 0) return [{ artifact: null, name: null, nameLanguage: null, version: '', date: '', owner: '', status: '', sharedWith: [] }];
  return row.artifacts.map((artifact) => ({
    artifact: artifact.artifact,
    name: artifact.name,
    nameLanguage: artifact.nameLanguage,
    version: artifact.version ?? '',
    date: artifact.date ?? '',
    owner: artifact.owner ?? '',
    status: artifact.status ?? '',
    sharedWith: rows
      .filter((other) => other.id !== row.id && other.artifacts.some((cited) => cited.artifact === artifact.artifact))
      .map((other) => ({ id: other.id, identifier: other.identifier })),
  }));
}

/** A location field: the Resource it is of (null for a first one, in a new Resource), its text, and the others citing it. */
export interface LocationField {
  resource: string | null;
  text: string;
  /** The location in each language (LG2; SACM 2.3 §12.10): empty for none. */
  texts: LangText;
  sharedWith: Citer[];
}

/**
 * The fields of a row's locations: one for each `Resource` it cites, in the
 * order cited, with its location (EV6) or empty, each changed in its own
 * `Resource`; with none cited, one empty field, which gives a new one (EV7).
 * Under each, the identifiers of the other rows citing its `Resource` (EV8).
 */
export function locationFields(row: EvidenceRow, rows: readonly EvidenceRow[]): LocationField[] {
  const resources = [...new Set(row.cites.filter((cited) => cited.class === 'Resource').map((cited) => cited.id))];
  if (resources.length === 0) return [{ resource: null, text: '', texts: { values: [], shown: null }, sharedWith: [] }];
  return resources.map((resource) => ({
    resource,
    text: row.locations.find((location) => location.resource === resource)?.text ?? '',
    texts: row.locations.find((location) => location.resource === resource)?.texts ?? { values: [], shown: null },
    sharedWith: rows
      .filter((other) => other.id !== row.id && other.cites.some((cited) => cited.class === 'Resource' && cited.id === resource))
      .map((other) => ({ id: other.id, identifier: other.identifier })),
  }));
}

/** The element the first text for evidence citing none makes: what the texts sent for it created, and which of that the evidence was seen to cite (null until one is). */
interface Making {
  row: string;
  created: Set<string>;
  made: string | null;
}

/** What hears an applied edit's revision, and the ids it created. */
type OnMade = (revision: number, created?: readonly string[]) => void;

/**
 * Follows a text sent for an element still to be made. Another sent before
 * what the first made is read is of the same making. What it made is known by
 * the ids the edit says it created, never by what is cited next: that may be
 * another's, the text refused or its edit undone, and keeps its own fields.
 */
function followMaking(making: { current: Making | null }, row: string, onMade: OnMade | undefined, send: (onMade: OnMade) => Promise<TextOutcome>): Promise<TextOutcome> {
  if (making.current?.made !== null || making.current.row !== row) making.current = { row, created: new Set(), made: null };
  const { created } = making.current!;
  return send((revision, ids = []) => {
    for (const id of ids) created.add(id);
    onMade?.(revision);
  });
}

/**
 * The evidence a Solution is (EV10): a location for each `Resource` it
 * cites, typed in full, with the others whose location it is too (EV8);
 * under it each web address the stored location holds, a link that opens
 * it (#1038, CS7, replacing EV12); and what it cites.
 */
export function EvidenceSection({
  row,
  rows,
  revision,
  onLocation,
  onArtifact,
  onCite,
  onShowEvidence,
  onStopCiting,
  onCovers,
  onAddCovered,
  onUndo,
  opener,
  waiting,
  languages,
  t,
}: {
  row: EvidenceRow;
  rows: readonly EvidenceRow[];
  revision: number | null;
  onLocation: EvidenceShown['onLocation'];
  onArtifact: EvidenceShown['onArtifact'];
  onCite?: EvidenceShown['onCite'];
  onShowEvidence?: EvidenceShown['onShowEvidence'];
  onStopCiting?: EvidenceShown['onStopCiting'];
  onCovers?: EvidenceShown['onCovers'];
  onAddCovered?: EvidenceShown['onAddCovered'];
  onUndo: OnUndo;
  opener: AddressOpener;
  /** Another element is selected, whose details are still being read: nothing is typed in. */
  waiting: boolean;
  languages: EditLanguages;
  t: T;
}) {
  const fields = locationFields(row, rows);
  const dated = artifactFields(row, rows);
  // What a change to a shared field changes too, said when it is made (EV8).
  const shared = (others: readonly Citer[]) => (others.length > 0 ? [row.identifier, ...others.map((other) => other.identifier)] : undefined);
  // As a location's: the fields of evidence that cites no Artifact are keyed
  // "new", and so is the Artifact the first set makes, so the others keep
  // what is typed in them while the name, version or date makes it.
  // Only that one is keyed so: another cited later keeps its own key.
  const madeArtifact = useRef<Making | null>(null);
  if (madeArtifact.current && madeArtifact.current.row !== row.id) madeArtifact.current = null;
  const making = madeArtifact.current;
  if (making && making.made === null) making.made = firstMade(dated.map((pair) => pair.artifact), making.created);
  const artifactKey = (pair: ArtifactFields) => (pair.artifact === null || pair.artifact === making?.made ? 'new' : pair.artifact);
  const setArtifact =
    (pair: ArtifactFields, field: ArtifactField) =>
    (text: string, language?: string, onMade?: (revision: number) => void) => {
      const send = (onMade?: OnMade) => onArtifact(row.id, pair.artifact, field, text, shared(pair.sharedWith), language, onMade);
      return pair.artifact === null ? followMaking(madeArtifact, row.id, onMade, send) : send(onMade);
    };
  // Each field is keyed by its Resource, so a draft never moves to another
  // Resource when one before it changes. The empty field of evidence that
  // cites none is keyed "new", and so is the Resource it then makes: the
  // field stays, and keeps its focus. Only that one is keyed so: another,
  // cited later with the Solution still selected, keeps its own key (#1380).
  const made = useRef<Making | null>(null);
  if (made.current && made.current.row !== row.id) made.current = null;
  const makingResource = made.current;
  if (makingResource && makingResource.made === null) makingResource.made = firstMade(fields.map((field) => field.resource), makingResource.created);
  const key = (field: LocationField) => fieldKey(field.resource, makingResource?.made ?? null);
  const commit = (field: LocationField) => (text: string, language: string, onMade?: (revision: number) => void) => {
    const send = (onMade?: OnMade) => onLocation(row.id, field.resource, text, shared(field.sharedWith), language, onMade);
    return field.resource === null ? followMaking(made, row.id, onMade, send) : send(onMade);
  };
  // Stop citing (W104, #1380): the elements cited, in the order drawn, and
  // where the focus goes once the one stopped is gone from them: the next
  // one's first field, else the one before it, else Cite existing
  // evidence…, which follows them. The status is said once the focus has
  // moved, a frame later, so a screen reader does not cut it short.
  const order = [...fields.flatMap((field) => (field.resource ? [field.resource] : [])), ...dated.flatMap((pair) => (pair.artifact ? [pair.artifact] : []))];
  const section = useRef<HTMLDivElement>(null);
  const stopped = useRef<{ row: string; gone: string; next: string | null; publish: (() => void) | null; moved: boolean } | null>(null);
  const publishSoon = (publish: () => void) => requestAnimationFrame(() => publish());
  // The section goes (another node selected) before the answer comes, or
  // with it waiting for its fields: what it says is said now, and a later
  // answer, finding none waiting, says it itself.
  useEffect(
    () => () => {
      const after = stopped.current;
      stopped.current = null;
      if (after?.publish) after.publish();
    },
    [],
  );
  useEffect(() => {
    const after = stopped.current;
    if (!after || after.moved) return;
    if (after.row !== row.id) {
      stopped.current = null;
      if (after.publish) after.publish();
      return;
    }
    if (order.includes(after.gone)) return;
    after.moved = true;
    const here = section.current;
    // Unless the person has moved on meanwhile, out of the section.
    const at = document.activeElement;
    if (here && (!at || at === document.body || here.contains(at))) {
      const resourceAt = after.next === null ? -1 : fields.findIndex((field) => field.resource === after.next);
      const artifactAt = after.next === null ? -1 : dated.findIndex((pair) => pair.artifact === after.next);
      // In the language shown (#1454): a name in another has its Replace command instead of a field.
      const fieldOf = (id: string) => `:is(input[data-testid="${id}"], input[data-testid="${id}-second"], button[data-testid="${id}-replace"])`;
      const groups = (selector: string, id: string) => [...here.querySelectorAll<HTMLElement>(selector)].flatMap((group) => group.querySelector<HTMLElement>(fieldOf(id)) ?? []);
      const field =
        resourceAt >= 0
          ? groups('.af-language-group', 'element-location')[resourceAt]
          : artifactAt >= 0
            ? groups('[data-name-of="element-artifact-name"]', 'element-artifact-name')[artifactAt]
            : undefined;
      (field ?? here.querySelector<HTMLElement>('[data-testid="cite-existing"]'))?.focus();
    }
    // The answer may come after the fields are drawn: it says it then.
    if (after.publish) {
      stopped.current = null;
      publishSoon(after.publish);
    }
  });
  const stopOf = (element: string, resource: boolean, still: readonly Citer[]) => {
    if (!onStopCiting) return undefined;
    const named = citedName(row, element, resource);
    return () => {
      // A second press, or a held Enter, while this stop waits for its answer
      // sends nothing: the core would refuse it as no longer cited, and that
      // refusal would replace what the first said.
      if (stopped.current?.row === row.id && stopped.current.gone === element) return;
      stopped.current = { row: row.id, gone: element, next: nextCited(order, element), publish: null, moved: false };
      void onStopCiting(row.id, element, {
        kind: 'evidenceUncited',
        identifier: row.identifier,
        resource,
        name: named.text,
        language: named.language,
        still: still.map((other) => other.identifier),
      }).then((answer) => {
        const after = stopped.current;
        if (!after || after.gone !== element) {
          // Another stop since, or the Solution left: said now.
          if (answer.publish) answer.publish();
          return;
        }
        // Refused, the command stays, and the refusal is said.
        if (answer.outcome !== 'applied' || !answer.publish) {
          stopped.current = null;
          return;
        }
        if (after.moved) {
          stopped.current = null;
          publishSoon(answer.publish);
        } else after.publish = answer.publish;
      });
    };
  };
  // DATUM's one command at the label row's end, described by the field's
  // label: no menu of one to hide it in (lasrod/datum-ui#309). A name with a
  // menu of its own holds it there instead (#1454).
  const stopCommand = (element: string, resource: boolean, still: readonly Citer[], field: string) => {
    const stop = stopOf(element, resource, still);
    return stop && <FieldCommand label={t('stopCiting')} icon={<LinkBroken aria-hidden />} onClick={stop} data-testid={`stop-citing-${field}`} />;
  };
  return (
    <Section title={t('sectionEvidence')}>
      {/* Keyed by the evidence, so a draft never moves to another. */}
      <div className="af-text-properties" key={row.id} ref={section} {...{ [FIELDS_OF]: row.id }} data-testid="element-evidence">
        {fields.map((field, index) => {
          const label = fields.length > 1 ? t('locationNumbered', { n: index + 1 }) : t('propertyLocation');
          // The stored location's addresses, which open: the field above is
          // the editor, and a draft not yet applied opens nothing new (CS7).
          const links = distinctAddresses(field.text);
          return (
          <Fragment key={key(field)}>
            {/* A location is a language string (SACM 2.3 §12.10): written as a description is (W45, LG1). */}
            <TextInLanguages
              label={label}
              texts={field.texts}
              languages={languages}
              t={t}
              of={revision}
              what={textNamed('location', field.resource)}
              waiting={waiting}
              onCommit={commit(field)}
              hint={`${t('fieldHint')} ${t('locationHint')}`}
              help={index === 0 ? <HelpTip label={t('locationAbout')} text={t('locationOpens')} data-testid="element-location-tip" /> : undefined}
              mono
              labelAction={field.resource ? stopCommand(field.resource, true, field.sharedWith, label) : undefined}
              data-testid="element-location"
            />
            {links.length > 0 && (
              <AddressLinks links={links} opener={opener} t={t} aria-label={t('locationLinks', { location: label })} data-testid="location-links" />
            )}
            {field.sharedWith.length > 0 && <SharedWith citers={field.sharedWith} onShow={onShowEvidence} t={t} data-testid="location-shared" />}
          </Fragment>
          );
        })}
        {dated.map((pair, index) => {
          const statusMenu = dated.length > 1 ? t('statusSuggestedNumbered', { n: index + 1 }) : t('statusSuggested');
          const stopArtifact = pair.artifact ? stopOf(pair.artifact, false, pair.sharedWith) : undefined;
          return (
          <Fragment key={`artifact-${artifactKey(pair)}`}>
            {/* The Artifact's own name (SACM 2.3 §8.6), the document cited,
                never the Solution's: in a language as a node's name (W16, LG6). */}
            <NameInLanguages
              label={dated.length > 1 ? t('artifactNameNumbered', { n: index + 1 }) : t('artifactName')}
              holds={`${row.id} ${pair.artifact ?? ''}`}
              what={textNamed('artifact name', pair.artifact)}
              name={pair.name}
              nameLanguage={pair.nameLanguage}
              languages={languages}
              t={t}
              revision={revision}
              waiting={waiting}
              onCommit={(text, language, onMade) => setArtifact(pair, 'name')(text, language, onMade)}
              onUndo={onUndo}
              hint={t('fieldHint')}
              help={index === 0 ? <HelpTip label={t('artifactNameAbout')} text={t('artifactNameIs')} data-testid="element-artifact-name-tip" /> : undefined}
              labelAction={pair.artifact ? stopCommand(pair.artifact, false, pair.sharedWith, dated.length > 1 ? t('artifactNameNumbered', { n: index + 1 }) : t('artifactName')) : undefined}
              menuCommand={stopArtifact && { label: t('stopCiting'), onChoose: stopArtifact }}
              data-testid="element-artifact-name"
            />
            <TextProperty
              label={dated.length > 1 ? t('versionNumbered', { n: index + 1 }) : t('propertyVersion')}
              value={pair.version}
              of={revision}
              waiting={waiting}
              what={textNamed('version', pair.artifact)}
              onCommit={(text, _takes, onMade) => setArtifact(pair, 'version')(text, undefined, onMade)}
              hint={`${t('fieldHint')} ${t('versionHint')}`}
              mono
              data-testid="element-version"
            />
            <TextProperty
              label={dated.length > 1 ? t('dateNumbered', { n: index + 1 }) : t('propertyDate')}
              value={pair.date}
              of={revision}
              waiting={waiting}
              what={textNamed('date', pair.artifact)}
              onCommit={(text, _takes, onMade) => setArtifact(pair, 'date')(text, undefined, onMade)}
              hint={`${t('fieldHint')} ${t('dateHint')}`}
              placeholder={t('datePlaceholder')}
              mono
              data-testid="element-date"
            />
            <TextProperty
              label={dated.length > 1 ? t('ownerNumbered', { n: index + 1 }) : t('propertyOwner')}
              value={pair.owner}
              of={revision}
              waiting={waiting}
              what={textNamed('owner', pair.artifact)}
              onCommit={(text, _takes, onMade) => setArtifact(pair, 'owner')(text, undefined, onMade)}
              hint={`${t('fieldHint')} ${t('ownerHint')}`}
              data-testid="element-owner"
            />
            {/* Any words, as an organisation has its own; its menu gives the usual ones (#1416). */}
            <TextProperty
              label={dated.length > 1 ? t('statusNumbered', { n: index + 1 }) : t('propertyStatus')}
              value={pair.status}
              of={revision}
              waiting={waiting}
              what={textNamed('status', pair.artifact)}
              onCommit={(text, _takes, onMade) => setArtifact(pair, 'status')(text, undefined, onMade)}
              hint={`${t('fieldHint')} ${t('statusHint')}`}
              action={
                waiting ? undefined : (
                  <FieldMenu label={statusMenu}>
                    <MenuSection
                      label={statusMenu}
                      selection="single"
                      selected={STATUS_WORDS.filter((word) => t(word) === pair.status)}
                      onSelectionChange={([chosen]) => {
                        const word = STATUS_WORDS.find((each) => each === chosen);
                        if (word) void setArtifact(pair, 'status')(t(word));
                      }}
                    >
                      {STATUS_WORDS.map((word) => (
                        <MenuItem key={word} id={word}>
                          {t(word)}
                        </MenuItem>
                      ))}
                    </MenuSection>
                  </FieldMenu>
                )
              }
              data-testid="element-status"
            />
            {pair.sharedWith.length > 0 && <SharedWith citers={pair.sharedWith} onShow={onShowEvidence} t={t} data-testid="artifact-shared" />}
            {/* What the report examined, after what it is (#1489); nothing to say of one not made yet. */}
            {pair.artifact !== null && (
              <CoversFields
                artifact={pair.artifact}
                label={dated.length > 1 ? t('coversNumbered', { n: index + 1 }) : t('covers')}
                report={citedName(row, pair.artifact, false)}
                covers={row.artifacts.find((each) => each.artifact === pair.artifact)?.covers ?? []}
                revision={revision}
                waiting={waiting}
                onCovers={onCovers ? (...change) => onCovers(row.id, ...change) : undefined}
                onAdd={onAddCovered ? () => onAddCovered(row.id, pair.artifact!) : undefined}
                t={t}
              />
            )}
          </Fragment>
          );
        })}
        <LabelledRow label={t('evidenceCites')}>
          <p className="af-text-value" data-testid="element-cites">
            {citesCell(row, t)}
          </p>
        </LabelledRow>
        {/* Citing what the file holds already (W101, #1380), last: what is typed above makes. */}
        {onCite && (
          <div className="af-cite-existing">
            <Button onClick={() => onCite(row.id)} data-testid="cite-existing">
              {t('citeEvidence')}
            </Button>
          </div>
        )}
      </div>
    </Section>
  );
}

/**
 * The SCCG catalogue, as the Guidelines tab has it, the selected node's review
 * (milestone 4, step 1), and the ways to open a guideline and to file a
 * finding (SG5, FI7).
 */
export interface GuidelinesShown {
  catalogue: Guidelines | null | 'unavailable';
  /** The pre-checks' candidates about the selected node, from the problem list (SG5, SG6). */
  candidates: readonly Problem[];
  /** The selected node's findings that are open, in the order filed. */
  findings: readonly ReviewFinding[];
  /** Open a guideline in the Guidelines tab, under the node's role. */
  onOpen: (id: string, role: string) => void;
  /**
   * File a finding on the node, with these guidelines and this problem to start from; `ended` is told
   * whether that filing filed a finding or was given up (#1150).
   */
  onFile: (guidelines: string[], problem: string, ended?: (filed: boolean) => void) => void;
  /**
   * Start a proposal with the node selected (milestone 4, step 2); null
   * while one is open, when findings wait too: they are filed on the case
   * (PP8).
   */
  onPropose: (() => void) | null;
  /** The open proposals that touch the node: a change names it, or it answers one of its findings (PP9). */
  proposals: readonly ReviewProposal[];
  /** The accepted proposals a change of which names or made the node, the newest accept first (#1947). */
  accepted: readonly AcceptedProposal[];
  /** Show a proposal in the Review tab. */
  onShowProposal: (id: string) => void;
  /** A term or category's name, for a change in words. */
  termName: TermName;
  /** The node's passes marked as having found nothing (milestone 4, step 3, PK7). */
  marks: readonly ReviewMark[];
  /** The node's guidelines assessed one by one (D3 of the SCCG 0.12 plan). */
  assessments: readonly ReviewAssessment[];
  /** Removes a guideline's own assessment; answers why not, in words, or null. */
  onUnassess: (guideline: string) => Promise<string | null>;
  /**
   * Marks a pass of the node as having found nothing (`on`), or removes its
   * mark (PK7, #1305), as the review packet does; answers why not, in
   * words, or null.
   */
  onMark: (pass: string | null, on: boolean) => Promise<string | null>;
  /** Open the node's review packet (PK6); null unless View ▸ Development mode is on (DL18). */
  onPacket: (() => void) | null;
  /** Ask the user's own agent to review the node (DL16); null where no agent can be reached: Agents (MCP) off, or the browser. */
  onAskReview: (() => void) | null;
  /** Ask the user's own agent to challenge the node (CR3 of the challenge round); null where Ask an agent to review… is. */
  onAskChallenge?: (() => void) | null;
}

/**
 * One of the selected node's open findings in its Review section (FI7), as
 * the Review tab's row says it (FI15, #1098): its summary, then its marks,
 * the id, the guidelines (each a link to the Guidelines tab), the kind of
 * doubt and the status, in the row's words. Not the element, which is the
 * one selected, as under its heading in the Review tab; nor who filed it,
 * which the Review tab's detail says.
 */
export function ElementFinding({ finding, t, onOpen }: { finding: ReviewFinding; t: T; onOpen: (guideline: string) => void }) {
  // The row's marks, by the row's rule; "new" is the Review tab's, where it is chosen.
  const parts = findingMarkParts(finding, t, false, false);
  // Its status, the last of them, in the row's words.
  const status = findingTagParts(finding, t);
  const before = parts.slice(0, parts.length - status.length);
  // A line breaks between marks, never inside one.
  const mark = (text: string, mono = false) => <span className={mono ? 'af-element-finding-mark datum-mono' : 'af-element-finding-mark'}>{text}</span>;
  return (
    <li className="af-element-finding">
      <span className="af-element-finding-summary" data-testid="element-finding-summary">
        {findingSummary(finding.problem)}
      </span>
      <span className="af-element-finding-marks datum-meta" data-testid="element-finding-marks">
        {before.map((part, index) => (
          <Fragment key={index}>
            {index > 0 && ' · '}
            {typeof part !== 'string'
              ? part.guidelines.map((id, at) => (
                  <Fragment key={id}>
                    {/* eslint-disable-next-line no-restricted-syntax -- guideline ids: codes keep the comma (codeList.ts) */}
                    {at > 0 && ', '}
                    <span className="af-element-finding-mark">
                      <ReferenceLink mono onClick={() => onOpen(id)}>
                        {id}
                      </ReferenceLink>
                    </span>
                  </Fragment>
                ))
              : mark(part, index === 0)}
          </Fragment>
        ))}
        {status.length > 0 && (
          <>
            {' · '}
            <span data-testid="element-finding-status">
              {status.map((part, index) => (
                <Fragment key={part}>
                  {index > 0 && ' · '}
                  {mark(part)}
                </Fragment>
              ))}
            </span>
          </>
        )}
      </span>
    </li>
  );
}

/**
 * The open findings that already answer a pre-check's candidate (#1150): on
 * its node, citing its guideline, open as the user sees it, and no challenge.
 * A finding keeps no record of the candidate it was filed from, so one filed
 * from New finding… with that guideline answers it too. One resolved or
 * withdrawn does not: the pre-check still finds it, and it is a candidate
 * again. Nor does a challenge, a doubt about the argument (CR4), which is not
 * the problem the pre-check found.
 */
export function filedAs(candidate: Problem, findings: readonly ReviewFinding[]): string[] {
  const guideline = candidate.requirement;
  const node = candidate.elements[0]?.id;
  if (!guideline || !node) return [];
  return findings.filter((finding) => finding.node.id === node && findingOpen(finding) && finding.doubt === undefined && finding.guidelines.includes(guideline)).map((finding) => finding.id);
}

/** A candidate's identity among the node's: its check, its guideline and what it found, as each row keeps its own state. */
function candidateKey(candidate: Problem): string {
  return [candidate.code, candidate.requirement ?? '', ...candidate.arguments.map((argument) => `${argument.name}=${JSON.stringify(argument.value)}`)].join('|');
}

/**
 * One of the pre-checks' candidates about the selected node (SG5, SG6), as
 * a finding above it reads (#1103): its words, then its marks under them,
 * the guideline a link to the Guidelines tab, and New finding… set apart
 * on that line, a control, not run on after the sentence, which opens the
 * filing prefilled from the candidate (#1305). Its words name
 * neither the node, the panel's subject, nor the guideline under them, as a
 * finding's do (#1119), and the finding filed starts from them. `onFile`
 * is null where it cannot be filed (its guideline is not the node's
 * profile's); `unavailable` says why
 * it cannot be now, as the section's New finding… does (a proposal
 * previewed). Once an open finding answers it, it says which in place of
 * New finding… (`filed`, #1150), and the focus its button had goes there.
 */
export function ElementCandidate({
  candidate,
  language,
  t,
  onOpen,
  onFile,
  unavailable,
  filed = [],
}: {
  candidate: Problem;
  language: Language;
  t: T;
  onOpen: (guideline: string) => void;
  /** Files it; `ended` is told whether the filing it starts filed a finding or was given up. */
  onFile: ((ended: (filed: boolean) => void) => void) | null;
  unavailable?: string;
  /** The ids of the open findings that answer it (`filedAs`). */
  filed?: readonly string[];
}) {
  const words = wordCandidate(candidate, language);
  const summary = useId();
  const marks = useId();
  const guideline = candidate.requirement;
  const answered = filed.length > 0;
  const filedLine = useRef<HTMLSpanElement>(null);
  const answeredNow = useRef(answered);
  answeredNow.current = answered;
  // The filing its New finding… started: while it is open, and once it has
  // filed, the focus its button had goes to what replaces it, whether the
  // finding comes before the dialog closes or after. Given up, nothing moves.
  const handing = useRef<'asked' | 'filed' | null>(null);
  const lost = () => {
    const now = document.activeElement;
    return now === null || now === document.body || !now.isConnected;
  };
  const handOver = () => {
    if (handing.current !== 'filed' || !answeredNow.current) return false;
    if (lost()) filedLine.current?.focus();
    // Focus that is somewhere, and not in a dialog, is the user's: left there.
    else if (document.activeElement?.closest('[role="dialog"], [role="alertdialog"]')) return false;
    handing.current = null;
    return true;
  };
  useLayoutEffect(() => {
    if (answered) handOver();
  });
  const ended = (done: boolean) => {
    if (handing.current !== 'asked') return;
    if (!done) {
      handing.current = null;
      return;
    }
    handing.current = 'filed';
    // The dialog closes after this, and gives the focus back to a button
    // that may be gone by then: watched a few frames, until it is handed over.
    let frames = 0;
    const watch = () => {
      if (handOver() || handing.current !== 'filed') return;
      frames += 1;
      if (frames < 120) requestAnimationFrame(watch);
      else handing.current = null;
    };
    requestAnimationFrame(watch);
  };
  return (
    <li className="af-element-finding">
      <span className="af-element-finding-summary" id={summary} data-testid="element-candidate-summary">
        {words}
      </span>
      {(guideline || onFile || answered) && (
        <span className="af-element-candidate-line">
          {guideline && (
            <span className="af-element-finding-marks datum-meta" id={marks} data-testid="element-candidate-marks">
              <span className="af-element-finding-mark">
                <ReferenceLink mono onClick={() => onOpen(guideline)}>
                  {guideline}
                </ReferenceLink>
              </span>
            </span>
          )}
          {/* Described by its candidate, and by its guideline, which its words no longer say (#1119). */}
          {answered ? (
            <span className="datum-meta af-element-candidate-filed" ref={filedLine} tabIndex={-1} data-testid="element-candidate-filed">
              {t('sccgCandidateFiled')} <span className="datum-mono">{filed.join(t('listSeparator'))}</span>
            </span>
          ) : (
            onFile && (
              <Button
                data-testid="element-candidate-file"
                // Named by its guideline, so it is told from the section's New finding… (#1305).
                aria-label={guideline ? t('reviewNewFindingFrom', { guideline }) : undefined}
                aria-describedby={guideline ? `${summary} ${marks}` : summary}
                unavailable={unavailable !== undefined}
                reason={unavailable}
                onClick={() => {
                  if (unavailable !== undefined) return;
                  handing.current = 'asked';
                  onFile(ended);
                }}
              >
                {t('reviewNewFinding')}
              </Button>
            )
          )}
        </span>
      )}
    </li>
  );
}

/** A pass of the node's profile as its row shows it; `id` and `name` null for a profile without passes. */
export interface PassShown {
  id: string | null;
  name: string | null;
  /** What the pass covers, in the catalogue's English; empty where it says nothing. */
  question: string;
}

/**
 * One pass of the selected node's profile in its Review section (#1305): its
 * name, with what it covers behind a (?), and where it stands under it; and
 * the control that marks it as having found nothing, or removes that mark,
 * as the review packet's does (PK7). A pass with an open finding has no
 * control: the finding says it, and the core refuses a mark while it is
 * open. A mark taken against the node as it was is marked again or removed.
 * `unavailable` says why nothing is marked now (a proposal previewed). Its
 * guidelines that could not be judged are listed under it, each with its
 * Remove (#1397, L6c). `usePassCommands` keeps the focus.
 */
export function ElementPass({
  pass,
  standing,
  t,
  unavailable,
  onMark,
  notJudged = [],
  packages = [],
  onOpen,
  onUnassess,
}: {
  pass: PassShown;
  standing: PassStanding;
  t: T;
  unavailable?: string;
  onMark: (on: boolean) => Promise<string | null>;
  /** Its guidelines that could not be judged. */
  notJudged?: readonly ReviewAssessment[];
  packages?: readonly GuidelinePackage[];
  onOpen?: (guideline: string) => void;
  onUnassess?: (guideline: string) => Promise<string | null>;
}) {
  const name = pass.name ?? t('packetOnePass');
  const stands = standing.kind === 'nothingFound' ? `${standing.kind}|${standing.mark.state.state}|${standing.mark.at}` : `${standing.kind}|${'partly' in standing && standing.partly ? standing.partly.assessed : ''}`;
  const { act, busy, why, row, heading } = usePassCommands<HTMLLIElement>(`${stands}|${notJudged.map((each) => each.guideline).join(' ')}`, unavailable !== undefined);
  const command = (on: boolean, words: MessageKey, named: MessageKey, testid: string) => (
    <Button
      data-testid={testid}
      data-pass-command=""
      aria-label={t(named, { pass: name })}
      unavailable={unavailable !== undefined}
      reason={unavailable}
      loading={busy}
      onClick={() => void act(() => onMark(on))}
    >
      {t(words)}
    </Button>
  );
  return (
    <li className="af-element-pass-row" {...row} data-testid="element-review-pass" data-pass={pass.id ?? ''} data-standing={standing.kind}>
      <span className="af-element-pass-name">
        {/* The (?) straight after the name's last word, which DATUM joins it to. */}
        <span>
          <span lang={pass.name ? 'en' : undefined} ref={heading} tabIndex={-1} data-testid="element-review-pass-name">
            {name}
          </span>
          {pass.question && <HelpTip label={t('passAbout', { pass: name })} text={pass.question} lang="en" data-testid="element-review-pass-about" />}
        </span>
        <span className="datum-meta" data-testid="element-review-pass-standing">
          {standingText(standing, t)}
        </span>
      </span>
      {standing.kind !== 'findings' && (
        <span className="af-element-pass-commands">
          {standing.kind === 'assessed' && standing.partly && command(true, 'passMarkRest', 'passMarkRestNamed', 'element-review-pass-mark')}
          {standing.kind === 'assessed' && command(false, 'passClear', 'passClearNamed', 'element-review-pass-clear')}
          {(standing.kind === 'notReviewed' || standing.kind === 'assessedBefore') && command(true, 'packetMark', 'passMarkNamed', 'element-review-pass-mark')}
          {standing.kind === 'nothingFound' && standing.mark.state.state !== 'current' && command(true, 'packetRemark', 'passRemarkNamed', 'element-review-pass-remark')}
          {standing.kind === 'nothingFound' && command(false, 'packetUnmark', 'passUnmarkNamed', 'element-review-pass-unmark')}
        </span>
      )}
      <NotJudged
        name={name}
        items={notJudged}
        packages={packages}
        marked={standing.kind === 'nothingFound'}
        before={standing.kind === 'assessedBefore'}
        t={t}
        unavailable={unavailable}
        onOpen={onOpen}
        onRemove={(guideline) => void act(() => onUnassess?.(guideline) ?? Promise.resolve(null))}
      />
      {why && (
        <p className="af-finding-refusal" role="alert" data-testid="element-review-pass-refused">
          {why}
        </p>
      )}
    </li>
  );
}

/**
 * The selected node's review (FI7): its role and profile on one line, the
 * profile's guidelines a link away in the Guidelines tab; its passes, each
 * marked as having found nothing from its row (#1305); its open findings;
 * its pre-check candidates, each of which can be filed as a finding; and
 * its commands in two groups (#1305): what the user does by hand (New
 * finding…, Propose…, and the review packet in Development mode), and,
 * while an agent can be reached (DL16), what is handed to it, each with the
 * agent's mark. The catalogue's names are English, as published (SG8). A
 * node SCCG has no profile for has no section, unless proposals touch it
 * or have changed it, each then saying who accepted it and when (#1947).
 */
function ReviewSection({
  details,
  guidelines,
  t,
  language,
  proposeReason,
}: {
  details: ElementDetails;
  guidelines: GuidelinesShown;
  t: T;
  language: Language;
  /** Why nothing is proposed for the element, though it is reviewed: a file open read only (GF-1). */
  proposeReason?: string;
}) {
  const catalogue = guidelines.catalogue;
  if (!catalogue || catalogue === 'unavailable') return null;
  const sccg = details.sccg;
  const profile = sccg?.profile ? catalogue.profiles.find((each) => each.id === sccg.profile) : undefined;
  if ((!sccg || !profile) && guidelines.proposals.length === 0 && guidelines.accepted.length === 0) return null;
  // While a proposal is previewed, findings wait: they are filed on the case (PP8).
  const previewing = guidelines.onPropose === null;
  const interpretations = [
    ...new Set(guidelines.candidates.map((candidate) => catalogue.prechecks.find((each) => each.id === candidate.code)?.interpretation)),
  ].filter((interpretation): interpretation is string => !!interpretation);
  return (
    <Section title={t('sectionReview')} data-testid="element-review">
      {sccg && profile && (
        <>
          <p className="af-review-profile">
            {/* The role's name is read before it, as aria-label on a span
                with no role is not (#1298); the space is a no-break one,
                which WebKit keeps at the end of a hidden span (#1294). */}
            {/* Shown on an ACP's description, whose role is not its type, on a line of its own. */}
            <span className={details.acpDescription ? undefined : 'af-visually-hidden'}>{`${t('sccgRole')}:\u00A0`}</span>
            <span data-testid="element-sccg-role" title={t('sccgRole')}>
              {roleText(sccg.role, t)}
            </span>
            {details.acpDescription ? <br /> : ' · '}
            <span lang="en" data-testid="element-sccg-profile" title={t('sccgProfile')}>
              {profile.displayName}
            </span>
            {' · '}
            <ReferenceLink data-testid="element-sccg-guidelines" onClick={() => guidelines.onOpen(profile.guidelineIds[0] ?? '', sccg.role)}>
              {t('sccgCount', { count: profile.guidelineIds.length })}
            </ReferenceLink>
            {/* Once for its passes, not in each row that has one. */}
            {guidelines.assessments.some((each) => each.code === 'cannot_judge') && (
              <HelpTip label={t('passNotJudgedAbout')} text={t('passNotJudgedTip')} data-testid="element-review-not-judged-about" />
            )}
          </p>
          <ul className="af-element-passes" data-testid="element-review-passes" aria-label={t('packetPasses')}>
            {(profile.passes.length > 0
              ? profile.passes.map((pass) => ({ id: pass.id, name: pass.displayName, question: pass.question, guidelineIds: pass.guidelineIds }))
              : [{ id: null, name: null, question: profile.description, guidelineIds: profile.guidelineIds }]
            ).map((pass) => (
              <ElementPass
                // By node too: a refusal or a press waiting on one node's pass is not another's.
                key={`${details.id}|${pass.id ?? ''}`}
                pass={pass}
                standing={passStanding(pass.id, guidelines.findings, guidelines.marks, guidelines.assessments, pass.guidelineIds)}
                t={t}
                unavailable={previewing ? t('previewingReason') : undefined}
                onMark={(on) => guidelines.onMark(pass.id, on)}
                notJudged={notJudgedIn(pass.id, guidelines.findings, guidelines.assessments)}
                packages={catalogue.packages}
                onOpen={(id) => guidelines.onOpen(id, sccg.role)}
                onUnassess={guidelines.onUnassess}
              />
            ))}
          </ul>
          {guidelines.findings.length > 0 && (
            <div className="af-element-pass" data-testid="element-review-findings">
              <h4>{t('reviewFindingsCount', { count: guidelines.findings.length })}</h4>
              <ul className="af-element-findings">
                {guidelines.findings.map((finding) => (
                  <ElementFinding key={finding.id} finding={finding} t={t} onOpen={(id) => guidelines.onOpen(id, sccg.role)} />
                ))}
              </ul>
            </div>
          )}
          {guidelines.candidates.length > 0 && (
            <div className="af-element-pass" data-testid="element-sccg-candidates">
              <div className="af-heading-tip">
                <h4>{t('sccgCandidates')}</h4>
                {/* How the pre-check reads, in the catalogue's English (EP19): beside the heading, so it is not part of its name. */}
                {interpretations.length > 0 && (
                  <HelpTip label={t('sccgCandidatesAbout')} text={interpretations.join(' ')} lang="en" data-testid="element-sccg-interpretation" />
                )}
              </div>
              <ul className="af-element-findings">
                {guidelines.candidates.map((candidate) => {
                  const guideline = candidate.requirement;
                  const fileable = guideline !== null && profile.guidelineIds.includes(guideline);
                  return (
                    <ElementCandidate
                      key={candidateKey(candidate)}
                      candidate={candidate}
                      language={language}
                      t={t}
                      onOpen={(id) => guidelines.onOpen(id, sccg.role)}
                      onFile={fileable ? (ended) => guidelines.onFile([guideline], wordCandidate(candidate, language), ended) : null}
                      unavailable={previewing ? t('previewingReason') : undefined}
                      filed={filedAs(candidate, guidelines.findings)}
                    />
                  );
                })}
              </ul>
            </div>
          )}
          {/* Previewing a proposal, filing and proposing wait, and say why when tried (UT4).
              By hand first, so it keeps its place as an agent comes and goes (#1305). */}
          <div className="af-element-actions">
            <div className="af-element-action-group" role="group" aria-label={t('reviewByHand')} data-testid="element-review-by-hand">
              <Button
                data-testid="element-review-file"
                unavailable={previewing}
                reason={previewing ? t('previewingReason') : undefined}
                onClick={() => {
                  if (!previewing) guidelines.onFile([], '');
                }}
              >
                {t('reviewNewFinding')}
              </Button>
              <Button
                data-testid="element-review-propose"
                unavailable={previewing || proposeReason !== undefined}
                reason={proposeReason ?? (previewing ? t('previewingReason') : undefined)}
                onClick={() => {
                  if (proposeReason === undefined) guidelines.onPropose?.();
                }}
              >
                {t('proposalPropose')}
              </Button>
              {guidelines.onPacket && (
                <Button data-testid="element-review-packet" onClick={guidelines.onPacket}>
                  {t('packetOpen')}
                </Button>
              )}
            </div>
            {/* Only a node whose profile has SU.1 is challenged (CR6). */}
            {(guidelines.onAskReview || (guidelines.onAskChallenge && profile.guidelineIds.includes('SU.1'))) && (
              <div className="af-element-action-group" role="group" aria-label={t('reviewByAgent')} data-testid="element-review-by-agent">
                {guidelines.onAskReview && (
                  <Button data-testid="element-review-ask" icon={<AgentIcon aria-hidden="true" data-testid="agent-icon" />} onClick={guidelines.onAskReview}>
                    {t('askReview')}
                  </Button>
                )}
                {guidelines.onAskChallenge && profile.guidelineIds.includes('SU.1') && (
                  <Button data-testid="element-challenge-ask" icon={<AgentIcon aria-hidden="true" data-testid="agent-icon" />} onClick={guidelines.onAskChallenge}>
                    {t('askChallenge')}
                  </Button>
                )}
              </div>
            )}
          </div>
        </>
      )}
      {guidelines.proposals.length > 0 && (
        <div className="af-element-pass" data-testid="element-review-proposals">
          <h4>{t('proposalsCount', { count: guidelines.proposals.length })}</h4>
          <ul className="af-element-findings">
            {guidelines.proposals.map((proposal) => (
              <li key={proposal.id}>
                <ReferenceLink mono onClick={() => guidelines.onShowProposal(proposal.id)}>
                  {proposal.id}
                </ReferenceLink>{' '}
                {proposalSummary(proposal, t, guidelines.termName)}
                {proposal.state === 'stale' && (
                  <span className="af-finding-tag">
                    {' '}
                    {t(staleTag(proposal))}
                  </span>
                )}
              </li>
            ))}
          </ul>
        </div>
      )}
      {guidelines.accepted.length > 0 && (
        <div className="af-element-pass" data-testid="element-review-accepted">
          <h4>{t('proposalsAcceptedCount', { count: guidelines.accepted.length })}</h4>
          <ul className="af-element-findings">
            {guidelines.accepted.map((proposal) => (
              <li key={proposal.id} className="af-element-finding">
                <ReferenceLink mono onClick={() => guidelines.onShowProposal(proposal.id)}>
                  {proposal.id}
                </ReferenceLink>{' '}
                {proposalSummary(proposal, t, guidelines.termName)}
                <span className="af-element-finding-marks af-finding-tag" data-testid="element-review-accepted-by">
                  {acceptedWords(proposal.status, t, language)}
                </span>
              </li>
            ))}
          </ul>
        </div>
      )}
      {sccg && profile && (
        <p className="datum-meta" lang={language}>
          {t('sccgVersion', { version: catalogue.sccgVersion })}
        </p>
      )}
    </Section>
  );
}

/**
 * The pattern an instance names (T5, R36): its name, else its identifier,
 * else its copy's SACM id, with its version when it has one.
 */
export function instancePattern(instance: ElementInstance, t: T): string {
  const name = instance.name ?? instance.identifier ?? instance.package;
  return instance.version ? t('instanceOfVersion', { name, version: instance.version }) : name;
}

function ElementSection({
  details,
  revision,
  t,
  onText,
  marks,
  onUndo,
  onOpenAway,
  onOpenModule,
  terms,
  evidence,
  guidelines,
  language,
  languages,
  behind,
  second,
  onStatementLanguage,
  furtherDescriptions,
  moduleNames,
}: {
  details: ElementDetails;
  /** The revision the details are of. */
  revision: number;
  t: T;
  onText: OnText;
  marks: MarksShown;
  onUndo: OnUndo;
  onOpenAway: OnOpenAway;
  onOpenModule: OnOpenModule;
  terms: TermsShown;
  evidence: EvidenceShown;
  guidelines: GuidelinesShown;
  language: Language;
  /** The case's two languages and the others it holds (LG2, LG4). */
  languages: EditLanguages;
  /** Another node or line is selected, whose details are still being read ({@link behindSelection}). */
  behind: boolean;
  second?: SecondShown;
  /** The statement's language menu (#1307); absent where nothing is edited. */
  onStatementLanguage?: OnStatementLanguage;
  /** A node's further descriptions added, edited and removed (#1364); absent where nothing is edited. */
  furtherDescriptions?: FurtherDescriptionEdits;
  /** In a case of several modules, each module's identifier by its SACM id: the Module row (W105, #1359). */
  moduleNames?: ReadonlyMap<string, string> | null;
}) {
  // The statement's field in the second language, where a choice of it is
  // said (#1322): found as each render leaves the panel.
  const secondField = useRef<HTMLElement | null>(null);
  useLayoutEffect(() => {
    secondField.current = panel.current?.querySelector<HTMLElement>(`[data-testid="${SECOND_FIELD}"]`) ?? null;
  });
  // Until the details of the node selected come, the details shown stay,
  // inert: nothing in them can be focused, typed in or clicked, and their
  // texts are read-only. Dimmed once it has taken 300 ms, as an answer being
  // checked is said to be (RS10), so a quick read never flickers.
  const freshness = useFreshness(behind);
  // An away element (R19): it reads as a citation (R3). Its texts and marks
  // are the cited element's, shown here as values and changed there (W62,
  // MX4), where "Edit in" goes.
  const away = details.away;
  // A module or contract reference (R27, R28): its identifier is the
  // module's, changed by renaming the module (W69); its texts are its own.
  const reference = details.reference;
  const instance = details.instance;
  // A node of a pattern's copy (TP14): its texts, ball and participant text
  // shown as values, nothing offered that edits, files, proposes or asks for
  // a review. A details object without the field (an older core) is edited.
  const readOnly = !!details.editRefusal;
  // A file open read only (GF-1, AF-EDIT-126) is still reviewed (GM4), with
  // nothing proposed for it; a pattern's copy is not reviewed (TP14).
  const fileReadOnly = details.editRefusal === 'AF-EDIT-126';
  // Every text is written in the language its field is in (LG2, LG7): an
  // identifier is in none, and goes as English, which the core accepts.
  const heldElsewhereOnly = (texts: LangText | null | undefined) => onlyElsewhere(texts, languages);
  const set = (field: TextField) => (text: string, language: string = languages.english, onMade?: (revision: number) => void) =>
    onText(details.id, field, text, details.kind, undefined, language, onMade);
  // The ID and the name say a refusal at their field, which keeps what was
  // typed until it is changed or Escape puts the text back (#1300), when the
  // field says, as the refusal comes, that it will (`takes`); otherwise the
  // status line says it.
  const refusedAt = async (send: (onRefused: (code: string | null) => boolean) => Promise<TextOutcome>, takes: () => boolean): Promise<TextAnswer> => {
    let code: string | null | undefined;
    let taken = false;
    const outcome = await send((refused) => {
      code = refused;
      taken = takes();
      return taken;
    });
    // Not heard here, the refusal is the status line's.
    if (outcome !== 'refused' || code === undefined) return outcome;
    // With no code, the core did not answer: said at the field, never put back unsaid (#1812).
    return { outcome, reason: code === null ? t('textNotAnswered') : refusalText(code, details.kind, t), said: taken };
  };
  const setIdentifier = (text: string, takes: () => boolean, onMade: (revision: number) => void) =>
    refusedAt((onRefused) => onText(details.id, 'identifier', text, details.kind, undefined, languages.english, onMade, onRefused), takes);
  const setName = (text: string, language: string, onMade: (revision: number) => void, takes?: () => boolean) =>
    takes
      ? refusedAt((onRefused) => onText(details.id, 'name', text, details.kind, undefined, language, onMade, onRefused), takes)
      : onText(details.id, 'name', text, details.kind, undefined, language, onMade);
  // A term context's empty statement shows its term's definition, in the field's own language (T4).
  const definitionIn = (lang: string) => {
    const held = textFields(term?.definitionTexts, languages);
    return [held.english, held.second].find((field) => field?.writes === lang)?.text || undefined;
  };
  const term = details.term;
  // Each mark as its control asked for it, shown at once: the core answers
  // after the click, in its worker (P5) or the desktop's. Not applied, the
  // control shows the mark as it is; applied, the asked one until the
  // details are of the revision it made (`markingShown`).
  const [supportMarking, setSupportMarking] = useState<Marking<Support> | null>(null);
  const [publicMarking, setPublicMarking] = useState<Marking<boolean> | null>(null);
  const support = supportMarking && markingShown(supportMarking, details.id, revision) ? supportMarking.value : supportOf(details);
  // The same of the modules it is public in, where it may be in several (W107).
  const [publicInMarking, setPublicInMarking] = useState<Marking<boolean[]> | null>(null);
  const publicInPending = publicInMarking !== null && markingShown(publicInMarking, details.id, revision);
  const publicIn = publicInPending ? publicInMarking.value : details.publicIn.map((module) => module.public);
  const isPublic = publicMarking && markingShown(publicMarking, details.id, revision) ? publicMarking.value : details.public;
  useEffect(() => {
    const done = <V,>(now: Marking<V> | null) => (now && now.made !== null && !markingShown(now, details.id, revision) ? null : now);
    setSupportMarking(done);
    setPublicMarking(done);
    setPublicInMarking(done);
  }, [details, revision]);
  // What a mark changed besides what was clicked, said at its control (UT3)
  // until the next change, a press elsewhere or Escape.
  const [said, setSaid] = useState<Said | null>(null);
  const saidShown = said !== null && consequenceShown(said, details.id, revision) && !behind;
  useEffect(() => setSaid((now) => (now && (now.id !== details.id || revision > now.made) ? null : now)), [details.id, revision]);
  // The Support choice's radio that is checked: its popup is placed there, and Undo gives it the focus back.
  const supportGroup = useRef<HTMLDivElement>(null);
  const supportAnchor = useMemo<RefObject<HTMLElement | null>>(
    () => ({
      get current() {
        return supportGroup.current?.querySelector<HTMLElement>('input:checked') ?? supportGroup.current;
      },
    }),
    [],
  );
  const publicBox = useRef<HTMLInputElement>(null);
  // The group's last checkbox: its popup is placed under it, over none of
  // those it may have changed.
  const publicInBox = useRef<HTMLInputElement>(null);
  // What was asked of the group while an earlier mark was on its way.
  const publicInNext = useRef<{ id: string; at: number; to: boolean } | null>(null);
  const publicInId = useId();
  // A choice that clears its row's reason to be (a stale mark cleared, or a
  // node no longer public where it no longer could be) takes the row away:
  // the focus it had stays in the panel rather than falling to the page.
  const panel = useRef<HTMLDivElement>(null);
  const participantId = `${useId()}-participant`;
  const focusInMark = useRef(false);
  const markFocus = {
    onFocus: () => {
      focusInMark.current = true;
    },
    onBlur: (event: FocusEvent) => {
      if (event.relatedTarget !== null && !event.currentTarget.contains(event.relatedTarget as Node)) focusInMark.current = false;
    },
  };

  /** Asks for a mark, shown at once, and says what it changed besides when the core has made it. */
  const mark = <V,>(
    setMarking: (update: (now: Marking<V> | null) => Marking<V> | null) => void,
    value: V,
    run: () => Promise<MarkOutcome>,
    consequence: Omit<Said, 'id' | 'made'> | null,
  ) => {
    const asked: Marking<V> = { id: details.id, revision, value, made: null };
    setMarking(() => asked);
    setSaid(null);
    const answered = (made: number | null) => setMarking((now) => (now !== asked ? now : made !== null ? { ...asked, made } : null));
    const { id } = details;
    run().then(
      ({ outcome, revision: made }) => {
        answered(outcome === 'applied' ? made : null);
        if (consequence && outcome === 'applied' && made !== null) setSaid({ ...consequence, id, made });
      },
      () => answered(null),
    );
  };

  // Support (UT7, R1): one mark in place of the other is one edit of the
  // core (W26, W70), said at the choice and in the status line (UT3).
  const reasons = supportReasons(details, t);
  const chooseSupport = (to: Support) => {
    // Inert already; never sent for an element the user has left. While a
    // choice is on its way, the next would be asked from a mark the goal may
    // not have: it waits for the answer.
    if (behind || to === support || reasons[to] !== undefined) return;
    if (supportMarking !== null && supportMarking.id === details.id && supportMarking.made === null) return;
    const from = support;
    const { id, identifier } = details;
    const replaced =
      from !== 'none' && to !== 'none'
        ? { at: 'support' as const, text: (to === 'undeveloped' ? 'markedUndevelopedReplaced' : 'markedSupportedByContractReplaced') as MessageKey, values: { identifier } }
        : null;
    const run = () => {
      if (to === 'undeveloped') return marks.onUndeveloped(id, true, revision, identifier, from === 'contract', replaced !== null);
      if (to === 'contract') return marks.onContract(id, true, revision, identifier, from === 'undeveloped', replaced !== null);
      return from === 'undeveloped' ? marks.onUndeveloped(id, false, revision, identifier) : marks.onContract(id, false, revision, identifier, false);
    };
    mark(setSupportMarking, to, run, replaced);
  };
  // The arrow keys move through a radio group and check each option they
  // pass. Each is held, shown checked, and asked for only once the keys
  // rest, Enter or Space is pressed, or the focus leaves the choice: passing
  // an option is not an edit (UT7).
  const [held, setHeld] = useState<{ id: string; value: Support } | null>(null);
  const heldNow = useRef<{ id: string; value: Support } | null>(null);
  const arrowed = useRef(false);
  const resting = useRef<number | undefined>(undefined);
  const chosen = useRef(chooseSupport);
  chosen.current = chooseSupport;
  const settle = () => {
    window.clearTimeout(resting.current);
    // The choice before it is still on its way: held until it is answered.
    if (heldNow.current && supportMarking !== null && supportMarking.id === details.id && supportMarking.made === null) {
      resting.current = window.setTimeout(() => settled.current(), 200);
      return;
    }
    const choice = heldNow.current;
    heldNow.current = null;
    setHeld(null);
    if (choice && choice.id === details.id) chosen.current(choice.value);
  };
  const settled = useRef(settle);
  settled.current = settle;
  useEffect(() => {
    heldNow.current = null;
    setHeld(null);
    window.clearTimeout(resting.current);
  }, [details.id]);
  useEffect(() => () => window.clearTimeout(resting.current), []);
  const supportChanged = (to: Support) => {
    if (!arrowed.current) {
      // A click after the keys: it is the choice, not what they passed.
      window.clearTimeout(resting.current);
      heldNow.current = null;
      setHeld(null);
      return chooseSupport(to);
    }
    if (behind || reasons[to] !== undefined) return;
    heldNow.current = { id: details.id, value: to };
    setHeld(heldNow.current);
    window.clearTimeout(resting.current);
    resting.current = window.setTimeout(() => settled.current(), 800);
  };
  const supportKeys = {
    onKeyDown: (event: KeyboardEvent) => {
      if (event.key.startsWith('Arrow')) arrowed.current = true;
      else if ((event.key === 'Enter' || event.key === ' ') && heldNow.current) settle();
    },
    onKeyUp: () => {
      arrowed.current = false;
    },
    // Focus gone elsewhere, the (?) in the legend included, settles it; gone
    // nowhere (WebKit, on a press on another option), the click decides, or
    // the keys' rest does.
    onBlur: (event: FocusEvent) => {
      const to = event.relatedTarget as Element | null;
      if (heldNow.current && to !== null && !(event.currentTarget.contains(to) && to.matches('input[type=radio]'))) settle();
    },
  };
  const supportValue = held && held.id === details.id ? held.value : support;
  const stale = supportStale(details);
  const tip = supportTip(stale, details.kind === 'strategy');

  // Public (UT8, R2): set and cleared as from the node's menu (W67). The
  // first public mark of a module narrows it, the last shares it again
  // (MX16): said at the checkbox and in the status line (UT3).
  const publicOffer = away === null && !readOnly ? publicOffered(details, marks.modules) : null;
  const supportRow = !readOnly && supportShown(details);
  // Each address once, its name's first, read from each text as the canvas reads it.
  const textLinks = [...distinctAddresses(details.name ?? ''), ...distinctAddresses(details.statement ?? '')].filter(
    (link, index, all) => all.findIndex((each) => each.href === link.href) === index,
  );
  const publicRow = publicOffer !== null;
  useLayoutEffect(() => {
    if (!focusInMark.current) return;
    const lost = document.activeElement === null || document.activeElement === document.body;
    const target = panel.current;
    if (lost && target) {
      focusInMark.current = false;
      // Focusable only while it holds that focus: a click in the panel
      // still focuses what it lands on, or nothing.
      target.tabIndex = -1;
      target.focus();
      target.addEventListener('blur', () => target.removeAttribute('tabindex'), { once: true });
    }
  }, [supportRow, publicRow]);
  const setPublic = (to: boolean) => {
    if (behind || !publicOffer || publicOffer.refusal !== null || to === isPublic) return;
    const { id, identifier, kind } = details;
    // A mark asked for and not yet in the details is taken back by this one:
    // what it narrowed is shared again, or the other way round.
    const pending = isPublic !== details.public;
    const module = (to !== pending ? publicOffer.narrowing?.module : publicOffer.widening) ?? undefined;
    const cited = to && !pending && publicOffer.narrowing ? citerNames(publicOffer.narrowing.affected, t) : '';
    const references = (to && !pending && publicOffer.narrowing ? citerNames(publicOffer.narrowing.references, t) : '') || undefined;
    const changed =
      module === undefined
        ? null
        : {
            at: 'public' as const,
            text: (to ? (cited ? 'madePublicNarrowedCited' : 'madePublicNarrowed') : 'clearedPublicShared') as MessageKey,
            values: { identifier, module, names: cited },
            references,
          };
    mark(setPublicMarking, to, () => marks.onPublic(id, to, revision, identifier, kind, module, cited || undefined, changed !== null, undefined, references), changed);
  };
  /** Its mark set in the module at `at` of its `publicIn`, and so in those between or around (W107). */
  const setPublicIn = (at: number, to: boolean) => {
    const chosen = details.publicIn[at];
    // One asked for and not yet in the details is answered first, as what
    // this one would change is not known before: it is then made.
    if (publicInPending) {
      publicInNext.current = { id: details.id, at, to };
      return;
    }
    if (behind || !chosen || chosen.refusal !== null || to === chosen.public) return;
    const { id, identifier, kind } = details;
    const promotion = promotionOf(details.publicIn, at, to, t);
    const more = promotionSaid(promotion);
    const changed = more ? { at: 'public' as const, text: 'propertyPublicIn' as const, values: {}, promotion: { identifier, isPublic: to, promotion } } : null;
    mark(setPublicInMarking, publicAfter(details.publicIn, at, to), () => marks.onPublic(id, to, revision, identifier, kind, undefined, undefined, more, { module: chosen.module, promotion }), changed);
  };
  const makePublicInNext = useRef(setPublicIn);
  makePublicInNext.current = setPublicIn;
  useEffect(() => {
    const next = publicInNext.current;
    if (publicInPending || !next) return;
    publicInNext.current = null;
    if (next.id === details.id) makePublicInNext.current(next.at, next.to);
  }, [publicInPending, details]);
  const consequence = (at: Said['at'], anchor: RefObject<HTMLElement | null>) => (
    <Consequence
      open={saidShown && said?.at === at}
      anchor={anchor}
      action={said ? { label: t('undo'), onClick: () => onUndo(said.made) } : undefined}
      onDismiss={() => setSaid(null)}
    >
      {said?.at === at && (said.promotion ? promotionText(said.promotion.identifier, said.promotion.isPublic, said.promotion.promotion, t) : withReferences(t(said.text, said.values), said.references, t))}
    </Consequence>
  );

  return (
    <div ref={panel} data-testid="element-properties" inert={behind} aria-busy={behind || undefined} className={freshness === 'checking' ? 'af-behind' : undefined}>
      <Section title={t('sectionElement')}>
        {/* What it is, then as the element reads: its identifier, its name,
            then what it says. The SACM id is the file's own and is not
            shown: relationships name it, and it never changes. The fields
            are keyed by the element, so a draft never moves to another one. */}
        <div className="af-text-properties" key={details.id} {...{ [FIELDS_OF]: details.id }}>
          <LabelledRow label={t('propertyType')}>
            <p className="af-text-value" data-testid="element-type">
              {kindLabel(details, t)}
            </p>
          </LabelledRow>
          {/* A11: the confidence argument of an ACP, derived from the ACPs
              that name it or a goal above it. A node of the risk argument
              says nothing. */}
          {details.confidenceFor.length > 0 && (
            <LabelledRow label={t('propertyArgument')}>
              <p className="af-text-value" data-testid="element-confidence">
                {confidenceFor(details.confidenceFor, t)}
              </p>
            </LabelledRow>
          )}
          {/* An instance (T5, R36): the pattern its abstractForm names, by
              its name and version, and the element, shown in the pattern's
              diagram, read only (TP14). */}
          {instance && (
            <>
              <LabelledRow label={t('propertyPattern')} data-testid="element-instance">
                <p className="af-text-value">{instancePattern(instance, t)}</p>
              </LabelledRow>
              <LabelledRow label={t('propertyPatternElement')} data-testid="element-instance-element">
                <p className="af-text-value">
                  <ReferenceLink onClick={() => onOpenAway(instance.element, instance.package)} data-testid="element-instance-open">
                    {t('instanceElementOpen', { identifier: instance.elementIdentifier })}
                  </ReferenceLink>
                </p>
              </LabelledRow>
            </>
          )}
          {details.kind === 'choice' ? (
            <>
              {/* A choice (R37, W84): no identifier or name, only its label,
                  "m of n", and the bound that label says. In a case the
                  label is only removed (W65); in a pattern's copy it is read. */}
              {!readOnly && choiceLabelShown(details) === 'edit' && (
                <TextInLanguages
                  label={t('propertyChoiceLabel')}
                  texts={details.statementTexts}
                  languages={languages}
                  t={t}
                  of={revision}
                  what={textNamed('statement')}
                  waiting={behind}
                  onCommit={set('statement')}
                  hint={t('fieldHint')}
                  help={<HelpTip label={t('choiceLabelAbout')} text={t('choiceLabelTip')} data-testid="element-choice-label-tip" />}
                  data-testid="element-choice-label"
                />
              )}
              {!readOnly && choiceLabelShown(details) === 'edit' && heldElsewhereOnly(details.statementTexts) && (
                <div className="af-text-property" data-multiline="">
                  <div>
                    <Button onClick={() => !behind && onText(details.id, 'statement', '', details.kind, undefined, languages.english)} data-testid="element-choice-label-remove">
                      {t('removeLabel')}
                    </Button>
                  </div>
                </div>
              )}
              {!readOnly && choiceLabelShown(details) === 'remove' && (
                <LabelledRow label={t('propertyChoiceLabel')} data-testid="element-choice-label-case">
                  <p className="af-text-value">
                    {caseText(details.statement ?? '', shownLanguage(details.statementTexts))}
                    <HelpTip label={t('choiceLabelAbout')} text={t('multiplicityLabelCaseHint')} data-testid="element-choice-label-case-tip" />
                  </p>
                  <Button onClick={() => !behind && onText(details.id, 'statement', '', details.kind, undefined, languages.english)} data-testid="element-choice-label-remove">
                    {t('removeLabel')}
                  </Button>
                </LabelledRow>
              )}
              {readOnly && details.statement && (
                <TextInLanguages
                  label={t('propertyChoiceLabel')}
                  texts={details.statementTexts}
                  languages={languages}
                  t={t}
                  what={textNamed('statement')}
                  onCommit={set('statement')}
                  hint=""
                  readOnly
                  data-testid="element-choice-label-read"
                />
              )}
              <LabelledRow label={t('propertyChoiceBound')} data-testid="element-choice-bound">
                <p className="af-text-value">{details.choiceBound === null ? t('choiceBoundAny') : t('choiceBoundOf', { count: details.choiceBound })}</p>
              </LabelledRow>
            </>
          ) : away || readOnly ? (
            <>
              {/* A citation: what it repeats, and where that is edited (MX14).
                  A node of a pattern's copy: what the pattern says. */}
              <LabelledRow label={t('propertyId')}>
                <p className="af-text-value" data-mono="" data-testid="element-identifier">
                  {details.identifier}
                </p>
              </LabelledRow>
              {away && (
                <LabelledRow label={t('propertyModule')} data-testid="element-away">
                  <p className="af-text-value">
                    {away.file === null ? (
                      <ReferenceLink onClick={() => onOpenAway(away.cites, away.package)} data-testid="element-away-open">
                        {t('awayEditIn', { module: away.module })}
                      </ReferenceLink>
                    ) : (
                      // Of a linked file, read-only and not shown (SF3): named, not opened.
                      <span data-testid="element-away-file">{t('awayInFile', { module: away.module, file: away.file })}</span>
                    )}
                  </p>
                </LabelledRow>
              )}
              {/* A copy's module or contract reference, and the term a term
                  context names, as values: nothing opens from the copy. */}
              {readOnly && reference && (
                <LabelledRow label={t(details.kind === 'contractReference' ? 'propertyContract' : 'propertyModule')} data-testid="element-reference">
                  <p className="af-text-value" data-testid="element-reference-module">
                    {reference.identifier}
                  </p>
                </LabelledRow>
              )}
              {readOnly && term && (
                <LabelledRow label={t('propertyTerm')} data-testid="element-term">
                  <p className="af-text-value" lang={langOf(term.nameLanguage)}>
                    {term.name}
                  </p>
                </LabelledRow>
              )}
              {details.name && (
                <LabelledRow label={t('propertyName')}>
                  <p className="af-text-value" data-testid="element-name" lang={langOf(details.nameLanguage)}>
                    {details.name}
                  </p>
                </LabelledRow>
              )}
              {details.statement && (
                // Each language it holds, read only, with which the diagram shows (LG5).
                <TextInLanguages
                  label={t('propertyStatement')}
                  texts={details.statementTexts.values.length > 0 ? details.statementTexts : { values: [{ lang: null, text: details.statement }], shown: 0 }}
                  languages={languages}
                  t={t}
                  what={textNamed('statement')}
                  onCommit={set('statement')}
                  hint=""
                  multiline
                  readOnly
                  data-testid="element-statement"
                />
              )}
            </>
          ) : (
            <>
              <TextProperty
                label={t('propertyId')}
                value={details.identifier}
                of={revision}
                what={textNamed('identifier')}
                waiting={behind}
                onCommit={setIdentifier}
                errorLabel={t('severityError')}
                hint={reference ? t('referenceIdentifierHint') : t('fieldHint')}
                readOnly={reference !== null}
                mono
                data-testid="element-identifier"
              />
              {/* The module it is held in, in a case of several (W105,
                  #1359): what Move to Module… changes. */}
              {!reference && details.package && moduleNames?.has(details.package) && (
                <LabelledRow label={t('propertyModule')} data-testid="element-module">
                  <p className="af-text-value">{moduleNames.get(details.package)}</p>
                </LabelledRow>
              )}
              {/* A module reference: the module it names; a contract
                  reference: its contract module (R30). Each opens, unless the
                  view does not draw it (AF-VIEW-022). */}
              {reference && (
                <LabelledRow label={t(details.kind === 'contractReference' ? 'propertyContract' : 'propertyModule')} data-testid="element-reference">
                  <p className="af-text-value">
                    <span data-testid="element-reference-module">{reference.identifier}</span>{' '}
                    {reference.opens && (
                      <ReferenceLink onClick={() => onOpenModule(reference.names)} data-testid="element-reference-open">
                        {t(details.kind === 'contractReference' ? 'referenceOpenContract' : 'referenceOpenModule')}
                      </ReferenceLink>
                    )}
                  </p>
                </LabelledRow>
              )}
              {/* A term context (T4): the term it names. While a text of its
                  own is empty, the term's is drawn, and the field shows it. */}
              {term && (
                <LabelledRow label={t('propertyTerm')} data-testid="element-term">
                  <p className="af-text-value">
                    <ReferenceLink onClick={() => terms.onOpen(term.id)}>{caseText(term.name, term.nameLanguage)}</ReferenceLink>
                  </p>
                </LabelledRow>
              )}
              <NameInLanguages
                // Keyed by the element, so a draft or a popup never moves to another.
                key={details.id}
                label={t('propertyName')}
                holds={details.id}
                what={textNamed('name')}
                name={details.name}
                nameLanguage={details.nameLanguage}
                languages={languages}
                t={t}
                revision={revision}
                waiting={behind}
                onCommit={setName}
                onUndo={onUndo}
                hint={term ? `${t('fieldHint')} ${t('termContextHint')}` : t('fieldHint')}
                placeholder={term?.name}
                data-testid="element-name"
              />
              <TextInLanguages
                label={t('propertyStatement')}
                texts={details.statementTexts}
                languages={languages}
                t={t}
                of={revision}
                what={textNamed('statement')}
                waiting={behind}
                onCommit={set('statement')}
                hint={term ? `${t('statementHint', { apply: applyShortcut() })} ${t('termContextHint')}` : t('statementHint', { apply: applyShortcut() })}
                placeholder={term ? definitionIn : undefined}
                multiline
                languageMenu={
                  onStatementLanguage && !behind
                    ? { onAction: (source, action, shownNow) => onStatementLanguage(details.id, details.kind, source, action, shownNow), onUndo, revision }
                    : undefined
                }
                data-testid="element-statement"
              />
              {second && (
                <Consequence
                  open={second.chosen !== null && languages.second !== null}
                  anchor={secondField}
                  action={{ label: t('undo'), onClick: second.onUndo }}
                  onDismiss={second.onDismiss}
                >
                  {second.chosen !== null && t('secondLanguageChosen', { language: languageName(second.chosen.language, language) })}
                </Consequence>
              )}
            </>
          )}
          {/* The web addresses drawn in its name and description, which open
              from here as from the canvas (CS6; DATUM's Diagram canvas, "An
              address out of the product"). */}
          {textLinks.length > 0 && (
            <AddressLinks links={textLinks} opener={evidence.opener} t={t} data-under="prose" aria-label={t('textLinks')} data-testid="text-links" />
          )}
          {/* Its descriptions after the statement (#1364): here only, never
              on the diagram (T3, the 9 December rule); read only where its
              texts are not edited here. Keyed by the element as the
              fields around it are. */}
          <FurtherDescriptions
            key={details.id}
            details={details}
            revision={revision}
            languages={languages}
            t={t}
            behind={behind}
            edits={readOnly || away || details.kind === 'choice' ? undefined : furtherDescriptions}
          />
          {/* The ball on the line into it (R18), set from the line's menu
              (W55); a solid ball's label is typed here and on the line (W56, #1579). */}
          {details.multiplicity && (
            <LabelledRow label={t('propertyMultiplicity')} data-testid="element-multiplicity">
              <p className="af-text-value">{t(details.multiplicity === 'many' ? 'multiplicityMany' : 'multiplicityOptional')}</p>
            </LabelledRow>
          )}
          <div className="af-contents" {...{ [LABEL_OF]: details.id }}>
            <MultiplicityLabel details={details} revision={revision} languages={languages} t={t} behind={behind} onText={onText} />
          </div>
          {/* A pattern's own text about the element (GSN v3 §1:3.4.6; R33,
              W78): set in a pattern file only; a case shows one a file holds. */}
          {details.participantRefusal === null ? (
            <TextInLanguages
              label={t('propertyParticipant')}
              texts={details.participantTexts}
              languages={languages}
              t={t}
              of={revision}
              what={textNamed('participant')}
              waiting={behind}
              onCommit={set('participant')}
              hint={t('statementHint', { apply: applyShortcut() })}
              help={<HelpTip label={t('participantAbout')} text={t('participantTip')} data-testid="element-participant-tip" />}
              multiline
              data-testid="element-participant"
            />
          ) : textFields(details.participantTexts, languages).tagged ? (
            <TextInLanguages
              label={t('propertyParticipant')}
              texts={details.participantTexts}
              languages={languages}
              t={t}
              what={textNamed('participant')}
              onCommit={set('participant')}
              hint=""
              help={<HelpTip label={t('participantAbout')} text={t('participantTip')} data-testid="element-participant-tip" />}
              multiline
              readOnly
              data-testid="element-participant-case"
            />
          ) : (
            details.participant && (
              <div className="af-text-property datum-field" role="group" aria-labelledby={participantId} data-multiline="" data-help="" data-testid="element-participant-case">
                <FieldLabelRow>
                  <span className="af-text-label" id={participantId}>
                    {t('propertyParticipant')}
                  </span>
                  <HelpTip label={t('participantAbout')} text={t('participantTip')} data-testid="element-participant-tip" />
                </FieldLabelRow>
                <p className="af-text-value" data-prose="" lang={langOf(shownLanguage(details.participantTexts))}>
                  {details.participant}
                </p>
              </div>
            )
          )}
          {/* Support (UT7, R1): only a Strategy, or a Goal of the module, with no support
              of its own, or with a mark out of date, which is cleared here. */}
          {supportRow && (
            <div className="af-text-property" data-testid="element-support" {...markFocus}>
              <div ref={supportGroup} className="af-support" {...supportKeys}>
                {/* The (?) is DATUM's, after the shown legend and out of the group's name. Its 24px target ends on
                    the segments' top edge, as DATUM hangs it: both are 24px, so 2.5.8 holds by size (#1292, #1395). */}
                <SegmentedControl<Support>
                  legend={t('support')}
                  showLegend
                  toggletip={<HelpTip label={t(tip.label)} text={t(tip.text)} tone={tip.tone} warningLead={t('warningLead')} data-testid="element-support-tip" />}
                  value={supportValue}
                  onChange={supportChanged}
                  options={[
                    { value: 'none', label: t('supportNone'), unavailable: reasons.none },
                    { value: 'undeveloped', label: t('undeveloped'), unavailable: reasons.undeveloped },
                    // Only a goal's support comes by contract (GSN v3 Table 1:4-1).
                    ...(details.kind === 'goal' ? [{ value: 'contract' as const, label: t('supportByContract'), unavailable: reasons.contract }] : []),
                  ]}
                />
                {/* At the choice; F6 reaches its Undo. */}
                {consequence('support', supportAnchor)}
              </div>
            </div>
          )}
          {/* Public in: a checkbox for its own module and each around it, where
              that is held in others (W107, #1361). */}
          {publicOffer && details.publicIn.length > 1 && (
            <div className="af-text-property" data-testid="element-public-in" {...markFocus}>
              <div className="af-public-in" role="group" aria-labelledby={publicInId}>
                <FieldLabelRow>
                  <span className="af-text-label" id={publicInId}>
                    {t('propertyPublicIn')}
                  </span>
                  <HelpTip label={t('publicInAbout')} text={t('publicInTip')} data-testid="element-public-in-tip" />
                </FieldLabelRow>
                {details.publicIn.map((module, index) => (
                  <Checkbox
                    key={module.module}
                    label={module.identifier}
                    checked={publicIn[index] ?? false}
                    unavailable={module.refusal !== null}
                    reason={module.refusal === null ? undefined : reasonPhrase(module.refusal, details.kind, t, citerNames(module.citedBy, t))}
                    ref={index === details.publicIn.length - 1 ? publicInBox : undefined}
                    onChange={(event) => setPublicIn(index, event.target.checked)}
                    data-testid={`element-public-in-${module.module}`}
                  />
                ))}
                {consequence('public', publicInBox)}
              </div>
            </div>
          )}
          {/* Public (UT8, R2): where the node's menu offers it. */}
          {publicOffer && details.publicIn.length < 2 && (
            <div className="af-text-property" data-testid="element-public" {...markFocus}>
              <div className="af-mark-row">
                <Checkbox
                  ref={publicBox}
                  label={t('propertyPublic')}
                  checked={isPublic}
                  unavailable={publicOffer.refusal !== null}
                  reason={publicOffer.refusal === null ? undefined : reasonPhrase(publicOffer.refusal, details.kind, t, citerNames(publicOffer.citedBy, t))}
                  onChange={(event) => setPublic(event.target.checked)}
                />
                {consequence('public', publicBox)}
                <HelpTip label={t('publicAbout')} text={t('publicTip')} data-testid="element-public-tip" />
              </div>
            </div>
          )}
          {/* What the view says of it: not edited here. */}
          {details.codes.length > 0 && (
            <LabelledRow label={t('propertyCodes')}>
              <p className="af-text-value" data-mono="" data-testid="element-codes">
                {/* Each code with the comma after it, which stays on its line (codeList.ts). */}
                {codePieces(details.codes.map((code) => code.code)).map((piece, index) => (
                  <Fragment key={index}>
                    {index > 0 && ' '}
                    <span className="af-code">{piece}</span>
                  </Fragment>
                ))}
              </p>
            </LabelledRow>
          )}
        </div>
      </Section>
      {!readOnly && evidence.row && evidence.row.id === details.id && <EvidenceSection row={evidence.row} rows={evidence.rows} revision={evidence.revision} onLocation={evidence.onLocation} onArtifact={evidence.onArtifact} onCite={evidence.onCite} onShowEvidence={evidence.onShowEvidence} onStopCiting={evidence.onStopCiting} onCovers={evidence.onCovers} onAddCovered={evidence.onAddCovered} onUndo={onUndo} opener={evidence.opener} waiting={behind} languages={languages} t={t} />}
      {terms.terms && terms.terms.length > 0 && <TermsSection {...terms} terms={terms.terms} details={details} behind={behind} t={t} />}
      {(!readOnly || fileReadOnly) && (
        <ReviewSection details={details} guidelines={guidelines} t={t} language={language} proposeReason={fileReadOnly ? t('AF-EDIT-126') : undefined} />
      )}
    </div>
  );
}

/**
 * A label (a choice's, a ball's) whose text is held only in a third
 * language (an untagged one alone is read as English, #1307): its two fields
 * are empty, so it is removed by a button, as a case removes one, the bound
 * it says with it (LG1, W56, W84).
 */
function onlyElsewhere(texts: LangText | null | undefined, languages: EditLanguages): boolean {
  if (languagesUnknown(languages)) return false;
  const fields = textFields(texts, languages);
  return fields.english.text === '' && (fields.second?.text ?? '') === '' && fields.others.some((row) => row.text !== '');
}

/** On what holds a ball's label, with the id of the element it is of. */
const LABEL_OF = 'data-multiplicity-label-of';

/**
 * A ball's label can go with the control that has the focus: Remove label
 * in a case, or Undo of the ball from its (?). The focus then goes to the
 * panel's first section, not to the page's start (WCAG 2.4.3, #1579).
 */
function useFocusAfterLabel(selected: string | null) {
  const held = useRef<{ control: Element; selected: string | null } | null>(null);
  const now = useRef(selected);
  useEffect(() => {
    const focused = ({ target }: globalThis.FocusEvent) => {
      held.current = target instanceof Element && target.closest(`[${LABEL_OF}]`) ? { control: target, selected: now.current } : null;
    };
    document.addEventListener('focusin', focused);
    return () => document.removeEventListener('focusin', focused);
  }, []);
  useLayoutEffect(() => {
    now.current = selected;
    const before = held.current;
    if (!before || before.control.isConnected) return;
    held.current = null;
    if (before.selected !== selected || (document.activeElement !== null && document.activeElement !== document.body)) return;
    document.querySelector<HTMLElement>('[data-testid="element-properties"] button[aria-expanded], [data-testid="relationship-properties"] button[aria-expanded]')?.focus();
  });
}

/**
 * A solid ball's label (W56), of the element below the line, which records
 * it: shown with that element, and with its line (#1579), as the one field.
 * Typed in a pattern file; in a case only removed (W65); in a pattern's copy
 * and a file open read only it is read. Nothing for a hollow ball or none.
 */
function MultiplicityLabel({
  details,
  revision,
  languages,
  t,
  behind,
  onText,
}: {
  details: ElementDetails;
  revision: number | undefined;
  languages: EditLanguages;
  t: T;
  behind: boolean;
  onText: OnText;
}) {
  // The status says that a label marks its element uninstantiated (PT6); a
  // choice's mark is its ball's and not drawn (W91), so it is not said.
  const set = (text: string, language: string, onMade?: (revision: number) => void) =>
    onText(details.id, 'multiplicityLabel', text, details.kind, !details.uninstantiated && details.kind !== 'choice' && text.trim() !== '' ? details.identifier : undefined, language, onMade);
  const remove = (
    <Button onClick={() => !behind && onText(details.id, 'multiplicityLabel', '', details.kind, undefined, languages.english)} data-testid="element-multiplicity-label-remove">
      {t('removeLabel')}
    </Button>
  );
  if (details.editRefusal) {
    return details.multiplicity === 'many' && details.multiplicityLabel ? (
      <TextInLanguages
        label={t('propertyMultiplicityLabel')}
        texts={details.multiplicityLabelTexts}
        languages={languages}
        t={t}
        what={textNamed('multiplicity label')}
        onCommit={set}
        hint=""
        readOnly
        data-testid="element-multiplicity-label-read"
      />
    ) : null;
  }
  const shown = labelShown(details);
  if (shown === null) return null;
  if (shown === 'remove') {
    return (
      <LabelledRow label={t('propertyMultiplicityLabel')} data-testid="element-multiplicity-label-case">
        <p className="af-text-value">
          {caseText(details.multiplicityLabel ?? '', shownLanguage(details.multiplicityLabelTexts))}
          <HelpTip label={t('multiplicityLabelAbout')} text={t('multiplicityLabelCaseHint')} data-testid="element-multiplicity-label-tip" />
        </p>
        {remove}
      </LabelledRow>
    );
  }
  return (
    <>
      <TextInLanguages
        label={t('propertyMultiplicityLabel')}
        texts={details.multiplicityLabelTexts}
        languages={languages}
        t={t}
        of={revision}
        what={textNamed('multiplicity label')}
        waiting={behind}
        onCommit={set}
        hint={t('multiplicityLabelHint')}
        help={<HelpTip label={t('multiplicityLabelAbout')} text={t('multiplicityLabelTip')} data-testid="element-multiplicity-label-tip" />}
        data-testid="element-multiplicity-label"
      />
      {onlyElsewhere(details.multiplicityLabelTexts, languages) && (
        <div className="af-text-property" data-multiline="">
          <div>{remove}</div>
        </div>
      )}
    </>
  );
}

/** Whether a line's description has a field: where it can be written, or there is one to read (W109). */
function descriptionShown(line: Extract<Details, { type: 'relationship' }>['relationship']): boolean {
  return line.descriptionRefusal === null || line.descriptionTexts.values.length > 0;
}

function RelationshipSection({
  selected,
  t,
  onText,
  languages,
  behind,
  onClearDeclaration,
  openLine,
  onOpenLine,
}: {
  selected: Extract<Details, { type: 'relationship' }>;
  t: T;
  onText: OnText;
  languages: EditLanguages;
  /** Another node or line is selected, whose details are still being read ({@link behindSelection}). */
  behind: boolean;
  onClearDeclaration?: OnClearDeclaration;
  /** The line whose section was last open, kept while its details are fetched again after an edit. */
  openLine: string | null;
  onOpenLine: (line: string | null) => void;
}) {
  const none = t('propertyNone');
  const freshness = useFreshness(behind);
  const details = selected.relationship;
  const { from, to } = lineEnds(selected, t);
  const ball = selected.edge.multiplicity ?? null;
  const below = selected.below ?? null;
  const ballWords = ball && t(ball.kind === 'many' ? 'multiplicityMany' : 'multiplicityOptional');
  const ends = (list: RelationshipEnd[]) => (list.length > 0 ? list.map((end) => endLabel(end, t)).join(t('listSeparator')) : null);
  // #940: the declaration GSN draws no notation for (E6, AF-VIEW-008),
  // shown here and cleared here (W89). Asserted is the default, cleared
  // already; a defeated or cited one is refused, and says why.
  const declaration = details.declaration;
  const declared = (declaration !== null && declaration !== 'asserted') || details.replaced !== null;
  const clearOffered = declaration !== null && declaration !== 'asserted' && onClearDeclaration !== undefined && selected.revision !== undefined;
  const [asking, setAsking] = useState(false);
  const clearButton = useRef<HTMLButtonElement>(null);
  // Another line selected, or another revision: the question is not carried to it.
  useEffect(() => setAsking(false), [details.id, selected.revision]);
  // The line as a refusal names it: the node its lines leave, and those they go to.
  // A GSN Metamodel line left as read with more than one conclusion is named by each (#1027).
  const upper = details.reasoning ?? details.target;
  const uppers = details.reasoning ? [details.reasoning] : details.target ? [details.target, ...details.otherTargets] : [];
  const lineName = upper
    ? heldLineName({ from: uppers.map((end) => end.identifier ?? end.id).join(t('listSeparator')), to: details.sources.map((end) => end.identifier ?? end.id) }, t)
    : details.id;
  return (
    // Another selection's details, until its own come, are inert, as an element's are.
    <div data-testid="relationship-properties" inert={behind} aria-busy={behind || undefined} className={freshness === 'checking' ? 'af-behind' : undefined}>
      {/* The line that is selected, as its arrow points. */}
      <Section title={t('sectionConnection')}>
        {below ? (
          <div className="af-text-properties" data-testid="connection">
            {/* One grid with the field, so the values share its column. */}
            <LabelledRow label={t('propertyType')}>
              <p className="af-text-value">{t(RELATIONSHIPS[details.kind])}</p>
            </LabelledRow>
            <LabelledRow label={t('propertyFrom')}>
              <p className="af-text-value datum-mono">{from}</p>
            </LabelledRow>
            <LabelledRow label={t('propertyTo')}>
              <p className="af-text-value datum-mono">{to}</p>
            </LabelledRow>
            {ballWords && (
              <LabelledRow label={t('propertyMultiplicity')}>
                <p className="af-text-value">{ballWords}</p>
              </LabelledRow>
            )}
            {/* The solid ball's label, the node below's own field (#1579): its
                draft is that node's, whichever of the two is selected. */}
            <div className="af-contents" key={below.id} {...{ [FIELDS_OF]: below.id, [LABEL_OF]: below.id }} data-testid="line-multiplicity-label">
              <MultiplicityLabel details={below} revision={selected.revision} languages={languages} t={t} behind={behind} onText={onText} />
            </div>
          </div>
        ) : (
          <PropertyGrid data-values="text" className="af-properties" data-testid="connection">
            <PropertyRow label={t('propertyType')} value={t(RELATIONSHIPS[details.kind])} />
            <PropertyRow label={t('propertyFrom')} value={from} mono />
            <PropertyRow label={t('propertyTo')} value={to} mono />
            {/* GSN's ball on the line (E13): the node below records it, and
                its menu sets it (W55). */}
            {ballWords && <PropertyRow label={t('propertyMultiplicity')} value={ballWords} />}
            {ball?.label && <PropertyRow label={t('propertyMultiplicityLabel')} value={ball.label.text} />}
          </PropertyGrid>
        )}
      </Section>
      {/* The SACM relationship it is drawn for, which may have other lines too. Its ends are named as SACM names them.
          GSN is what the user works in, so it starts closed; but open for a line declared other than asserted,
          or described, which is shown nowhere else (#940, #1603). */}
      <Section
        key={details.id}
        title={t('sectionRelationship')}
        defaultOpen={declared || details.descriptionTexts.values.length > 0 || openLine === details.id}
        onOpenChange={(open) => onOpenLine(open ? details.id : null)}
      >
        <PropertyGrid data-values="text" className="af-properties" data-testid="sacm-relationship">
          <PropertyRow label={t('propertySacmClass')} value={details.class} mono />
          <PropertyRow label={t('propertySacmId')} value={details.id} mono />
          <PropertyRow label={t('propertyName')} value={details.name} missingLabel={none} />
          {/* A GSN Metamodel line left as read with more than one conclusion tells each as a target (GF-1). */}
          <PropertyRow label={t('propertyTarget')} value={details.target && ends([details.target, ...details.otherTargets])} missingLabel={none} mono />
          <PropertyRow label={t('propertySources')} value={ends(details.sources)} missingLabel={none} mono />
          {details.reasoning && <PropertyRow label={t('propertyReasoning')} value={endLabel(details.reasoning, t)} mono />}
          {declaration && (
            <PropertyRow
              label={t('propertyDeclaration')}
              value={
                <>
                  {declarationWords(declaration, t)}
                  <HelpTip label={t('propertyDeclarationAbout')} text={t('propertyDeclarationTip')} data-testid="line-declaration-tip" />
                </>
              }
              data-testid="line-declaration"
            />
          )}
          {details.replaced && <PropertyRow label={t('propertyDeclarationReplaced')} value={declarationWords(details.replaced, t)} data-testid="line-declaration-replaced" />}
          {details.isAbstract && <PropertyRow label={t('propertyLineAbstract')} value={t('propertyYes')} />}
          {details.cited && <PropertyRow label={t('propertyLineCited')} value={t('propertyYes')} />}
          {details.codes.length > 0 && (
            <PropertyRow label={t('propertyCodes')} value={codeList(details.codes.map((code) => code.code))} mono />
          )}
        </PropertyGrid>
        {clearOffered && (
          <div className="af-line-declaration-clear">
            <Button
              ref={clearButton}
              unavailable={details.clearRefusal !== null}
              reason={details.clearRefusal !== null ? reasonPhrase(details.clearRefusal, null, t) : undefined}
              onClick={() => setAsking(true)}
              data-testid="line-declaration-clear"
            >
              {t('clearDeclaration')}
            </Button>
            <Consequence
              open={asking}
              anchor={clearButton}
              confirm={{
                label: t('clearDeclaration'),
                keepLabel: t('clearDeclarationKeep'),
                onConfirm: () => {
                  setAsking(false);
                  if (selected.revision === undefined || !upper) return;
                  onClearDeclaration?.(
                    details.id,
                    selected.revision,
                    { from: upper.identifier ?? upper.id, to: details.sources.map((end) => end.identifier ?? end.id), declaration },
                    upper.id,
                  );
                },
              }}
              onDismiss={() => setAsking(false)}
            >
              {asking && t('clearDeclarationConsequence', { line: lineName, declaration: declarationWords(declaration, t) })}
            </Consequence>
          </div>
        )}
        {/* What the file says of the line (W109, #1603), drawn nowhere: the fields a node's statement uses. */}
        {descriptionShown(details) && (
          <div className="af-text-properties" key={details.id} {...{ [FIELDS_OF]: details.id }}>
            <TextInLanguages
              label={t('propertyLineDescription')}
              texts={details.descriptionTexts}
              languages={languages}
              t={t}
              of={selected.revision}
              what={textNamed('description')}
              waiting={behind}
              onCommit={(text, language, onMade) => onText(details.id, 'statement', text, null, undefined, language, onMade)}
              hint={t('statementHint', { apply: applyShortcut() })}
              multiline
              readOnly={details.descriptionRefusal !== null}
              data-testid="line-description"
            />
          </div>
        )}
      </Section>
    </div>
  );
}

/**
 * A line of the architecture view (#1684), read only as the view is (CA13):
 * what runs from one module to the other, what runs back, and the
 * interfaces of each that it goes through (CA11).
 */
function ModuleLineSection({ line, t, behind }: { line: ModuleLine; t: T; behind: boolean }) {
  const freshness = useFreshness(behind);
  const { from, to, forward, backward } = line;
  const way = (relation: ModuleRelation, start: ModuleLineEnd, end: ModuleLineEnd, testId: string) => (
    <PropertyGrid data-values="text" className="af-properties" data-testid={testId}>
      <PropertyRow label={t('propertyType')} value={t(MODULE_RELATIONS[relation])} />
      <PropertyRow label={t('propertyFrom')} value={start.identifier} mono />
      <PropertyRow label={t('propertyTo')} value={end.identifier} mono />
    </PropertyGrid>
  );
  const through = [from, to].filter((end) => end.interfaces.length > 0);
  return (
    <div data-testid="module-line-properties" inert={behind} aria-busy={behind || undefined} className={freshness === 'checking' ? 'af-behind' : undefined}>
      <Section title={t('sectionConnection')}>{way(forward, from, to, 'connection')}</Section>
      {backward && <Section title={t('sectionConnectionBack')}>{way(backward, to, from, 'connection-back')}</Section>}
      {through.length > 0 && (
        <Section title={t('sectionLineInterfaces')}>
          <PropertyGrid data-values="text" className="af-properties" data-testid="line-interfaces">
            {through.map((end) => (
              <PropertyRow key={end.id} label={end.identifier} value={end.interfaces.join(t('listSeparator'))} mono />
            ))}
          </PropertyGrid>
        </Section>
      )}
    </div>
  );
}

export function ElementProperties({
  details,
  selected,
  t,
  onText,
  marks,
  onUndo,
  onOpenAway,
  onOpenModule,
  terms,
  evidence,
  guidelines,
  language,
  languages,
  languageView,
  onClearDeclaration,
  second,
  onStatementLanguage,
  furtherDescriptions,
  shownPackage,
  moduleNames,
}: {
  details: Details | null;
  /** What is selected: details of another element are shown, inert, until its own come. */
  selected: string | null;
  t: T;
  onText: OnText;
  /** How the support marks of a Goal or a Strategy and a node's public mark are set, and where they are offered. */
  marks: MarksShown;
  onUndo: OnUndo;
  /** Shows the diagram of the package `pkg` with the element `cites` selected: "Edit in {module}". */
  onOpenAway: OnOpenAway;
  /** Shows the diagram of a module a module reference names: "Open module". */
  onOpenModule: OnOpenModule;
  /** The terms the selected element's statement uses. */
  terms: TermsShown;
  /** The selected Solution's evidence, and its location. */
  evidence: EvidenceShown;
  /** The SCCG catalogue, for the selected node's profile (SG5). */
  guidelines: GuidelinesShown;
  language: Language;
  /** The case's two languages and the others it holds (LG2, LG4); English alone when not given. */
  languages?: EditLanguages | null;
  /** The language its texts are shown in (#1454): a field for each language of each text when not given. */
  languageView?: LanguageView;
  /** Clears a selected line's declaration (W89, #940); absent where nothing is edited. */
  onClearDeclaration?: OnClearDeclaration;
  /** The case's second language: a choice said at its field (#1322). */
  second?: SecondShown;
  /** The statement's language menu (#1307); absent where nothing is edited. */
  onStatementLanguage?: OnStatementLanguage;
  /** A node's further descriptions added, edited and removed (#1364); absent where nothing is edited. */
  furtherDescriptions?: FurtherDescriptionEdits;
  /** With nothing selected: the module, contract module or case whose diagram is open (#1358); null for none. */
  shownPackage?: PackageShown | null;
  /** In a case of several modules, each module's identifier by its SACM id (W105, #1359). */
  moduleNames?: ReadonlyMap<string, string> | null;
}) {
  useFocusAfterLabel(selected);
  // A cleared declaration's section stays open: the details come again
  // after the edit, and the section with them (#940).
  const [openLine, setOpenLine] = useState<string | null>(null);
  // The switch stays as the element shown changes, and while its details are read.
  const inLanguage = (shown: ReactNode, switchShown = true) => (
    <LanguageViewContext.Provider value={languageView ?? null}>
      {switchShown && languageView && languages && <LanguageSwitch view={languageView} languages={languages} t={t} />}
      {shown}
    </LanguageViewContext.Provider>
  );
  if (!details) {
    if (selected === null && shownPackage) return inLanguage(<PackageProperties shown={shownPackage} languages={languages ?? LANGUAGES_UNKNOWN} t={t} />);
    // Selected, and its details still being read: nothing is said yet (#1684).
    if (selected !== null) return <div aria-busy="true" />;
    return <p className="datum-meta af-dock-empty">{t('elementPropertiesEmpty')}</p>;
  }
  if (details.type === 'none') {
    if (behindSelection(details, selected)) return <div aria-busy="true" />;
    return <p className="datum-meta af-dock-empty">{t(details.failed ? 'elementPropertiesUnread' : 'elementPropertiesNone')}</p>;
  }
  if (details.type === 'moduleLine') return <ModuleLineSection line={details.line} t={t} behind={behindSelection(details, selected)} />;
  return details.type === 'element' ? inLanguage(
    <ElementSection
      details={details.element}
      revision={details.revision}
      t={t}
      onText={onText}
      marks={marks}
      onUndo={onUndo}
      onOpenAway={onOpenAway}
      onOpenModule={onOpenModule}
      terms={terms}
      evidence={evidence}
      guidelines={guidelines}
      language={language}
      languages={languages ?? LANGUAGES_UNKNOWN}
      behind={behindSelection(details, selected)}
      second={second}
      onStatementLanguage={onStatementLanguage}
      furtherDescriptions={furtherDescriptions}
      moduleNames={moduleNames}
    />,
  ) : (
    inLanguage(
      <RelationshipSection
        selected={details}
        t={t}
        onText={onText}
        languages={languages ?? LANGUAGES_UNKNOWN}
        behind={behindSelection(details, selected)}
        onClearDeclaration={onClearDeclaration}
        openLine={openLine}
        onOpenLine={setOpenLine}
      />,
      // The switch is with a line's texts of the case: its ball's label, and its description (W109).
      Boolean(details.below && labelShown(details.below) !== null) || descriptionShown(details.relationship),
    )
  );
}
