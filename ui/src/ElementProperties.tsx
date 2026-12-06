// The Element Properties panel: what the selected node or connection is, read
// from the core (`element(id)`, `relationship(id)`). An element's identifier,
// name and description are edited here; each change is a command of the core.
// The terms its description uses are listed, each opening the term in the
// Glossary (L6): the keyboard's way to them, where the canvas underlines them.
// Each can be added as a Context of the element (L7), or shows the Context it
// is already. A Solution's locations are given, changed and cleared here
// (EV10 of the evidence plan; W45, W46).

import { Fragment, useEffect, useRef, useState } from 'react';
import type { ArtifactField, DiagramEdge, EdgeKind, ElementDetails, EvidenceRow, GlossaryTerm, Guidelines, NodeKind, Problem, RelationshipDetails, RelationshipEnd, ReviewFinding, ReviewMark, ReviewProposal, TextField } from './core/Core';
import { passStanding, standingText } from './PacketDialog';
import { citesText } from './EvidencePanel';
import { Button, Checkbox, Consequence, HelpTip, PropertyGrid, PropertyRow, ReferenceLink, Section } from './design';
import { refusalText } from './addMenu';
import { definitionOf } from './terms';
import { isMessageKey, type Language, type MessageKey } from './i18n/messages';
import { roleText } from './GuidelinesPanel';
import { proposalSummary, type TermName } from './proposalWords';
import { wordProblem } from './i18n/problems';
import { TextProperty } from './TextProperty';
import type { TextOutcome } from './textDraft';
import { applyShortcut } from './shortcuts';
import { labelShown } from './patternEditor';
import { useFreshness } from './checking';
import { checkingClass } from './CheckingNote';

/** Sets a text of the element `id`, of kind `about`, and answers what the core made of it. */
/**
 * Sets a text of the element. `marks`, the element's identifier, when the
 * text also marks it uninstantiated: a solid ball's label on an element not
 * yet marked (PT6), which the status says.
 */
export type OnText = (id: string, field: TextField, text: string, about: NodeKind, marks?: string) => Promise<TextOutcome>;

/** What the core made of an undeveloped mark: applied, at the revision it made; or not. */
export interface MarkOutcome {
  outcome: TextOutcome;
  /** The revision the mark made, when it was applied. */
  revision: number | null;
}

/** Marks the Goal `id` undeveloped, or clears the mark, as asked at `revision`, and answers what the core made of it. */
export type OnUndeveloped = (id: string, undeveloped: boolean, revision: number, identifier: string, wasContract?: boolean) => Promise<MarkOutcome>;

/** Takes back the edit that made `revision`, if it is still the last one once the edits on their way are answered. */
export type OnUndo = (revision: number) => unknown;

/** A mark the undeveloped checkbox replaced on the element `id`, by the edit that made `made`. */
export interface Replaced {
  id: string;
  identifier: string;
  made: number;
}

/**
 * Whether what the checkbox replaced is still said beside it, over the
 * details of `id` at `revision`: once they are of the revision it made, and
 * until the next change.
 */
export function consequenceShown(replaced: Replaced, id: string, revision: number): boolean {
  return replaced.id === id && replaced.made === revision;
}

/** The undeveloped mark the checkbox asked for, of the element `id` at the revision `revision`. */
export interface Marking {
  id: string;
  revision: number;
  undeveloped: boolean;
  /** The revision the mark made, once the core has applied it; null until it answers. */
  made: number | null;
}

/**
 * Whether the checkbox still shows the mark it asked for, over the details of
 * `id` at `revision`: until the core answers, and once applied, until the
 * details are of the revision the mark made. Details of a revision before
 * it, as of a text left by the same click, which is applied first, may come
 * after the answer and still show the mark as it was.
 */
export function markingShown(marking: Marking, id: string, revision: number): boolean {
  if (marking.id !== id) return false;
  return marking.made === null || (revision >= marking.revision && revision < marking.made);
}

/**
 * Whether the details shown are of an element no longer selected: another
 * node or line was selected, and its details are still being read, behind a
 * long check in the core (#737). Until they come, nothing in the panel is
 * acted on: what is typed or clicked there would change the element shown,
 * not the one the user has just chosen.
 */
export function behindSelection(details: Details, selected: string | null): boolean {
  return details.type === 'element' && details.element.id !== selected;
}

/** Shows the diagram of the argument package `pkg` with the element `cites` selected (MX14). */
export type OnOpenAway = (cites: string, pkg: string) => void;
/** Shows the diagram of the argument package `pkg`: a module reference's "Open module". */
export type OnOpenModule = (pkg: string) => void;

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/**
 * What is selected: a node of the diagram, or one of its lines with the SACM
 * relationship the line is drawn for.
 */
export type Details =
  | { type: 'element'; element: ElementDetails; revision: number }
  | { type: 'relationship'; relationship: RelationshipDetails; edge: Pick<DiagramEdge, 'from' | 'to' | 'toRelationship'> & Partial<Pick<DiagramEdge, 'multiplicity'>> };

