// The Review tab (FI9 and PP9 of ARCHITECTURE.md, as amended): one list of
// what waits on the user, proposals to decide and open findings, a proposal
// that answers a finding under it, and what is done behind Show done. Kind is
// a filter, not a place; Checked lists what was looked at and found nothing.
// The one chosen is shown whole beside the list, with what can be done to it.
// As the Glossary and Guidelines tabs, one pane at a time in a narrow dock.

import { useEffect, useRef, useState } from 'react';
import type { FindingChange, Review, ReviewFinding, ReviewMark, ReviewProposal } from './core/Core';
import { Button, ChevronDown, ChevronLeft, Field, ListBox, Menu, MenuItem, MenuSection, ReferenceLink, SegmentedControl } from './design';
import { firstLine } from './ElementProperties';
import type { Language, MessageKey } from './i18n/messages';
import { elementName } from './i18n/problems';
import { proposalHeldWords, proposalLines, proposalRenamedWords, proposalSummary, type TermName } from './proposalWords';
import { coverage, doneCount, findingWaits, marksByNode, proposalWaits, queue, waitingCounts, type ReviewFilter, type ReviewOrder } from './reviewQueue';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

export type { ReviewFilter, ReviewOrder } from './reviewQueue';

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
  /** The filter to show it under; All when none is given. */
  filter?: ReviewFilter;
}

/**
 * What the tab can do to a proposal that is not open (PP6, PP7). Accept…
 * and Reject… ask in a dialog; the others answer why not, in words, or null.
 */
