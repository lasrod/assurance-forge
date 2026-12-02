// The Review tab (FI9 of "Review findings" in ARCHITECTURE.md): every
// finding of the case, by node in the argument's order or by guideline; the
// resolved and the orphaned shown when asked for; the one chosen shown whole
// beside the list, with what can be done to it. The reviewer's name is set
// in the tab's bar (FI5). As the Glossary and Guidelines tabs, one pane at a
// time in a narrow dock. Beside the findings, the proposals (PP9 of
// ARCHITECTURE.md): each with its status and its changes in words,
// opened, decided, made again or removed from its detail.

import { useEffect, useRef, useState } from 'react';
import type { FindingChange, Review, ReviewFinding, ReviewProposal } from './core/Core';
import { Button, ChevronLeft, Field, ListBox, ReferenceLink, SegmentedControl } from './design';
import { firstLine } from './ElementProperties';
import type { Language, MessageKey } from './i18n/messages';
import { elementName } from './i18n/problems';
import { proposalSummary, proposalWords, type TermName } from './proposalWords';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

export type ReviewOrder = 'node' | 'guideline';

/** What the tab shows: the findings or the proposals (PP9). */
export type ReviewShown = 'findings' | 'proposals';

/** A finding or a proposal another panel asks the tab to choose and show. */
export interface ReviewReveal {
  kind: 'finding' | 'proposal';
  id: string;
  /**
   * Its node is selected on the diagram too, as choosing its row selects it:
   * for the agent notice's View, which comes from no node. A panel that
   * shows a node's findings and proposals leaves the selection alone.
   */
  select?: boolean;
}

/**
 * What the tab can do to a proposal that is not open (PP6, PP7). Accept…
 * and Reject… ask in a dialog; the others answer why not, in words, or null.
 */
export interface ProposalActions {
  open: (id: string) => void;
  accept: (id: string) => void;
  reject: (id: string) => void;
  remake: (id: string) => Promise<string | null>;
  /** The open one too: it is closed first (PP8). */
  remove: (id: string) => Promise<string | null>;
}

/** What the tab can do to a finding; each answers why not, in words, or null. */
export interface ReviewActions {
  /** Opens the finding in the dialog; answers why it cannot, in words, or null. */
  edit: (finding: ReviewFinding) => string | null;
  resolve: (id: string, note: string) => Promise<string | null>;
  reopen: (id: string) => Promise<string | null>;
  confirm: (id: string) => Promise<string | null>;
  remove: (id: string) => Promise<string | null>;
  /** Opens a guideline in the Guidelines tab, under the role the finding was filed against. */
  openGuideline: (id: string, role: string) => void;
  /**
   * Starts a proposal (milestone 4, step 2): answering the finding, its node
   * selected, or answering none. Null while one is open, when nothing else
   * in the review changes (PP8).
   */
  propose: ((finding: ReviewFinding | null) => void) | null;
  proposals: ProposalActions;
}

/** The first node a proposal names that the diagram draws, by its id: the one selected when the proposal is chosen. */
export function firstDrawn(proposal: ReviewProposal): string | null {
  return proposal.changes.flatMap((change) => change.elements).find((element) => element.identifier !== null)?.id ?? null;
}

/** The proposals shown: the open ones, and the decided when asked for, in the order made. */
export function shownProposals(proposals: readonly ReviewProposal[], decided: boolean): ReviewProposal[] {
  return proposals.filter((proposal) => decided || proposal.status.status === 'open');
}

/** The findings shown, in the order asked for (FI9). */
export function ordered(
  findings: readonly ReviewFinding[],
  order: ReviewOrder,
  show: { resolved: boolean; orphaned: boolean },
  nodeOrder: readonly string[],
): ReviewFinding[] {
  const place = new Map(nodeOrder.map((id, index) => [id, index]));
  const shown = findings.filter(
    (finding) => (show.resolved || finding.status.status === 'open') && (show.orphaned || finding.state.state !== 'orphaned'),
  );
  const filed = new Map(findings.map((finding, index) => [finding.id, index]));
  const key = (finding: ReviewFinding): [number | string, number] =>
    order === 'node' ? [place.get(finding.node.id) ?? Number.MAX_SAFE_INTEGER, filed.get(finding.id) ?? 0] : [finding.guidelines[0] ?? '', filed.get(finding.id) ?? 0];
  return [...shown].sort((a, b) => {
    const [x, i] = key(a);
    const [y, j] = key(b);
    if (x !== y) return typeof x === 'number' && typeof y === 'number' ? x - y : String(x).localeCompare(String(y), 'en', { numeric: true });
    return i - j;
  });
}