const KINDS: Record<NodeKind, MessageKey> = {
  goal: 'kindGoal',
  strategy: 'kindStrategy',
  solution: 'kindSolution',
  context: 'kindContext',
  assumption: 'kindAssumption',
  justification: 'kindJustification',
  moduleReference: 'kindModuleReference',
  contractReference: 'kindContractReference',
  neutral: 'kindNeutral',
};

const RELATIONSHIPS: Record<EdgeKind, MessageKey> = {
  supportedBy: 'relSupportedBy',
  inContextOf: 'relInContextOf',
  challenge: 'relChallenge',
  neutral: 'relNeutral',
};

/** The GSN kind in words, and whether it is undeveloped or to be supported by contract (R29, MX18). */
export function kindLabel(details: Pick<ElementDetails, 'kind' | 'undeveloped' | 'supportedByContract' | 'acpDescription'>, t: T): string {
  // A confidence Claim an ACP shows: not a node of the argument.
  if (details.acpDescription) return t('acpDescription');
  const kind = t(KINDS[details.kind]);
  if (details.supportedByContract) return t('kindSupportedByContract', { kind });
  return details.undeveloped ? t('kindUndeveloped', { kind }) : kind;
}

/**
 * What the (?) beside the undeveloped checkbox says (UT2): what the mark
 * means; or, on a Goal that is supported and still marked, a warning that the
 * mark is out of date (AF-GSN-010, whose repair clears it).
 */
export function undevelopedTip(details: Pick<ElementDetails, 'supported'>, undeveloped: boolean): { tone: 'info' | 'warning'; label: MessageKey; text: MessageKey } {
  return details.supported && undeveloped
    ? { tone: 'warning', label: 'undevelopedWarningLabel', text: 'undevelopedStale' }
    : { tone: 'info', label: 'undevelopedAbout', text: 'undevelopedTip' };
}

/** Why the undeveloped checkbox is unavailable (UT4): a supported Goal is not undeveloped (AF-EDIT-022). */
export function undevelopedReason(refusal: string, t: T): string {
  if (refusal === 'AF-EDIT-022') return t('undevelopedSupported');
  return isMessageKey(refusal) ? t(refusal) : refusal;
}

/** The hint under To be supported by contract: set from the goal's menu, or, on an away goal, the cited goal's mark, changed there (W62, MX4). */
export function contractHint(details: Pick<ElementDetails, 'away'>): MessageKey {
  return details.away ? 'supportedByContractAwayHint' : 'supportedByContractHint';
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
  const known = [relationship.target, relationship.reasoning, ...relationship.sources];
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
 * none; where a Context cannot go for another reason, the button says why.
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
  const offered = !details.acpDescription && refusal !== 'AF-EDIT-001';
  const add = (term: GlossaryTerm) => {
    const node = details.id;
    void onAdd(term.id).then((outcome) => {
      if (outcome === 'applied') setAdded({ node, term: term.id });
    });
  };
  return (
    <Section title={t('sectionTerms')}>
      {terms.length === 0 ? (
        <p className="datum-meta" data-testid="element-terms-none">
          {t('termsNone')}
        </p>
      ) : (
        <dl className="af-terms" data-testid="element-terms" ref={list}>
          {terms.map((term) => {
            const name = term.name && term.name !== term.value ? term.name : null;
            const definition = definitionOf(term);
            const context = contextOf(term.id);
            const why = `term-context-why-${term.id}`;
            return (
              <div className="af-term" key={term.id} data-term={term.id}>
                <dt>
                  <ReferenceLink aria-label={t('termShowInGlossary', { term: term.value })} onClick={() => onOpen(term.id)}>
                    {term.value}
                  </ReferenceLink>
                  {name && <span className="datum-meta">{name}</span>}
                </dt>
                <dd className="af-term-definition" data-none={definition ? undefined : ''}>
                  {definition ?? t('termNoDefinition')}
                </dd>
                {context ? (
                  <dd className="af-term-context">
                    <ReferenceLink
                      mono
                      aria-label={t('termIsContextLabel', { term: term.value, identifier: context.identifier })}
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
                        aria-label={t('termAddAsContextLabel', { term: term.value, identifier: details.identifier })}
                        aria-describedby={refusal !== null ? why : undefined}
                        onClick={() => {
                          if (refusal === null && !behind) add(term);
                        }}
                        data-testid="term-add-context"
                      >
                        {t('termAddAsContext')}
                      </Button>
                      {refusal !== null && (
                        <span className="datum-meta" id={why}>
                          {refusalText(refusal, details.kind, t)}
                        </span>
                      )}
                    </dd>
                  )
                )}
              </div>
            );
          })}
        </dl>
      )}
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
  /** Sets the location in the Resource `resource`, or in a new one; answers what the core made of it. */
  onLocation: (evidence: string, resource: string | null, text: string) => Promise<TextOutcome>;
  /** Sets the version or the date of the Artifact `artifact`, or of a new one (W53); answers what the core made of it. */
  onArtifact: (evidence: string, artifact: string | null, field: ArtifactField, text: string) => Promise<TextOutcome>;
}

