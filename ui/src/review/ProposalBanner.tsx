// The proposal open (milestone 4, step 2, PP8): the banner beside the zoom
// controls that says the case shown is the proposal's, and the dialogs that
// accept or reject it. Accept… and Reject… are the Review tab's, beside the
// proposal chosen there (RT9); the banner goes back to the case.

import { useId, useState } from 'react';
import type { Proposing } from '../core/Core';
import type { ReactNode } from 'react';
import { ArrowDown, ArrowUp, Button, Checkbox, Dialog, Field, Tooltip } from '../design';
import { elementName } from '../i18n/problems';
import type { Language, MessageKey } from '../i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/**
 * Says that the diagram shows a proposal previewed, whose it is, why it is
 * proposed (AU8), how many
 * changes it makes (a button that shows them in the Review tab) and what it
 * removes; steps through the nodes it marks; and offers Back to the case.
 * That edits go into it is said once, as it starts (PB1 of
 * docs/roadmap/ui-text.md), by the status line: the banner is no live
 * region (#990). A legend says what the marks on the diagram mean.
 * It is accepted or rejected in the Review tab, where it is chosen (RT9).
 */
export function ProposalBanner({
  id,
  client,
  why = null,
  proposing,
  marked,
  language,
  t,
  onClose,
  onShowChanges,
  onStep,
}: {
  /** The proposal previewed. */
  id: string;
  /** The agent that made it, in words, if one did. */
  client: string | null;
  /** Why it is proposed, as whoever proposed it wrote it (AU8). */
  why?: string | null;
  /** What it changes, of the revision shown; null until read. */
  proposing: Proposing | null;
  /** The nodes it marks on the diagram, added or changed, in the order stepped through. */
  marked: readonly string[];
  language: Language;
  t: T;
  onClose: () => void;
  onShowChanges: () => void;
  /** Selects and shows a marked node. */
  onStep: (node: string) => void;
}) {
  const [at, setAt] = useState(-1);
  const answers = proposing?.answers ?? null;
  const removed = proposing?.removed ?? [];
  // A relationship it gives other premises keeps its description (#945).
  const described = proposing?.described ?? [];
  const step = (by: number) => {
    if (marked.length === 0) return;
    // The first step back goes to the last.
    const from = at < 0 && by < 0 ? 0 : at;
    const next = (((from + by) % marked.length) + marked.length) % marked.length;
    setAt(next);
    onStep(marked[next]);
  };
  return (
    <div className="af-proposal-banner" data-testid="proposal-banner">
      <span className="af-proposal-name">
        {client !== null ? t('proposalPreviewingFrom', { id, client }) : t('proposalPreviewing', { id })}
        {answers && <> · {t('proposalAnswersTag', { finding: answers })}</>}
      </span>
      {/* Why, in one line; whole in its title (AU8). */}
      {why && (
        <span className="af-proposal-why" title={why} data-testid="proposal-why">
          {t('proposalWhyTag', { why })}
        </span>
      )}
      {proposing && (
        <Button variant="ghost" data-testid="proposal-commands" onClick={onShowChanges}>
          {t('proposalCommands', { count: proposing.commands })}
        </Button>
      )}
      {marked.length > 0 && (
        <span className="af-proposal-step">
          <Tooltip text={t('proposalStepBack')}>
            <Button variant="ghost" iconOnly icon={<ArrowUp />} aria-label={t('proposalStepBack')} data-testid="proposal-step-back" onClick={() => step(-1)} />
          </Tooltip>
          <Tooltip text={t('proposalStepNext')}>
            <Button variant="ghost" iconOnly icon={<ArrowDown />} aria-label={t('proposalStepNext')} data-testid="proposal-step-next" onClick={() => step(1)} />
          </Tooltip>
        </span>
      )}
      {removed.length > 0 && (
        <span data-testid="proposal-removes">{t('proposalRemoves', { nodes: removed.map((node) => elementName(node, language)).join(t('listSeparator')) })}</span>
      )}
      {described.length > 0 && (
        <span data-testid="proposal-described">{t(described.length > 1 ? 'proposalDescribedMany' : 'proposalDescribed', { identifiers: described.join(t('listSeparator')) })}</span>
      )}
      <span className="datum-meta af-proposal-legend" data-testid="proposal-legend">
        <span className="af-proposal-key af-proposal-key-added" aria-hidden="true" /> {t('proposalLegendAdded')}{' '}
        <span className="af-proposal-key af-proposal-key-changed" aria-hidden="true" /> {t('proposalLegendChanged')}
        {proposing?.after && (
          <span data-testid="proposal-legend-theirs">
            {' '}
            <span className="af-proposal-key af-proposal-key-theirs" aria-hidden="true" /> {t('proposalLegendTheirs', { ids: proposing.after.ids.join(t('listSeparator')) })}
          </span>
        )}
      </span>
      <Button data-testid="proposal-close" onClick={onClose}>
        {t('proposalClose')}
      </Button>
    </div>
  );
}

/**
 * Accepts a proposal as one change Undo takes back (PP5). When it answers a
 * finding still open, **Resolve** is ticked: the finding is resolved, noted
 * as resolved by this proposal.
 */
export function AcceptProposalDialog({
  id,
  finding,
  chain = [],
  title,
  summaryOf,
  pattern = false,
  open,
  t,
  recorded = null,
  checking = false,
  onAccept,
  onCancel,
}: {
  id: string;
  /** A new pattern (TP18 b): accepted, it opens as a new pattern, and the case does not change. */
  pattern?: boolean;
  /** Accepted as a chain (AU4): it and those built on it, in order, each with its changes in a line. */
  chain?: readonly string[];
  /** What accepting `chain` is called, as the button that asked says it. */
  title?: string;
  /** What a proposal of `chain` changes, in a line. */
  summaryOf?: (id: string) => ReactNode;
  /** The open finding it answers, if any. */
  finding: string | null;
  open: boolean;
  t: T;
  /** Who the accept is recorded as, and a way to change it (RT10). */
  recorded?: ReactNode;
  /** The review is being checked: what the dialog shows may be an older revision's, so nothing is accepted from it (RS10). */
  checking?: boolean;
  onAccept: (resolve: boolean) => void;
  onCancel: () => void;
}) {
  const [resolve, setResolve] = useState(true);
  const asked = title ?? (chain.length > 1 ? t('proposalAcceptChain', { id, count: chain.length - 1 }) : t('proposalAcceptTitle', { id }));
  return (
    <Dialog
      // As the button that opened it, without its dots.
      title={asked.replace(/…$/, '')}
      // The title asks it; Undo is said after (UT3). A new pattern says where it goes, which describes the
      // dialog; otherwise nothing does, not the list or the checkbox (#1148).
      description={pattern ? <span data-testid="proposal-accept-pattern">{t('proposalAcceptPattern')}</span> : undefined}
      open={open}
      onOpenChange={(next) => {
        if (!next) onCancel();
      }}
      actions={(close) => (
        <>
          <Button onClick={close}>{t('cancel')}</Button>
          <Button variant="primary" unavailable={checking} reason={t('checking')} data-testid="proposal-accept-confirm" onClick={() => !checking && onAccept(finding !== null && resolve)}>
            {t('proposalAcceptConfirm')}
          </Button>
        </>
      )}
    >
      {/* A chain lists what it accepts, in that order; the role is said as Safari drops a list with no marker. */}
      {chain.length > 1 && (
        <ol role="list" className="af-proposal-chain" data-testid="proposal-accept-chain">
          {chain.map((each) => (
            <li key={each}>
              <span className="datum-mono">{each}</span>
              {summaryOf && <> · {summaryOf(each)}</>}
            </li>
          ))}
        </ol>
      )}
      {finding && (
        <Checkbox
          data-testid="proposal-accept-resolve"
          label={chain.length > 1 ? t('proposalAcceptChainResolve') : t('proposalAcceptResolve', { finding })}
          checked={resolve}
          onChange={(event) => setResolve(event.target.checked)}
        />
      )}
      {recorded}
    </Dialog>
  );
}

/** What accepting the last of `needed` with the others, which it is built on, is called (#1649). */
export function acceptNeededWords(needed: readonly string[], t: T): string {
  const id = needed.at(-1) ?? '';
  return needed.length === 2 ? t('proposalAcceptTwo', { first: needed[0] ?? '', id }) : t('proposalAcceptNeeded', { id, count: needed.length - 1 });
}

/** Rejects a proposal, with an optional note of why (PP6). */
export function RejectProposalDialog({
  id,
  builtOnIt = [],
  open,
  t,
  recorded = null,
  checking = false,
  onReject,
  onCancel,
}: {
  id: string;
  /** The undecided proposals built on it, which its rejection leaves stale (AU4). */
  builtOnIt?: readonly string[];
  open: boolean;
  t: T;
  /** Who the rejection is recorded as, and a way to change it (RT10). */
  recorded?: ReactNode;
  /** The review is being checked: nothing is rejected from what may be an older revision's (RS10). */
  checking?: boolean;
  /** With `those`, the proposals built on it are rejected too, with the same note. */
  onReject: (note: string, those: readonly string[]) => void;
  onCancel: () => void;
}) {
  const [note, setNote] = useState('');
  const [those, setThose] = useState(false);
  const builtOnId = useId();
  return (
    <Dialog
      title={t('proposalRejectTitle', { id })}
      open={open}
      onOpenChange={(next) => {
        if (!next) onCancel();
      }}
      actions={(close) => (
        <>
          <Button onClick={close}>{t('cancel')}</Button>
          <Button variant="danger" unavailable={checking} reason={t('checking')} data-testid="proposal-reject-confirm" onClick={() => !checking && onReject(note, those ? builtOnIt : [])}>
            {t('proposalRejectConfirm')}
          </Button>
        </>
      )}
    >
      <Field multiline label={t('proposalRejectNote')} value={note} onChange={(event) => setNote(event.target.value)} data-testid="proposal-reject-note" />
      {builtOnIt.length > 0 && (
        <div className="af-reject-built-on">
          <span id={builtOnId} data-testid="proposal-reject-built-on">
            {t('proposalRejectBuiltOn', { ids: builtOnIt.join(t('listSeparator')) })}
          </span>
          {/* Described by which they are, as the dialog is described by nothing (#1148). */}
          <Checkbox
            aria-describedby={builtOnId}
            data-testid="proposal-reject-those"
            label={t('proposalRejectThoseToo')}
            checked={those}
            onChange={(event) => setThose(event.target.checked)}
          />
        </div>
      )}
      {recorded}
    </Dialog>
  );
}