/**
 * Who filed a finding, in words: the reviewer, the agent (the MCP client
 * that filed it, MF8), both, or neither. An agent's finding says so (RA3).
 */
export function filedKey(reviewer: string | null, client: string | null): MessageKey {
  if (client) return reviewer ? 'reviewFiledByAgentFor' : 'reviewFiledByAgent';
  return reviewer ? 'reviewFiledBy' : 'reviewFiledAnonymous';
}

/** Who made a proposal, in words, as {@link filedKey} says who filed a finding. */
export function madeKey(reviewer: string | null, client: string | null): MessageKey {
  if (client) return reviewer ? 'proposalMadeByAgentFor' : 'proposalMadeByAgent';
  return reviewer ? 'proposalMadeBy' : 'proposalMadeAnonymous';
}

/** Why a finding is stale, in words (FI4). */
function changeText(change: FindingChange, t: T): string {
  switch (change.change) {
    case 'role':
      return t('reviewChangedRole');
    case 'identifier':
      return t('reviewChangedIdentifier');
    case 'statement':
      return t('reviewChangedStatement');
    case 'guideline':
      return change.replacedBy.length > 0 ? t('reviewChangedRetired', { id: change.id, replacements: change.replacedBy.join(', ') }) : t('reviewChangedUnpublished', { id: change.id });
    case 'profile':
      return t('reviewChangedProfile', { id: change.id });
    case 'pass':
      return t('reviewChangedPass');
  }
}