/** The version and date of an Artifact the evidence cites (null for a first one, made by the first set), and the others citing it. */
export interface ArtifactFields {
  artifact: string | null;
  version: string;
  date: string;
  sharedWith: string[];
}

/**
 * The version and date of each `Artifact` a row cites, in the order cited,
 * each set in its own `Artifact` (W53); with none cited, one empty pair,
 * which gives a new one. Under each, the identifiers of the other rows
 * citing that `Artifact` (EV8).
 */
export function artifactFields(row: EvidenceRow, rows: readonly EvidenceRow[]): ArtifactFields[] {
  if (row.artifacts.length === 0) return [{ artifact: null, version: '', date: '', sharedWith: [] }];
  return row.artifacts.map((artifact) => ({
    artifact: artifact.artifact,
    version: artifact.version ?? '',
    date: artifact.date ?? '',
    sharedWith: rows
      .filter((other) => other.id !== row.id && other.artifacts.some((cited) => cited.artifact === artifact.artifact))
      .map((other) => other.identifier),
  }));
}

/** A location field: the Resource it is of (null for a first one, in a new Resource), its text, and the others citing it. */
export interface LocationField {
  resource: string | null;
  text: string;
  sharedWith: string[];
}

/**
 * The fields of a row's locations: one for each `Resource` it cites, in the
 * order cited, with its location (EV6) or empty, each changed in its own
 * `Resource`; with none cited, one empty field, which gives a new one (EV7).
 * Under each, the identifiers of the other rows citing its `Resource` (EV8).
 */
export function locationFields(row: EvidenceRow, rows: readonly EvidenceRow[]): LocationField[] {
  const resources = [...new Set(row.cites.filter((cited) => cited.class === 'Resource').map((cited) => cited.id))];
  if (resources.length === 0) return [{ resource: null, text: '', sharedWith: [] }];
  return resources.map((resource) => ({
    resource,
    text: row.locations.find((location) => location.resource === resource)?.text ?? '',
    sharedWith: rows
      .filter((other) => other.id !== row.id && other.cites.some((cited) => cited.class === 'Resource' && cited.id === resource))
      .map((other) => other.identifier),
  }));
}

/**
 * The evidence a Solution is (EV10): a location for each `Resource` it
 * cites, typed in full and never opened (EV12), with the others whose
 * location it is too (EV8); and what it cites.
 */