export interface ProposalActions {
  open: (id: string) => void;
  accept: (id: string) => void;
  reject: (id: string) => void;
  /** Asks to accept the chain from `id`, it and those built on it in a line (AU4). */
  acceptChain: (id: string) => void;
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

/** What the tab is told of the case and the catalogue, to say things in words. */
export interface ReviewWords {
  /** A check's published name: a pass of the profile, or the profile's one. */
  passName: (profile: string | null, pass: string | null) => string;
  /** A guideline's title, or null when the catalogue has none. */
  guidelineTitle: (id: string) => string | null;
  /** The node's statement as the case says it now, or null. */
  statement: (node: string) => string | null;
  /** A term or category's name in the glossary shown, for a change in words. */
  termName: TermName;
}

/** The first node a proposal names that the diagram draws, by its id: the one selected when the proposal is chosen. */
export function firstDrawn(proposal: ReviewProposal): string | null {
  return proposal.changes.flatMap((change) => change.elements).find((element) => element.identifier !== null)?.id ?? null;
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

/** A row's key in the list: its kind and id. */
export const itemKey = (kind: 'finding' | 'proposal', id: string) => `${kind}:${id}`;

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

/** A proposal's status in a word: waiting, previewing, accepted or rejected, and whether the case was edited since. */
export function proposalTag(proposal: ReviewProposal, open: string | null, t: T): string {
  const status = proposal.status.status;
  const word =
    proposal.id === open ? t('proposalPreviewingTag') : t(status === 'open' ? 'proposalWaitingTag' : status === 'accepted' ? 'proposalAcceptedTag' : 'proposalRejectedTag');
  const after = status === 'open' && proposal.after ? ` · ${t('proposalAfterTag', { id: proposal.after })}` : '';
  return (status === 'open' && proposal.state === 'stale' && proposal.id !== open ? `${word} · ${t('proposalStaleTag')}` : word) + after;
}

/** A finding's status in a word, when it is not simply open. */
function findingTag(finding: ReviewFinding, t: T): string | null {
  if (finding.state.state === 'orphaned') return t('reviewOrphanedTag');
  const parts = [finding.status.status === 'resolved' ? t('reviewResolvedTag') : null, finding.state.state === 'stale' ? t('reviewStaleTag') : null];
  const shown = parts.filter((part): part is string => part !== null);
  return shown.length > 0 ? shown.join(' · ') : null;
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
  words,
  unseen = new Set(),
  onSeen,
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
  words: ReviewWords;
  /** What an agent filed that the user has not chosen yet, by {@link itemKey}: marked new. */
  unseen?: ReadonlySet<string>;
  onSeen?: (key: string) => void;
  /** A finding or a proposal to choose and show, asked for by another panel. */
  reveal?: ReviewReveal | null;
  onRevealed?: () => void;
}) {
  const [filter, setFilter] = useState<ReviewFilter>('all');
  const [order, setOrder] = useState<ReviewOrder>('node');
  const [showDone, setShowDone] = useState(false);
  const [selectedOnly, setSelectedOnly] = useState(false);
  const [chosen, setChosen] = useState<string | null>(null);
  const [pane, setPane] = useState<'list' | 'detail'>('list');
  const [editingName, setEditingName] = useState(false);
  const findings = review?.findings ?? [];
  const proposals = review?.proposals ?? [];
  const open = review?.open ?? null;
  // Following a selection of nothing shows nothing: no node has this id.
  const only = selectedOnly ? (selected ?? '') : null;

  const choose = (key: string) => {
    setChosen(key);
    if (unseen.has(key)) onSeen?.(key);
  };
  // A finding or proposal asked for is chosen, and shown whatever the
  // filters; its node is selected when the reveal asks.
  useEffect(() => {
    if (!reveal) return;
    const finding = reveal.kind === 'finding' ? findings.find((each) => each.id === reveal.id) : undefined;
    const proposal = reveal.kind === 'proposal' ? proposals.find((each) => each.id === reveal.id) : undefined;
    if (finding || proposal) {
      setFilter(reveal.filter ?? 'all');
      setSelectedOnly(false);
      if ((finding && !findingWaits(finding)) || (proposal && !proposalWaits(proposal))) setShowDone(true);
      choose(itemKey(reveal.kind, reveal.id));
      setPane('detail');
      const node = finding ? (finding.state.state === 'orphaned' ? null : finding.node.id) : proposal ? firstDrawn(proposal) : null;
      if (reveal.select && node && node !== selected) onShow(node);
    }
    onRevealed?.();
    // Only a new reveal asks.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [reveal]);

  const rows = queue(review, { filter, showDone, order, nodeOrder, only });
  const counts = waitingCounts(review, only);
  const done = doneCount(review);
  const covered = coverage(review, nodeOrder);
  const checked = marksByNode(review, nodeOrder, only);
  const finding = chosen?.startsWith('finding:') ? (findings.find((each) => itemKey('finding', each.id) === chosen) ?? null) : null;
  const proposal = chosen?.startsWith('proposal:') ? (proposals.find((each) => itemKey('proposal', each.id) === chosen) ?? null) : null;
  const checkedNode = chosen?.startsWith('node:') ? (checked.find((each) => `node:${each.node}` === chosen) ?? null) : null;
  const showFinding = (id: string) => {
    const picked = findings.find((each) => each.id === id);
    if (!picked) return;
    if (!findingWaits(picked)) setShowDone(true);
    setSelectedOnly(false);
    if (filter === 'proposals' || filter === 'checked' || (filter === 'agents' && picked.client === null)) setFilter('all');
    choose(itemKey('finding', id));
    setPane('detail');
  };
  const showProposal = (id: string) => {
    const picked = proposals.find((each) => each.id === id);
    if (!picked) return;
    if (!proposalWaits(picked)) setShowDone(true);
    setSelectedOnly(false);
    if (filter === 'findings' || filter === 'checked' || (filter === 'agents' && picked.client === null)) setFilter('all');
    choose(itemKey('proposal', id));
    setPane('detail');
  };
  const nodeName = (each: ReviewFinding) => elementName(each.node, language);
  const fresh = (key: string) => (unseen.has(key) ? t('reviewNewTag') : null);
  const listed = (parts: Array<string | null>) => parts.filter((part): part is string => part !== null).join(' · ');

  const items =
    filter === 'checked'
      ? checked.map((each) => {
          const [first] = each.marks;
          return {
            value: `node:${each.node}`,
            label: `${elementName(first.node, language)} — ${each.marks.map((mark) => words.passName(mark.profile, mark.pass)).join(', ')}`,
            meta: listed([each.marks.some((mark) => mark.state.state === 'stale') ? t('reviewStaleTag') : null]),
          };
        })
      : rows.map((row) =>
          row.kind === 'finding'
            ? {
                value: itemKey('finding', row.finding.id),
                label: `${row.finding.id} · ${nodeName(row.finding)} — ${firstLine(row.finding.problem)}`,
                meta: listed([
                  fresh(itemKey('finding', row.finding.id)),
                  row.finding.guidelines.join(', '),
                  row.finding.client ? t('reviewAgentTag', { client: row.finding.client }) : null,
                  findingTag(row.finding, t),
                ]),
              }
            : {
                value: itemKey('proposal', row.proposal.id),
                level: row.level,
                label: `${row.proposal.id} · ${proposalSummary(row.proposal, t, words.termName)}`,
                meta: listed([
                  fresh(itemKey('proposal', row.proposal.id)),
                  proposalTag(row.proposal, open, t),
                  row.level === 1 && row.proposal.answers ? t('proposalAnswersTag', { finding: row.proposal.answers }) : null,
                  row.proposal.by,
                  row.proposal.client ? t('reviewAgentTag', { client: row.proposal.client }) : null,
                ]),
              },
        );
  const value = items.some((item) => item.value === chosen) ? chosen : null;
  const empty = findings.length === 0 && proposals.length === 0 && (review?.marks.length ?? 0) === 0;

  return (
    <div className="af-review af-glossary" data-pane={pane} data-testid="review-panel">
      <div className="af-glossary-bar">
        <SegmentedControl
          legend={t('reviewWhat')}
          showLegend={false}
          options={[
            { value: 'all', label: t('reviewFilterAll', { count: counts.all }) },
            { value: 'proposals', label: t('reviewFilterProposals', { count: counts.proposals }) },
            { value: 'findings', label: t('reviewFilterFindings', { count: counts.findings }) },
            { value: 'agents', label: t('reviewFilterAgents', { count: counts.agents }) },
            { value: 'checked', label: t('reviewFilterChecked', { checked: covered.checked, elements: covered.elements }) },
          ]}
          value={filter}
          onChange={(next) => {
            setFilter(next);
            setPane('list');
          }}
          data-testid="review-filter"
        />
        <Menu
          label={t('reviewView')}
          trigger={
            <Button variant="ghost" icon={<ChevronDown />} data-testid="review-view">
              {showDone || selectedOnly ? t('reviewViewOn', { count: Number(showDone) + Number(selectedOnly) }) : t('reviewView')}
            </Button>
          }
        >
          <MenuSection
            label={t('reviewView')}
            selection="multiple"
            selected={[...(showDone ? ['done'] : []), ...(selectedOnly ? ['selected'] : [])]}
            onSelectionChange={(next) => {
              setShowDone(next.includes('done'));
              setSelectedOnly(next.includes('selected'));
            }}
          >
            <MenuItem id="done">{t('reviewShowDone', { count: done })}</MenuItem>
            <MenuItem id="selected">{t('reviewSelectedOnly')}</MenuItem>
          </MenuSection>
          <MenuSection title={t('reviewOrder')} label={t('reviewOrder')} selection="single" selected={[order]} onSelectionChange={(next) => next[0] && setOrder(next[0] as ReviewOrder)}>
            <MenuItem id="node">{t('reviewByNode')}</MenuItem>
            <MenuItem id="guideline">{t('reviewByGuideline')}</MenuItem>
          </MenuSection>
        </Menu>
        <Button data-testid="review-propose-new" disabled={!actions.propose} title={t('proposalNewTip')} onClick={() => actions.propose?.(null)}>
          {t('proposalNew')}
        </Button>
        <div className="af-review-reviewer">
          {editingName ? (
            <Field
              label={t('reviewReviewer')}
              value={reviewer}
              placeholder={t('reviewReviewerNone')}
              autoComplete="off"
              autoFocus
              onChange={(event) => onReviewer(event.target.value)}
              onBlur={() => setEditingName(false)}
              onKeyDown={(event) => {
                if (event.key === 'Enter' || event.key === 'Escape') setEditingName(false);
              }}
              data-testid="review-reviewer"
            />
          ) : (
            <Button variant="ghost" data-testid="review-reviewer-shown" title={t('reviewReviewerTip')} onClick={() => setEditingName(true)}>
              {t('reviewReviewingAs', { name: reviewer.trim() === '' ? t('reviewReviewerNone') : reviewer })}
            </Button>
          )}
        </div>
      </div>
      {open && (
        <p className="af-review-paused" role="status" data-testid="review-paused">
          {t('reviewPaused', { id: open })}
        </p>
      )}
      {empty ? (
        <p className="datum-meta af-dock-empty">{t('reviewNone')}</p>
      ) : (
        <div className="af-glossary-body">
          <div
            className="af-glossary-list"
            data-testid="review-list"
            onKeyDown={(event) => {
              if (event.key === 'Enter' && value) setPane('detail');
            }}
            onDoubleClick={() => {
              if (value) setPane('detail');
            }}
          >
            {filter === 'checked' && (
              <p className="datum-meta af-review-coverage" data-testid="review-coverage">
                {[
                  t('reviewCoverage', { checked: covered.checked, elements: covered.elements }),
                  t('reviewCoverageFindings', { count: covered.withFindings }),
                  t('reviewCoverageChanged', { count: covered.changedSince }),
                ].join(' · ')}
              </p>
            )}
            {items.length === 0 ? (
              <p className="datum-meta af-dock-empty">{t(filter === 'checked' ? 'reviewNoneChecked' : 'reviewNoneShown')}</p>
            ) : (
              <ListBox
                label={t('review')}
                items={items}
                value={value}
                onChange={(key) => {
                  choose(key);
                  // Choosing a row selects its node, as before.
                  const node = key.startsWith('node:')
                    ? key.slice('node:'.length)
                    : key.startsWith('finding:')
                      ? (() => {
                          const picked = findings.find((each) => itemKey('finding', each.id) === key);
                          return picked && picked.state.state !== 'orphaned' ? picked.node.id : null;
                        })()
                      : (() => {
                          const picked = proposals.find((each) => itemKey('proposal', each.id) === key);
                          return picked ? firstDrawn(picked) : null;
                        })();
                  // Not while the list follows the selection: it would
                  // change under the row chosen.
                  if (node && node !== selected && !selectedOnly) onShow(node);
                }}
              />
            )}
          </div>
          <div
            className="af-glossary-detail"
            data-testid="review-detail"
            onKeyDown={(event) => {
              const typing = event.target instanceof HTMLInputElement || event.target instanceof HTMLTextAreaElement;
              if (event.key === 'Escape' && pane === 'detail' && !typing) setPane('list');
            }}
          >
            <Button variant="ghost" icon={<ChevronLeft />} className="af-glossary-back" onClick={() => setPane('list')}>
              {t('glossaryBack')}
            </Button>
            {finding ? (
              <FindingDetail
                key={finding.id}
                finding={finding}
                review={review}
                language={language}
                t={t}
                words={words}
                actions={actions}
                onShow={onShow}
                onProposal={showProposal}
              />
            ) : proposal ? (
              <ProposalDetail
                key={proposal.id}
                proposal={proposal}
                open={open}
                language={language}
                t={t}
                words={words}
                actions={actions.proposals}
                canAct={actions.propose !== null}
                onShow={onShow}
                onFinding={showFinding}
                findingKnown={(id) => findings.some((each) => each.id === id)}
              />
            ) : checkedNode ? (
              <CheckedDetail marks={checkedNode.marks} language={language} t={t} words={words} onShow={onShow} />
            ) : (
              <p className="datum-meta">{t('reviewChoose')}</p>
            )}
          </div>
        </div>
      )}
    </div>
  );
}

/** A finding whole, with what can be done to it, the commonest first. */
function FindingDetail({
  finding,
  review,
  language,
  t,
  words,
  actions,
  onShow,
  onProposal,
}: {
  finding: ReviewFinding;
  review: Review | null;
  language: Language;
  t: T;
  words: ReviewWords;
  actions: ReviewActions;
  onShow: (node: string) => void;
  onProposal: (id: string) => void;
}) {
  const [resolving, setResolving] = useState(false);
  const [note, setNote] = useState('');
  const [asking, setAsking] = useState(false);
  const [refusal, setRefusal] = useState<string | null>(null);
  const noteField = useRef<HTMLInputElement>(null);
  useEffect(() => {
    if (resolving) noteField.current?.focus();
  }, [resolving]);
  const run = (action: () => Promise<string | null>) => {
    void action().then(setRefusal);
  };
  const gone = finding.state.state === 'orphaned';
  const statement = gone ? null : words.statement(finding.node.id);
  const answering = (review?.proposals ?? []).filter((each) => each.answers === finding.id);
  const tag = findingTag(finding, t);
  return (
    <article className="af-finding" data-testid="review-finding">
      <h3>
        {finding.id}{' '}
        {gone ? (
          t('reviewOnNode', { node: elementName(finding.node, language) })
        ) : (
          <>
            {t('reviewOn')}{' '}
            <ReferenceLink onClick={() => onShow(finding.node.id)} data-testid="review-finding-node">
              {elementName(finding.node, language)}
            </ReferenceLink>
          </>
        )}{' '}
        {tag && <span className="af-finding-tag">{tag}</span>}
      </h3>
      {statement && (
        <p className="datum-meta af-review-statement" data-testid="review-finding-statement">
          {statement}
        </p>
      )}
      <ul className="af-review-guidelines" data-testid="review-finding-guidelines">
        {finding.guidelines.map((id) => (
          <li key={id}>
            <ReferenceLink mono onClick={() => actions.openGuideline(id, finding.filedAgainst.role)}>
              {id}
            </ReferenceLink>
            {words.guidelineTitle(id) && <> {words.guidelineTitle(id)}</>}
          </li>
        ))}
      </ul>
      {finding.pass && <p className="datum-meta">{t('reviewFoundIn', { check: words.passName(finding.profile, finding.pass) })}</p>}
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
          {actions.propose && (
            <Button data-testid="review-confirm" onClick={() => run(() => actions.confirm(finding.id))}>
              {t('reviewStillApplies')}
            </Button>
          )}
        </div>
      )}
      {gone && <p data-testid="review-finding-orphaned">{t('reviewOrphanedText')}</p>}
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
      {answering.length > 0 && (
        <p data-testid="review-finding-proposals">
          {t('proposalAnsweredBy')}:{' '}
          {answering.map((each) => (
            <span key={each.id}>
              <ReferenceLink mono onClick={() => onProposal(each.id)}>
                {each.id}
              </ReferenceLink>{' '}
              <span className="af-finding-tag">{proposalTag(each, review?.open ?? null, t)}</span>{' '}
            </span>
          ))}
        </p>
      )}
      {!actions.propose ? (
        // While a proposal is open, nothing else in the review changes (PP8).
        <p className="datum-meta" data-testid="review-proposing">
          {t('proposalFindingsWait')}
        </p>
      ) : resolving ? (
        <form
          className="af-finding-resolve"
          onSubmit={(event) => {
            event.preventDefault();
            void actions.resolve(finding.id, note).then((why) => {
              setRefusal(why);
              if (why === null) {
                setNote('');
                setResolving(false);
              }
            });
          }}
        >
          <Field
            ref={noteField}
            label={t('reviewResolveNote')}
            value={note}
            autoComplete="off"
            onChange={(event) => setNote(event.target.value)}
            data-testid="review-resolve-note"
          />
          <Button onClick={() => setResolving(false)}>{t('cancel')}</Button>
          <Button type="submit" variant="primary" data-testid="review-resolve">
            {t('reviewResolve')}
          </Button>
        </form>
      ) : asking ? (
        <div className="af-finding-actions">
          <span>{t('reviewRemoveAsk', { id: finding.id })}</span>
          <Button onClick={() => setAsking(false)}>{t('cancel')}</Button>
          <Button variant="danger" data-testid="review-remove-confirm" onClick={() => run(() => actions.remove(finding.id))}>
            {t('reviewRemove')}
          </Button>
        </div>
      ) : (
        <div className="af-finding-actions">
          {finding.status.status === 'open' ? (
            <>
              <Button variant="primary" data-testid="review-resolve-start" onClick={() => setResolving(true)}>
                {t('reviewResolveStart')}
              </Button>
              {!gone && (
                <Button data-testid="review-propose" onClick={() => actions.propose?.(finding)}>
                  {t('reviewProposeFix')}
                </Button>
              )}
            </>
          ) : (
            <Button data-testid="review-reopen" onClick={() => run(() => actions.reopen(finding.id))}>
              {t('reviewReopen')}
            </Button>
          )}
          <Menu
            label={t('reviewMore')}
            trigger={
              <Button variant="ghost" icon={<ChevronDown />} data-testid="review-more">
                {t('reviewMore')}
              </Button>
            }
            onAction={(id) => {
              if (id === 'edit') setRefusal(actions.edit(finding));
              if (id === 'remove') setAsking(true);
            }}
          >
            <MenuItem id="edit">{t('reviewEdit')}</MenuItem>
            <MenuItem id="remove" danger>
              {t('reviewRemoveMenu')}
            </MenuItem>
          </Menu>
        </div>
      )}
      {refusal && (
        <p className="af-finding-refusal" role="alert">
          {refusal}
        </p>
      )}
    </article>
  );
}

/** A proposal whole: who made it, what it answers, its changes in words with what they write, and what can be done to it. */
function ProposalDetail({
  proposal,
  open,
  language,
  t,
  words,
  actions,
  canAct,
  onShow,
  onFinding,
  findingKnown,
}: {
  proposal: ReviewProposal;
  /** The proposal previewed, if one is. */
  open: string | null;
  language: Language;
  t: T;
  words: ReviewWords;
  actions: ProposalActions;
  /** False while a proposal is previewed: nothing else in the review changes (PP8). */
  canAct: boolean;
  onShow: (node: string) => void;
  onFinding: (id: string) => void;
  findingKnown: (id: string) => boolean;
}) {
  const [asking, setAsking] = useState(false);
  const [refusal, setRefusal] = useState<string | null>(null);
  const when = (at: number) => new Date(at).toLocaleString(language);
  const status = proposal.status.status;
  const previewing = proposal.id === open;
  const stale = status === 'open' && proposal.state === 'stale' && !previewing;
  const removable = status !== 'accepted';
  // Checked against the case as it is, and previewed when it still applies.
  const check = () => {
    void actions.remake(proposal.id).then((why) => {
      setRefusal(why);
      if (why === null) actions.open(proposal.id);
    });
  };
  return (
    <article className="af-finding" data-testid="review-proposal">
      <h3>
        {t('proposalShown', { id: proposal.id })} <span className="af-finding-tag">{proposalTag(proposal, open, t)}</span>
      </h3>
      {proposal.answers && (
        <p data-testid="review-proposal-answers">
          {t('proposalAnswers')}{' '}
          {findingKnown(proposal.answers) ? (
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
      {status === 'open' && proposal.after && (
        <p data-testid="review-proposal-after">{t('proposalBuiltOn', { id: proposal.after })}</p>
      )}
      {status === 'accepted' && proposal.status.status === 'accepted' && (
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
      {stale && (
        <p className="af-finding-stale" data-testid="review-proposal-stale">
          {t('proposalStaleText')}
          {proposalHeldWords(proposal, t, words.termName) && (
            <>
              {' '}
              <span data-testid="review-proposal-held">{proposalHeldWords(proposal, t, words.termName)}</span>
            </>
          )}
        </p>
      )}
      {status === 'open' &&
        proposalRenamedWords(proposal, t).map((line, index) => (
          <p key={index} className="datum-meta" data-testid="review-proposal-renamed">
            {line}
          </p>
        ))}
      <h4>{t('proposalChangesHeading', { count: proposal.changes.length })}</h4>
      {proposal.changes.length === 0 ? (
        <p className="datum-meta">{t('proposalNoChanges')}</p>
      ) : (
        <ol className="af-proposal-changes" data-testid="review-proposal-changes">
          {proposalLines(proposal, t, words.termName).map((line, index) => (
            <li key={index}>
              {line.parts.map((part, at) =>
                typeof part === 'string' ? (
                  <span key={at}>{part}</span>
                ) : (
                  <ReferenceLink key={at} mono onClick={() => onShow(part.node)}>
                    {part.label}
                  </ReferenceLink>
                ),
              )}
              {line.quotes.map((quote, at) => (
                <blockquote key={at} className="af-proposal-quote" data-testid="review-proposal-quote">
                  {quote}
                </blockquote>
              ))}
            </li>
          ))}
        </ol>
      )}
      {previewing ? (
        <p className="datum-meta" data-testid="review-proposal-shown">
          {t('proposalIsShown')}
        </p>
      ) : open !== null && status !== 'accepted' ? (
        <p className="datum-meta" data-testid="review-proposal-waits">
          {t('proposalAnotherShown', { id: open })}
        </p>
      ) : null}
      {asking ? (
        <div className="af-finding-actions">
          <span>{t('proposalRemoveAsk', { id: proposal.id })}</span>
          <Button onClick={() => setAsking(false)}>{t('cancel')}</Button>
          <Button
            variant="danger"
            data-testid="review-proposal-remove-confirm"
            onClick={() => {
              void actions.remove(proposal.id).then(setRefusal);
            }}
          >
            {t('proposalRemove')}
          </Button>
        </div>
      ) : (
        (canAct || previewing) &&
        (status === 'open' || removable) && (
          <div className="af-finding-actions">
            {canAct && status === 'open' && proposal.state === 'current' && (
              <>
                <Button variant="primary" data-testid="review-proposal-open" onClick={() => actions.open(proposal.id)}>
                  {t('proposalOpen')}
                </Button>
                {proposal.changes.length > 0 && !proposal.after && (
                  <Button data-testid="review-proposal-accept" onClick={() => actions.accept(proposal.id)}>
                    {t('proposalAccept')}
                  </Button>
                )}
                {proposal.chain.length > 1 && (
                  <Button data-testid="review-proposal-accept-chain" onClick={() => actions.acceptChain(proposal.id)}>
                    {t('proposalAcceptChain', { id: proposal.id, count: proposal.chain.length - 1 })}
                  </Button>
                )}
              </>
            )}
            {canAct && stale && (
              <Button variant="primary" data-testid="review-proposal-remake" onClick={check}>
                {t('proposalRemake')}
              </Button>
            )}
            {canAct && status === 'open' && (
              <Button data-testid="review-proposal-reject" onClick={() => actions.reject(proposal.id)}>
                {t('proposalReject')}
              </Button>
            )}
            {removable && (
              <Menu
                label={t('reviewMore')}
                trigger={
                  <Button variant="ghost" icon={<ChevronDown />} data-testid="review-proposal-more">
                    {t('reviewMore')}
                  </Button>
                }
                onAction={(id) => {
                  if (id === 'remove') setAsking(true);
                }}
              >
                <MenuItem id="remove" danger>
                  {t('proposalRemoveMenu')}
                </MenuItem>
              </Menu>
            )}
          </div>
        )
      )}
      {refusal && (
        <p className="af-finding-refusal" role="alert">
          {refusal}
        </p>
      )}
    </article>
  );
}

/** What was looked at on one element and found nothing: each check, by whom, and whether the element changed since. */
function CheckedDetail({
  marks,
  language,
  t,
  words,
  onShow,
}: {
  marks: readonly ReviewMark[];
  language: Language;
  t: T;
  words: ReviewWords;
  onShow: (node: string) => void;
}) {
  const [first] = marks;
  return (
    <article className="af-finding" data-testid="review-checked">
      <h3>
        <ReferenceLink onClick={() => onShow(first.node.id)}>{elementName(first.node, language)}</ReferenceLink>
      </h3>
      <ul>
        {marks.map((mark) => (
          <li key={`${mark.profile ?? ''}:${mark.pass ?? ''}`}>
            {t('reviewCheckedLine', {
              check: words.passName(mark.profile, mark.pass),
              who: mark.client ? t('reviewAgentTag', { client: mark.client }) : (mark.by ?? t('reviewReviewerNone')),
              time: new Date(mark.at).toLocaleString(language),
            })}
            {mark.state.state === 'stale' && <span className="af-finding-tag"> {t('reviewStaleTag')}</span>}
          </li>
        ))}
      </ul>
    </article>
  );
}