export function ReviewPanel({
  review,
  language,
  t,
  nodeOrder,
  selected,
  onShow,
  reviewer,
  onReviewer,
  actions,
  termName,
  reveal = null,
  onRevealed,
}: {
  review: Review | null;
  language: Language;
  t: T;
  /** The nodes in the argument's order: the Argument Navigator's. */
  nodeOrder: readonly string[];
  /** The node selected on the diagram. */
  selected: string | null;
  onShow: (node: string) => void;
  reviewer: string;
  onReviewer: (name: string) => void;
  actions: ReviewActions;
  /** A term or category's name in the glossary shown, for a change in words. */
  termName: TermName;
  /** A finding or a proposal to choose and show, asked for by another panel. */
  reveal?: ReviewReveal | null;
  onRevealed?: () => void;
}) {
  const [what, setWhat] = useState<ReviewShown>('findings');
  const [order, setOrder] = useState<ReviewOrder>('node');
  const [show, setShow] = useState({ resolved: false, orphaned: false });
  const [decided, setDecided] = useState(false);
  const [chosen, setChosen] = useState<string | null>(null);
  const [chosenProposal, setChosenProposal] = useState<string | null>(null);
  const [pane, setPane] = useState<'list' | 'detail'>('list');
  const [note, setNote] = useState('');
  const [refusal, setRefusal] = useState<string | null>(null);
  const [asking, setAsking] = useState(false);
  const detail = useRef<HTMLDivElement>(null);
  const findings = review?.findings ?? [];
  const proposals = review?.proposals ?? [];
  // A finding or proposal asked for is chosen, and shown even if a toggle
  // would hide it; its node is selected when the reveal asks.
  useEffect(() => {
    if (!reveal) return;
    if (reveal.kind === 'finding') {
      const finding = findings.find((each) => each.id === reveal.id);
      if (finding) {
        setWhat('findings');
        setChosen(reveal.id);
        setShow((before) => ({
          resolved: before.resolved || finding.status.status !== 'open',
          orphaned: before.orphaned || finding.state.state === 'orphaned',
        }));
        setPane('detail');
        if (reveal.select && finding.state.state !== 'orphaned' && finding.node.id !== selected) onShow(finding.node.id);
      }
    } else {
      const proposal = proposals.find((each) => each.id === reveal.id);
      if (proposal) {
        setWhat('proposals');
        setChosenProposal(reveal.id);
        setDecided((before) => before || proposal.status.status !== 'open');
        setPane('detail');
        const node = reveal.select ? firstDrawn(proposal) : null;
        if (node && node !== selected) onShow(node);
      }
    }
    onRevealed?.();
    // Only a new reveal asks.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [reveal]);
  useEffect(() => {
    setNote('');
    setRefusal(null);
    setAsking(false);
  }, [chosen, chosenProposal, what]);

  const list = ordered(findings, order, show, nodeOrder);
  const finding = findings.find((each) => each.id === chosen) ?? null;
  const resolvedCount = findings.filter((each) => each.status.status !== 'open').length;
  const orphanedCount = findings.filter((each) => each.state.state === 'orphaned').length;
  const run = (action: () => Promise<string | null>) => {
    void action().then(setRefusal);
  };
  const nodeName = (each: ReviewFinding) => elementName(each.node, language);
  const shownList = shownProposals(proposals, decided);
  const proposal = proposals.find((each) => each.id === chosenProposal) ?? null;
  const decidedCount = proposals.filter((each) => each.status.status !== 'open').length;
  const answering = (id: string) => proposals.filter((each) => each.answers === id);
  const showProposal = (id: string) => {
    setWhat('proposals');
    setChosenProposal(id);
    const picked = proposals.find((each) => each.id === id);
    if (picked && picked.status.status !== 'open') setDecided(true);
    setPane('detail');
  };
  const showFinding = (id: string) => {
    const picked = findings.find((each) => each.id === id);
    if (!picked) return;
    setWhat('findings');
    setChosen(id);
    setShow((before) => ({
      resolved: before.resolved || picked.status.status !== 'open',
      orphaned: before.orphaned || picked.state.state === 'orphaned',
    }));
    setPane('detail');
  };

  return (
    <div className="af-review af-glossary" data-pane={pane} data-testid="review-panel">
      <div className="af-glossary-bar">
        <SegmentedControl
          legend={t('reviewWhat')}
          showLegend={false}
          options={[
            { value: 'findings', label: t('reviewFindings', { count: findings.length }) },
            { value: 'proposals', label: t('reviewProposals', { count: proposals.length }) },
          ]}
          value={what}
          onChange={(next) => {
            setWhat(next);
            setPane('list');
          }}
          data-testid="review-what"
        />
        {what === 'findings' ? (
          <>
            <SegmentedControl
              legend={t('reviewOrder')}
              showLegend={false}
              options={[
                { value: 'node', label: t('reviewByNode') },
                { value: 'guideline', label: t('reviewByGuideline') },
              ]}
              value={order}
              onChange={setOrder}
            />
            <Button pressed={show.resolved} data-testid="review-show-resolved" onClick={() => setShow((before) => ({ ...before, resolved: !before.resolved }))}>
              {t('reviewShowResolved', { count: resolvedCount })}
            </Button>
            <Button pressed={show.orphaned} data-testid="review-show-orphaned" onClick={() => setShow((before) => ({ ...before, orphaned: !before.orphaned }))}>
              {t('reviewShowOrphaned', { count: orphanedCount })}
            </Button>
          </>
        ) : (
          <Button pressed={decided} data-testid="review-show-decided" onClick={() => setDecided((before) => !before)}>
            {t('proposalShowDecided', { count: decidedCount })}
          </Button>
        )}
        <Button data-testid="review-propose-new" disabled={!actions.propose} onClick={() => actions.propose?.(null)}>
          {t('proposalNew')}
        </Button>
        <div className="af-review-reviewer">
          <Field
            label={t('reviewReviewer')}
            value={reviewer}
            placeholder={t('reviewReviewerNone')}
            autoComplete="off"
            onChange={(event) => onReviewer(event.target.value)}
            data-testid="review-reviewer"
          />
        </div>
      </div>
      {what === 'proposals' ? (
        <ProposalsPane
          proposals={proposals}
          shown={shownList}
          proposal={proposal}
          open={review?.open ?? null}
          language={language}
          t={t}
          termName={termName}
          selected={selected}
          onShow={onShow}
          onChoose={setChosenProposal}
          pane={pane}
          setPane={setPane}
          actions={actions.proposals}
          canAct={actions.propose !== null}
          onFinding={showFinding}
          findingOpen={(id) => findings.some((each) => each.id === id)}
          refusal={refusal}
          setRefusal={setRefusal}
          asking={asking}
          setAsking={setAsking}
        />
      ) : findings.length === 0 ? (
        <p className="datum-meta af-dock-empty">{t('reviewNone')}</p>
      ) : (
        <div className="af-glossary-body">
          <div
            className="af-glossary-list"
            data-testid="review-list"
            onKeyDown={(event) => {
              if (event.key === 'Enter' && finding) setPane('detail');
            }}
            onDoubleClick={() => {
              if (finding) setPane('detail');
            }}
          >
            {list.length === 0 ? (
              <p className="datum-meta af-dock-empty">{t('reviewNoneShown')}</p>
            ) : (
              <ListBox
                label={t('review')}
                items={list.map((each) => ({
                  value: each.id,
                  label: `${each.id} · ${nodeName(each)} — ${firstLine(each.problem)}`,
                  meta: [
                    each.guidelines.join(', '),
                    each.client ? t('reviewAgentTag', { client: each.client }) : null,
                    each.status.status === 'resolved' ? t('reviewResolvedTag') : null,
                    each.state.state === 'stale' ? t('reviewStaleTag') : each.state.state === 'orphaned' ? t('reviewOrphanedTag') : null,
                  ]
                    .filter((part): part is string => part !== null)
                    .join(' · '),
                }))}
                value={finding && list.some((each) => each.id === finding.id) ? finding.id : null}
                onChange={(id) => {
                  setChosen(id);
                  const picked = findings.find((each) => each.id === id);
                  if (picked && picked.state.state !== 'orphaned' && picked.node.id !== selected) onShow(picked.node.id);
                }}
              />
            )}
          </div>
          <div
            className="af-glossary-detail"
            ref={detail}
            data-testid="review-detail"
            onKeyDown={(event) => {
              const typing = event.target instanceof HTMLInputElement || event.target instanceof HTMLTextAreaElement;
              if (event.key === 'Escape' && pane === 'detail' && !typing) setPane('list');
            }}
          >
            <Button variant="ghost" icon={<ChevronLeft />} className="af-glossary-back" onClick={() => setPane('list')}>
              {t('glossaryBack')}
            </Button>
            {!finding ? (
              <p className="datum-meta">{t('reviewChoose')}</p>
            ) : (
              <article className="af-finding" data-testid="review-finding">
                <h3>{t('reviewFindingTitle', { id: finding.id, node: nodeName(finding) })}</h3>
                <p>
                  {finding.guidelines.map((id) => (
                    <span key={id}>
                      <ReferenceLink mono onClick={() => actions.openGuideline(id, finding.filedAgainst.role)}>
                        {id}
                      </ReferenceLink>{' '}
                    </span>
                  ))}
                  {finding.pass && (
                    <span className="datum-meta" lang="en">
                      {finding.pass}
                    </span>
                  )}
                </p>
                <p className="af-finding-text" data-testid="review-finding-problem">
                  {finding.problem}
                </p>
                {finding.repair && (
                  <>
                    <h4>{t('reviewRepairHeading')}</h4>
                    <p className="af-finding-text">{finding.repair}</p>
                  </>
                )}
                <p className="datum-meta" data-testid="review-finding-filed">
                  {t(filedKey(finding.reviewer, finding.client), {
                    reviewer: finding.reviewer ?? '',
                    client: finding.client ?? '',
                    time: new Date(finding.filedAt).toLocaleString(language),
                    version: finding.sccgVersion,
                  })}
                </p>
                {finding.state.state === 'stale' && (
                  <div className="af-finding-stale" data-testid="review-finding-stale">
                    <h4>{t('reviewStaleHeading')}</h4>
                    <ul>
                      {finding.state.changes.map((change) => (
                        <li key={JSON.stringify(change)}>{changeText(change, t)}</li>
                      ))}
                    </ul>
                    <p className="datum-meta">{t('reviewFiledAgainst', { identifier: finding.filedAgainst.identifier })}</p>
                    {finding.filedAgainst.statement.map((text) => (
                      <blockquote key={`${text.lang ?? ''}:${text.text}`} lang={text.lang ?? undefined}>
                        {text.text}
                      </blockquote>
                    ))}
                  </div>
                )}
                {finding.state.state === 'orphaned' && <p data-testid="review-finding-orphaned">{t('reviewOrphanedText')}</p>}
                {finding.status.status === 'resolved' && (
                  <p data-testid="review-finding-resolved">
                    {t(finding.status.by ? 'reviewResolvedBy' : 'reviewResolvedAnonymous', {
                      reviewer: finding.status.by ?? '',
                      time: new Date(finding.status.at).toLocaleString(language),
                    })}
                    {finding.status.note && (
                      <>
                        {' '}
                        <span className="af-finding-text">{finding.status.note}</span>
                      </>
                    )}
                  </p>
                )}
                {answering(finding.id).length > 0 && (
                  <p data-testid="review-finding-proposals">
                    {t('proposalAnsweredBy')}:{' '}
                    {answering(finding.id).map((each) => (
                      <span key={each.id}>
                        <ReferenceLink mono onClick={() => showProposal(each.id)}>
                          {each.id}
                        </ReferenceLink>{' '}
                        <span className="af-finding-tag">{statusTag(each, review?.open ?? null, t)}</span>{' '}
                      </span>
                    ))}
                  </p>
                )}
                {!actions.propose && (
                  // While a proposal is open, nothing else in the review changes (PP8).
                  <p className="datum-meta" data-testid="review-proposing">
                    {t('proposalFindingsWait')}
                  </p>
                )}
                {actions.propose && (
                <div className="af-finding-actions">
                  <Button data-testid="review-edit" onClick={() => setRefusal(actions.edit(finding))}>
                    {t('reviewEdit')}
                  </Button>
                  {finding.status.status === 'open' && finding.state.state !== 'orphaned' && (
                    <Button data-testid="review-propose" onClick={() => actions.propose?.(finding)}>
                      {t('proposalPropose')}
                    </Button>
                  )}
                  {finding.state.state === 'stale' && (
                    <Button data-testid="review-confirm" onClick={() => run(() => actions.confirm(finding.id))}>
                      {t('reviewStillApplies')}
                    </Button>
                  )}
                  {finding.status.status === 'open' ? null : (
                    <Button data-testid="review-reopen" onClick={() => run(() => actions.reopen(finding.id))}>
                      {t('reviewReopen')}
                    </Button>
                  )}
                  {asking ? (
                    <>
                      <span>{t('reviewRemoveAsk', { id: finding.id })}</span>
                      <Button onClick={() => setAsking(false)}>{t('cancel')}</Button>
                      <Button variant="danger" data-testid="review-remove-confirm" onClick={() => run(() => actions.remove(finding.id))}>
                        {t('reviewRemove')}
                      </Button>
                    </>
                  ) : (
                    <Button variant="ghost" data-testid="review-remove" onClick={() => setAsking(true)}>
                      {t('reviewRemove')}
                    </Button>
                  )}
                </div>
                )}
                {actions.propose && finding.status.status === 'open' && (
                  <form
                    className="af-finding-resolve"
                    onSubmit={(event) => {
                      event.preventDefault();
                      void actions.resolve(finding.id, note).then((why) => {
                        setRefusal(why);
                        if (why === null) setNote('');
                      });
                    }}
                  >
                    <Field label={t('reviewResolveNote')} value={note} autoComplete="off" onChange={(event) => setNote(event.target.value)} data-testid="review-resolve-note" />
                    <Button type="submit" variant="primary" data-testid="review-resolve">
                      {t('reviewResolve')}
                    </Button>
                  </form>
                )}
                {refusal && (
                  <p className="af-finding-refusal" role="alert">
                    {refusal}
                  </p>
                )}
              </article>
            )}
          </div>
        </div>
      )}
    </div>
  );
}

/** A proposal's status in a word, and whether the case has changed since. */
function statusTag(proposal: ReviewProposal, open: string | null, t: T): string {
  const status = proposal.status.status;
  const word = proposal.id === open ? t('proposalShownTag') : t(status === 'open' ? 'proposalOpenTag' : status === 'accepted' ? 'proposalAcceptedTag' : 'proposalRejectedTag');
  return status === 'open' && proposal.state === 'stale' && proposal.id !== open ? `${word} · ${t('proposalStaleTag')}` : word;
}

/** The proposals' list and the one chosen (PP9). */
function ProposalsPane({
  proposals,
  shown,
  proposal,
  open,
  language,
  t,
  termName,
  selected,
  onShow,
  onChoose,
  pane,
  setPane,
  actions,
  canAct,
  onFinding,
  findingOpen,
  refusal,
  setRefusal,
  asking,
  setAsking,
}: {
  proposals: readonly ReviewProposal[];
  shown: readonly ReviewProposal[];
  proposal: ReviewProposal | null;
  /** The proposal open, if one is. */
  open: string | null;
  language: Language;
  t: T;
  termName: TermName;
  selected: string | null;
  onShow: (node: string) => void;
  onChoose: (id: string) => void;
  pane: 'list' | 'detail';
  setPane: (pane: 'list' | 'detail') => void;
  actions: ProposalActions;
  /** False while a proposal is open: nothing else in the review changes (PP8). */
  canAct: boolean;
  onFinding: (id: string) => void;
  findingOpen: (id: string) => boolean;
  refusal: string | null;
  setRefusal: (refusal: string | null) => void;
  asking: boolean;
  setAsking: (asking: boolean) => void;
}) {
  if (proposals.length === 0) return <p className="datum-meta af-dock-empty">{t('proposalNone')}</p>;
  const run = (action: () => Promise<string | null>) => {
    void action().then(setRefusal);
  };
  const when = (at: number) => new Date(at).toLocaleString(language);
  return (
    <div className="af-glossary-body">
      <div
        className="af-glossary-list"
        data-testid="review-proposal-list"
        onKeyDown={(event) => {
          if (event.key === 'Enter' && proposal) setPane('detail');
        }}
        onDoubleClick={() => {
          if (proposal) setPane('detail');
        }}
      >
        {shown.length === 0 ? (
          <p className="datum-meta af-dock-empty">{t('proposalNoneShown')}</p>
        ) : (
          <ListBox
            label={t('reviewProposals', { count: proposals.length })}
            items={shown.map((each) => ({
              value: each.id,
              label: `${each.id} · ${proposalSummary(each, t, termName)}`,
              meta: [statusTag(each, open, t), each.answers ? t('proposalAnswersTag', { finding: each.answers }) : null, each.by, each.client ? t('reviewAgentTag', { client: each.client }) : null]
                .filter((part): part is string => part !== null)
                .join(' · '),
            }))}
            value={proposal && shown.some((each) => each.id === proposal.id) ? proposal.id : null}
            onChange={(id) => {
              onChoose(id);
              const picked = proposals.find((each) => each.id === id);
              const node = picked ? firstDrawn(picked) : null;
              if (node && node !== selected) onShow(node);
            }}
          />
        )}
      </div>
      <div
        className="af-glossary-detail"
        data-testid="review-proposal-detail"
        onKeyDown={(event) => {
          const typing = event.target instanceof HTMLInputElement || event.target instanceof HTMLTextAreaElement;
          if (event.key === 'Escape' && pane === 'detail' && !typing) setPane('list');
        }}
      >
        <Button variant="ghost" icon={<ChevronLeft />} className="af-glossary-back" onClick={() => setPane('list')}>
          {t('glossaryBack')}
        </Button>
        {!proposal ? (
          <p className="datum-meta">{t('proposalChoose')}</p>
        ) : (
          <article className="af-finding" data-testid="review-proposal">
            <h3>
              {t('proposalShown', { id: proposal.id })} <span className="af-finding-tag">{statusTag(proposal, open, t)}</span>
            </h3>
            {proposal.answers && (
              <p data-testid="review-proposal-answers">
                {t('proposalAnswers')}:{' '}
                {findingOpen(proposal.answers) ? (
                  <ReferenceLink mono onClick={() => onFinding(proposal.answers ?? '')}>
                    {proposal.answers}
                  </ReferenceLink>
                ) : (
                  <span className="datum-mono">{proposal.answers}</span>
                )}
              </p>
            )}
            <p className="datum-meta">
              {t(madeKey(proposal.by, proposal.client), { reviewer: proposal.by ?? '', client: proposal.client ?? '', time: when(proposal.madeAt) })}
              {proposal.editedAt !== null && <> {t('proposalEdited', { time: when(proposal.editedAt) })}</>}
            </p>
            {proposal.status.status === 'accepted' && (
              <p data-testid="review-proposal-accepted">
                {t(proposal.status.by ? 'proposalAcceptedBy' : 'proposalAcceptedAnonymous', { reviewer: proposal.status.by ?? '', time: when(proposal.status.at) })}
              </p>
            )}
            {proposal.status.status === 'rejected' && (
              <p data-testid="review-proposal-rejected">
                {t(proposal.status.by ? 'proposalRejectedBy' : 'proposalRejectedAnonymous', { reviewer: proposal.status.by ?? '', time: when(proposal.status.at) })}
                {proposal.status.note && (
                  <>
                    {' '}
                    <span className="af-finding-text">{proposal.status.note}</span>
                  </>
                )}
              </p>
            )}
            {proposal.status.status === 'open' && proposal.state === 'stale' && proposal.id !== open && (
              <p className="af-finding-stale" data-testid="review-proposal-stale">
                {t('proposalStaleText')}
              </p>
            )}
            <h4>{t('proposalChangesHeading')}</h4>
            {proposal.changes.length === 0 ? (
              <p className="datum-meta">{t('proposalNoChanges')}</p>
            ) : (
              <ol className="af-proposal-changes" data-testid="review-proposal-changes">
                {proposalWords(proposal, t, termName).map((words, index) => (
                  <li key={index}>{words}</li>
                ))}
              </ol>
            )}
            {proposal.id === open ? (
              <p className="datum-meta" data-testid="review-proposal-shown">
                {t('proposalIsShown')}
              </p>
            ) : open !== null && proposal.status.status !== 'accepted' ? (
              <p className="datum-meta" data-testid="review-proposal-waits">
                {t('proposalAnotherShown', { id: open })}
              </p>
            ) : null}
            {proposal.status.status !== 'accepted' && (canAct || proposal.id === open) && (
              <div className="af-finding-actions">
                {canAct && proposal.status.status === 'open' && proposal.state === 'current' && (
                  <>
                    <Button variant="primary" data-testid="review-proposal-open" onClick={() => actions.open(proposal.id)}>
                      {t('proposalOpen')}
                    </Button>
                    {proposal.changes.length > 0 && (
                      <Button data-testid="review-proposal-accept" onClick={() => actions.accept(proposal.id)}>
                        {t('proposalAccept')}
                      </Button>
                    )}
                  </>
                )}
                {canAct && proposal.status.status === 'open' && proposal.state === 'stale' && (
                  <Button variant="primary" data-testid="review-proposal-remake" onClick={() => run(() => actions.remake(proposal.id))}>
                    {t('proposalRemake')}
                  </Button>
                )}
                {canAct && proposal.status.status === 'open' && (
                  <Button data-testid="review-proposal-reject" onClick={() => actions.reject(proposal.id)}>
                    {t('proposalReject')}
                  </Button>
                )}
                {asking ? (
                  <>
                    <span>{t('proposalRemoveAsk', { id: proposal.id })}</span>
                    <Button onClick={() => setAsking(false)}>{t('cancel')}</Button>
                    <Button variant="danger" data-testid="review-proposal-remove-confirm" onClick={() => run(() => actions.remove(proposal.id))}>
                      {t('proposalRemove')}
                    </Button>
                  </>
                ) : (
                  <Button variant="ghost" data-testid="review-proposal-remove" onClick={() => setAsking(true)}>
                    {t('proposalRemove')}
                  </Button>
                )}
              </div>
            )}
            {refusal && (
              <p className="af-finding-refusal" role="alert">
                {refusal}
              </p>
            )}
          </article>
        )}
      </div>
    </div>
  );
}