function EvidenceSection({
  row,
  rows,
  revision,
  onLocation,
  onArtifact,
  waiting,
  t,
}: {
  row: EvidenceRow;
  rows: readonly EvidenceRow[];
  revision: number | null;
  onLocation: EvidenceShown['onLocation'];
  onArtifact: EvidenceShown['onArtifact'];
  /** Another element is selected, whose details are still being read: nothing is typed in. */
  waiting: boolean;
  t: T;
}) {
  const fields = locationFields(row, rows);
  const dated = artifactFields(row, rows);
  // As a location's: the pair of evidence that cites no Artifact is keyed
  // "new", and so is the Artifact its first set makes, so the date field
  // keeps what is typed in it while the version makes the Artifact.
  // Only the first Artifact to appear after it is keyed so: another cited
  // later keeps its own key.
  const madeArtifact = useRef<{ row: string; before: Set<string>; made: string | null } | null>(null);
  if (madeArtifact.current && madeArtifact.current.row !== row.id) madeArtifact.current = null;
  const making = madeArtifact.current;
  if (making && making.made === null) making.made = dated.find((pair) => pair.artifact !== null && !making.before.has(pair.artifact))?.artifact ?? null;
  const artifactKey = (pair: ArtifactFields) => (pair.artifact === null || pair.artifact === making?.made ? 'new' : pair.artifact);
  const setArtifact = (pair: ArtifactFields, field: ArtifactField) => (text: string) => {
    if (pair.artifact === null) madeArtifact.current = { row: row.id, before: new Set(dated.flatMap((each) => (each.artifact ? [each.artifact] : []))), made: null };
    return onArtifact(row.id, pair.artifact, field, text);
  };
  // Each field is keyed by its Resource, so a draft never moves to another
  // Resource when one before it changes. The empty field of evidence that
  // cites none is keyed "new", and so is the Resource it then makes, which
  // was not cited before: the field stays, and keeps its focus.
  const made = useRef<{ row: string; before: Set<string> } | null>(null);
  if (made.current && made.current.row !== row.id) made.current = null;
  const key = (field: LocationField) =>
    field.resource === null || (made.current !== null && !made.current.before.has(field.resource)) ? 'new' : field.resource;
  const commit = (field: LocationField) => (text: string) => {
    if (field.resource === null) made.current = { row: row.id, before: new Set(fields.flatMap((each) => (each.resource ? [each.resource] : []))) };
    return onLocation(row.id, field.resource, text);
  };
  return (
    <Section title={t('sectionEvidence')}>
      {/* Keyed by the evidence, so a draft never moves to another. */}
      <div className="af-text-properties" key={row.id} data-testid="element-evidence">
        {fields.map((field, index) => (
          <Fragment key={key(field)}>
            <TextProperty
              label={fields.length > 1 ? t('locationNumbered', { n: index + 1 }) : t('propertyLocation')}
              value={field.text}
              of={revision}
              waiting={waiting}
              onCommit={commit(field)}
              hint={`${t('fieldHint')} ${t('locationHint')}`}
              mono
              data-testid="element-location"
            />
            {field.sharedWith.length > 0 && (
              <p className="datum-meta af-location-shared" data-testid="location-shared">
                {t('locationShared', { identifiers: field.sharedWith.join(', ') })}
              </p>
            )}
          </Fragment>
        ))}
        {dated.map((pair, index) => (
          <Fragment key={`artifact-${artifactKey(pair)}`}>
            <TextProperty
              label={dated.length > 1 ? t('versionNumbered', { n: index + 1 }) : t('propertyVersion')}
              value={pair.version}
              of={revision}
              waiting={waiting}
              onCommit={setArtifact(pair, 'version')}
              hint={`${t('fieldHint')} ${t('versionHint')}`}
              mono
              data-testid="element-version"
            />
            <TextProperty
              label={dated.length > 1 ? t('dateNumbered', { n: index + 1 }) : t('propertyDate')}
              value={pair.date}
              of={revision}
              waiting={waiting}
              onCommit={setArtifact(pair, 'date')}
              hint={`${t('fieldHint')} ${t('dateHint')}`}
              placeholder={t('datePlaceholder')}
              mono
              data-testid="element-date"
            />
            {pair.sharedWith.length > 0 && (
              <p className="datum-meta af-location-shared" data-testid="artifact-shared">
                {t('artifactShared', { identifiers: pair.sharedWith.join(', ') })}
              </p>
            )}
          </Fragment>
        ))}
        <div className="af-text-property">
          <span className="af-text-label">{t('evidenceCites')}</span>
          <p className="af-text-value" data-testid="element-cites">
            {citesText(row, t)}
          </p>
        </div>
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
  /** File a finding on the node, with these guidelines and this problem to start from. */
  onFile: (guidelines: string[], problem: string) => void;
  /**
   * Start a proposal with the node selected (milestone 4, step 2); null
   * while one is open, when findings wait too: they are filed on the case
   * (PP8).
   */
  onPropose: (() => void) | null;
  /** The open proposals that touch the node: a change names it, or it answers one of its findings (PP9). */
  proposals: readonly ReviewProposal[];
  /** Show a proposal in the Review tab. */
  onShowProposal: (id: string) => void;
  /** A term or category's name, for a change in words. */
  termName: TermName;
  /** The node's passes marked as having found nothing (milestone 4, step 3, PK7). */
  marks: readonly ReviewMark[];
  /** Open the node's review packet (PK6); null unless View ▸ Development mode is on (DL18). */
  onPacket: (() => void) | null;
  /** Ask the user's own agent to review the node (DL16); null where no agent can be reached: Agents (MCP) off, or the browser. */
  onAskReview: (() => void) | null;
}

/**
 * The selected node's review (FI7): its role and profile on one line, the
 * profile's guidelines a link away in the Guidelines tab; its open findings;
 * its pre-check candidates, each of which can be filed as a finding; and
 * File finding…, with Ask an agent to review… beside it while an agent can
 * be reached (DL16). The catalogue's names are English, as published (SG8). A
 * node with no role says SCCG reviews none such.
 */
function ReviewSection({ details, guidelines, t, language }: { details: ElementDetails; guidelines: GuidelinesShown; t: T; language: Language }) {
  const catalogue = guidelines.catalogue;
  if (!catalogue || catalogue === 'unavailable' || details.acpDescription) return null;
  const sccg = details.sccg;
  const profile = sccg?.profile ? catalogue.profiles.find((each) => each.id === sccg.profile) : undefined;
  return (
    <Section title={t('sectionReview')} data-testid="element-review">
      {!sccg || !profile ? (
        <p className="datum-meta">{t('sccgNoProfile')}</p>
      ) : (
        <>
          <p className="af-review-profile">
            <span data-testid="element-sccg-role" title={t('sccgRole')} aria-label={`${t('sccgRole')}: ${roleText(sccg.role, t)}`}>
              {roleText(sccg.role, t)}
            </span>
            {' · '}
            <span lang="en" data-testid="element-sccg-profile" title={t('sccgProfile')}>
              {profile.displayName}
            </span>
            {' · '}
            <ReferenceLink data-testid="element-sccg-guidelines" onClick={() => guidelines.onOpen(profile.guidelineIds[0] ?? '', sccg.role)}>
              {t('sccgCount', { count: profile.guidelineIds.length })}
            </ReferenceLink>
          </p>
          <ul className="af-element-passes" data-testid="element-review-passes" aria-label={t('packetPasses')}>
            {(profile.passes.length > 0 ? profile.passes.map((pass) => ({ id: pass.id as string | null, name: pass.displayName as string | null })) : [{ id: null, name: null }]).map((pass) => {
              const standing = passStanding(pass.id, guidelines.findings, guidelines.marks);
              return (
                <li key={pass.id ?? 'one'} data-testid="element-review-pass" data-pass={pass.id ?? ''} data-standing={standing.kind}>
                  <span lang={pass.name ? 'en' : undefined}>{pass.name ?? t('packetOnePass')}</span>: {standingText(standing, t)}
                </li>
              );
            })}
          </ul>
          {guidelines.findings.length > 0 && (
            <div className="af-element-pass" data-testid="element-review-findings">
              <h4>{t('reviewFindingsCount', { count: guidelines.findings.length })}</h4>
              <ul className="af-element-findings">
                {guidelines.findings.map((finding) => (
                  <li key={finding.id}>
                    <span className="datum-mono">{finding.id}</span>{' '}
                    {finding.guidelines.map((id) => (
                      <Fragment key={id}>
                        <ReferenceLink mono onClick={() => guidelines.onOpen(id, sccg.role)}>
                          {id}
                        </ReferenceLink>{' '}
                      </Fragment>
                    ))}
                    {firstLine(finding.problem)}
                    {finding.client && (
                      <span className="af-finding-tag" data-testid="element-finding-agent">
                        {' · '}
                        {t('reviewAgentTag', { client: finding.client })}
                      </span>
                    )}
                    {finding.state.state !== 'current' && (
                      <span className="af-finding-tag" data-testid="element-finding-stale">
                        {' '}
                        {t(finding.state.state === 'stale' ? 'reviewStale' : 'reviewOrphaned')}
                      </span>
                    )}
                  </li>
                ))}
              </ul>
            </div>
          )}
          {guidelines.candidates.length > 0 && (
            <div className="af-element-pass" data-testid="element-sccg-candidates">
              <h4>{t('sccgCandidates')}</h4>
              <ul className="af-element-guidelines">
                {guidelines.candidates.map((candidate) => (
                  <li key={candidate.code}>
                    {candidate.requirement && (
                      <>
                        <ReferenceLink mono onClick={() => guidelines.onOpen(candidate.requirement ?? '', sccg.role)}>
                          {candidate.requirement}
                        </ReferenceLink>{' '}
                      </>
                    )}
                    {wordProblem(candidate, language)}{' '}
                    {guidelines.onPropose && candidate.requirement && profile.guidelineIds.includes(candidate.requirement) && (
                      <Button variant="ghost" data-testid="element-candidate-file" onClick={() => guidelines.onFile([candidate.requirement ?? ''], wordProblem(candidate, language))}>
                        {t('reviewFileAsFinding')}
                      </Button>
                    )}
                  </li>
                ))}
              </ul>
              {[...new Set(guidelines.candidates.map((candidate) => catalogue.prechecks.find((each) => each.id === candidate.code)?.interpretation))]
                .filter((interpretation): interpretation is string => !!interpretation)
                .map((interpretation) => (
                  <p key={interpretation} className="datum-meta" lang="en">
                    {interpretation}
                  </p>
                ))}
            </div>
          )}
          {guidelines.onPropose ? (
            <div className="af-element-actions">
              <Button data-testid="element-review-file" onClick={() => guidelines.onFile([], '')}>
                {t('reviewFileFinding')}
              </Button>
              {guidelines.onAskReview && (
                <Button data-testid="element-review-ask" onClick={guidelines.onAskReview}>
                  {t('askReview')}
                </Button>
              )}
              <Button data-testid="element-review-propose" onClick={() => guidelines.onPropose?.()}>
                {t('proposalPropose')}
              </Button>
              {guidelines.onPacket && (
                <Button data-testid="element-review-packet" onClick={guidelines.onPacket}>
                  {t('packetOpen')}
                </Button>
              )}
            </div>
          ) : (
            <>
              <p className="datum-meta" data-testid="element-review-proposing">
                {t('proposalFindingsWait')}
              </p>
              {(guidelines.onAskReview || guidelines.onPacket) && (
                <div className="af-element-actions">
                  {guidelines.onAskReview && (
                    <Button data-testid="element-review-ask" onClick={guidelines.onAskReview}>
                      {t('askReview')}
                    </Button>
                  )}
                  {guidelines.onPacket && (
                    <Button data-testid="element-review-packet" onClick={guidelines.onPacket}>
                      {t('packetOpen')}
                    </Button>
                  )}
                </div>
              )}
            </>
          )}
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
                    {t('proposalStaleTag')}
                  </span>
                )}
              </li>
            ))}
          </ul>
        </div>
      )}
      <p className="datum-meta" lang={language}>
        {t('sccgVersion', { version: catalogue.sccgVersion })}
      </p>
    </Section>
  );
}

/** A text's first line that says something: what a list shows of a finding. */
export function firstLine(text: string): string {
  return text.split('\n').find((line) => line.trim() !== '')?.trim() ?? '';
}

function ElementSection({
  details,
  revision,
  t,
  onText,
  onUndeveloped,
  onUndo,
  onOpenAway,
  onOpenModule,
  terms,
  evidence,
  guidelines,
  language,
  behind,
}: {
  details: ElementDetails;
  /** The revision the details are of. */
  revision: number;
  t: T;
  onText: OnText;
  onUndeveloped: OnUndeveloped;
  onUndo: OnUndo;
  onOpenAway: OnOpenAway;
  onOpenModule: OnOpenModule;
  terms: TermsShown;
  evidence: EvidenceShown;
  guidelines: GuidelinesShown;
  language: Language;
  /** Another node or line is selected, whose details are still being read ({@link behindSelection}). */
  behind: boolean;
}) {
  // Until the details of the node selected come, the details shown stay,
  // inert: nothing in them can be focused, typed in or clicked, and their
  // texts are read-only. Dimmed once it has taken 300 ms, as an answer being
  // checked is (RS10), so a quick read never flickers.
  const freshness = useFreshness(behind);
  // An away element (R19): its texts are the cited element's, shown here
  // and changed there (W62, MX4).
  const away = details.away;
  // A module or contract reference (R27, R28): its identifier is the
  // module's, changed by renaming the module (W69); its texts are its own.
  const reference = details.reference;
  const set = (field: TextField) => (text: string) =>
    onText(details.id, field, text, details.kind, field === 'multiplicityLabel' && !details.uninstantiated && text.trim() !== '' ? details.identifier : undefined);
  const term = details.term;
  // The undeveloped mark as the checkbox asked for it, shown at once: the
  // core answers after the click, in its worker (P5) or the desktop's. Not
  // applied, the box shows the mark as it is; applied, the asked one until
  // the details are of the revision it made (`markingShown`).
  const [marking, setMarking] = useState<Marking | null>(null);
  const undeveloped = marking && markingShown(marking, details.id, revision) ? marking.undeveloped : details.undeveloped;
  useEffect(() => setMarking((now) => (now && now.made !== null && !markingShown(now, details.id, revision) ? null : now)), [details, revision]);
  // What marking it undeveloped replaced, said at the checkbox (UT3) until
  // the next change, a press elsewhere or Escape.
  const [replaced, setReplaced] = useState<Replaced | null>(null);
  const replacedShown = replaced !== null && consequenceShown(replaced, details.id, revision) && !behind;
  useEffect(() => setReplaced((now) => (now && (now.id !== details.id || revision > now.made) ? null : now)), [details.id, revision]);
  const undevelopedBox = useRef<HTMLInputElement>(null);
  const markUndeveloped = (to: boolean) => {
    // Inert already; never sent for an element the user has left.
    if (behind) return;
    const asked: Marking = { id: details.id, revision, undeveloped: to, made: null };
    setMarking(asked);
    setReplaced(null);
    const answered = (made: number | null) => setMarking((now) => (now !== asked ? now : made !== null ? { ...asked, made } : null));
    // Marking a Goal to be supported by contract undeveloped replaces that
    // mark (GSN v3 Table 1:4-1): the status says so, and a popup at the checkbox.
    const replaces = to && details.supportedByContract;
    const { id, identifier } = details;
    onUndeveloped(id, to, revision, identifier, replaces).then(
      ({ outcome, revision: made }) => {
        answered(outcome === 'applied' ? made : null);
        if (replaces && outcome === 'applied' && made !== null) setReplaced({ id, identifier, made });
      },
      () => answered(null),
    );
  };
  const tip = undevelopedTip(details, undeveloped);
  return (
    <div data-testid="element-properties" inert={behind} aria-busy={behind || undefined} className={checkingClass(freshness) || undefined}>
      <Section title={t('sectionElement')}>
        {/* What it is, then as the element reads: its identifier, its name,
            then what it says. The SACM id is the file's own and is not
            shown: relationships name it, and it never changes. The fields
            are keyed by the element, so a draft never moves to another one. */}
        <div className="af-text-properties" key={details.id}>
          <div className="af-text-property">
            <span className="af-text-label">{t('propertyType')}</span>
            <p className="af-text-value" data-testid="element-type">
              {kindLabel(details, t)}
            </p>
          </div>
          <TextProperty
            label={t('propertyId')}
            value={details.identifier}
            of={revision}
            waiting={behind}
            onCommit={set('identifier')}
            hint={away ? t('awayReadOnlyHint') : reference ? t('referenceIdentifierHint') : t('fieldHint')}
            readOnly={away !== null || reference !== null}
            mono
            data-testid="element-identifier"
          />
          {/* A module reference: the module it names; a contract
              reference: its contract module (R30). Each opens, unless the
              view does not draw it (AF-VIEW-022). */}
          {reference && (
            <div className="af-text-property" data-testid="element-reference">
              <span className="af-text-label">{t(details.kind === 'contractReference' ? 'propertyContract' : 'propertyModule')}</span>
              <p className="af-text-value">
                <span data-testid="element-reference-module">{reference.identifier}</span>{' '}
                {reference.opens && (
                  <ReferenceLink onClick={() => onOpenModule(reference.names)} data-testid="element-reference-open">
                    {t(details.kind === 'contractReference' ? 'referenceOpenContract' : 'referenceOpenModule')}
                  </ReferenceLink>
                )}
              </p>
            </div>
          )}
          {/* An away element: the module it repeats an element of, which
              opens there with that element selected (MX14). */}
          {away && (
            <div className="af-text-property" data-testid="element-away">
              <span className="af-text-label">{t('propertyModule')}</span>
              <p className="af-text-value">
                <span data-testid="element-away-module">{away.module}</span>{' '}
                <ReferenceLink onClick={() => onOpenAway(away.cites, away.package)} data-testid="element-away-open">
                  {t('awayOpenInModule')}
                </ReferenceLink>
              </p>
            </div>
          )}
          {/* A term context (T4): the term it names. While a text of its
              own is empty, the term's is drawn, and the field shows it. */}
          {term && (
            <div className="af-text-property" data-testid="element-term">
              <span className="af-text-label">{t('propertyTerm')}</span>
              <p className="af-text-value">
                <ReferenceLink onClick={() => terms.onOpen(term.id)}>{term.name}</ReferenceLink>
              </p>
            </div>
          )}
          <TextProperty
            label={t('propertyName')}
            value={details.name ?? ''}
            of={revision}
            waiting={behind}
            onCommit={set('name')}
            readOnly={away !== null}
            hint={away ? t('awayReadOnlyHint') : term ? `${t('fieldHint')} ${t('termContextHint')}` : t('fieldHint')}
            placeholder={term?.name}
            data-testid="element-name"
          />
          <TextProperty
            label={t('propertyStatement')}
            value={details.statement ?? ''}
            of={revision}
            waiting={behind}
            onCommit={set('statement')}
            readOnly={away !== null}
            hint={away ? t('awayReadOnlyHint') : term ? `${t('statementHint', { apply: applyShortcut() })} ${t('termContextHint')}` : t('statementHint', { apply: applyShortcut() })}
            placeholder={term?.definition ?? undefined}
            multiline
            data-testid="element-statement"
          />
          {term && <p className="datum-meta af-term-context-hint">{t('termContextHint')}</p>}
          {away && (
            <p className="datum-meta af-term-context-hint" data-testid="element-away-hint">
              {t('awayReadOnlyHint')}
            </p>
          )}
          {/* The ball on the line into it (R18), set from the line's menu
              (W55); a solid ball's label is typed here (W56). */}
          {details.multiplicity && (
            <div className="af-text-property" data-testid="element-multiplicity">
              <span className="af-text-label">{t('propertyMultiplicity')}</span>
              <p className="af-text-value">{t(details.multiplicity === 'many' ? 'multiplicityMany' : 'multiplicityOptional')}</p>
            </div>
          )}
          {/* In a case the label is only removed (W65). */}
          {labelShown(details) === 'edit' && (
            <TextProperty
              label={t('propertyMultiplicityLabel')}
              value={details.multiplicityLabel ?? ''}
              of={revision}
              waiting={behind}
              onCommit={set('multiplicityLabel')}
              hint={t('multiplicityLabelHint')}
              data-testid="element-multiplicity-label"
            />
          )}
          {labelShown(details) === 'remove' && (
            <div className="af-text-property" data-testid="element-multiplicity-label-case">
              <span className="af-text-label">{t('propertyMultiplicityLabel')}</span>
              <p className="af-text-value">{details.multiplicityLabel}</p>
              <p className="datum-meta af-term-context-hint">{t('multiplicityLabelCaseHint')}</p>
              <Button onClick={() => !behind && onText(details.id, 'multiplicityLabel', '', details.kind)} data-testid="element-multiplicity-label-remove">
                {t('removeLabel')}
              </Button>
            </div>
          )}
          {/* Only a Goal is undeveloped. One that is supported cannot be
              marked, and says why; a mark the file left on one is cleared. */}
          {details.kind === 'goal' && !details.acpDescription && away === null && details.undevelopedRefusal !== 'AF-EDIT-021' && (
            <div className="af-text-property" data-testid="element-undeveloped">
              <div className="af-undeveloped-row">
                <Checkbox
                  ref={undevelopedBox}
                  label={t('undeveloped')}
                  checked={undeveloped}
                  unavailable={details.undevelopedRefusal !== null}
                  reason={details.undevelopedRefusal === null ? undefined : undevelopedReason(details.undevelopedRefusal, t)}
                  onChange={(event) => markUndeveloped(event.target.checked)}
                />
                {/* Its Undo follows the checkbox in the Tab order. */}
                <Consequence
                  open={replacedShown}
                  anchor={undevelopedBox}
                  action={replaced ? { label: t('undo'), onClick: () => onUndo(replaced.made) } : undefined}
                  onDismiss={() => setReplaced(null)}
                  data-testid="element-undeveloped-consequence"
                >
                  {replaced && t('markedUndevelopedReplaced', { identifier: replaced.identifier })}
                </Consequence>
                <HelpTip label={t(tip.label)} text={t(tip.text)} tone={tip.tone} data-testid="element-undeveloped-tip" />
              </div>
            </div>
          )}
          {/* The to-be-supported-by-contract decorator (R29, MX18): set and cleared from the goal's menu. */}
          {details.supportedByContract && (
            <div className="af-text-property" data-testid="element-supported-by-contract">
              <span className="af-text-label">{t('propertySupportedByContract')}</span>
              <p className="datum-meta">{t(contractHint(details))}</p>
            </div>
          )}
          {/* The public decorator (R26, MX16): set and cleared from the node's menu. */}
          {details.public && (
            <div className="af-text-property" data-testid="element-public">
              <span className="af-text-label">{t('propertyPublic')}</span>
              <p className="datum-meta">{t('publicHint')}</p>
            </div>
          )}
          {/* What the view says of it: not edited here. */}
          {details.codes.length > 0 && (
            <div className="af-text-property">
              <span className="af-text-label">{t('propertyCodes')}</span>
              <p className="af-text-value" data-mono="">
                {details.codes.map((code) => code.code).join(', ')}
              </p>
            </div>
          )}
        </div>
      </Section>
      {evidence.row && evidence.row.id === details.id && <EvidenceSection row={evidence.row} rows={evidence.rows} revision={evidence.revision} onLocation={evidence.onLocation} onArtifact={evidence.onArtifact} waiting={behind} t={t} />}
      {/* An away solution is no evidence of this module (V1): its location,
          version and date are the cited solution's, given there. */}
      {away && details.kind === 'solution' && (
        <Section title={t('sectionEvidence')}>
          <p className="datum-meta" data-testid="element-away-evidence">
            {t('awayEvidenceHint')}
          </p>
        </Section>
      )}
      {terms.terms && <TermsSection {...terms} terms={terms.terms} details={details} behind={behind} t={t} />}
      <ReviewSection details={details} guidelines={guidelines} t={t} language={language} />
    </div>
  );
}

function RelationshipSection({ selected, t }: { selected: Extract<Details, { type: 'relationship' }>; t: T }) {
  const none = t('propertyNone');
  const details = selected.relationship;
  const { from, to } = lineEnds(selected, t);
  const ball = selected.edge.multiplicity ?? null;
  const ends = (list: RelationshipEnd[]) => (list.length > 0 ? list.map((end) => endLabel(end, t)).join(', ') : null);
  return (
    <div data-testid="relationship-properties">
      {/* The line that is selected, as its arrow points. */}
      <Section title={t('sectionConnection')}>
        <PropertyGrid data-values="text" className="af-properties" data-testid="connection">
          <PropertyRow label={t('propertyType')} value={t(RELATIONSHIPS[details.kind])} />
          <PropertyRow label={t('propertyFrom')} value={from} mono />
          <PropertyRow label={t('propertyTo')} value={to} mono />
          {/* GSN's ball on the line (E13): the node below records it, and
              its menu sets it (W55); the label is typed on that node. */}
          {ball && <PropertyRow label={t('propertyMultiplicity')} value={t(ball.kind === 'many' ? 'multiplicityMany' : 'multiplicityOptional')} />}
          {ball?.label && <PropertyRow label={t('propertyMultiplicityLabel')} value={ball.label.text} />}
        </PropertyGrid>
      </Section>
      {/* The SACM relationship it is drawn for, which may have other lines too. Its ends are named as SACM names them.
          GSN is what the user works in, so it starts closed. */}
      <Section title={t('sectionRelationship')} defaultOpen={false}>
        <PropertyGrid data-values="text" className="af-properties" data-testid="sacm-relationship">
          <PropertyRow label={t('propertySacmClass')} value={details.class} mono />
          <PropertyRow label={t('propertySacmId')} value={details.id} mono />
          <PropertyRow label={t('propertyName')} value={details.name} missingLabel={none} />
          <PropertyRow label={t('propertyTarget')} value={details.target && endLabel(details.target, t)} missingLabel={none} mono />
          <PropertyRow label={t('propertySources')} value={ends(details.sources)} missingLabel={none} mono />
          {details.reasoning && <PropertyRow label={t('propertyReasoning')} value={endLabel(details.reasoning, t)} mono />}
          {details.codes.length > 0 && (
            <PropertyRow label={t('propertyCodes')} value={details.codes.map((code) => code.code).join(', ')} mono />
          )}
        </PropertyGrid>
      </Section>
    </div>
  );
}

export function ElementProperties({
  details,
  selected,
  t,
  onText,
  onUndeveloped,
  onUndo,
  onOpenAway,
  onOpenModule,
  terms,
  evidence,
  guidelines,
  language,
}: {
  details: Details | null;
  /** What is selected: details of another element are shown, inert, until its own come. */
  selected: string | null;
  t: T;
  onText: OnText;
  onUndeveloped: OnUndeveloped;
  onUndo: OnUndo;
  /** Shows the diagram of the package `pkg` with the element `cites` selected: "Open in module". */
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
}) {
  if (!details) return <p className="datum-meta af-dock-empty">{t('elementPropertiesEmpty')}</p>;
  return details.type === 'element' ? (
    <ElementSection
      details={details.element}
      revision={details.revision}
      t={t}
      onText={onText}
      onUndeveloped={onUndeveloped}
      onUndo={onUndo}
      onOpenAway={onOpenAway}
      onOpenModule={onOpenModule}
      terms={terms}
      evidence={evidence}
      guidelines={guidelines}
      language={language}
      behind={behindSelection(details, selected)}
    />
  ) : (
    <RelationshipSection selected={details} t={t} />
  );
}
