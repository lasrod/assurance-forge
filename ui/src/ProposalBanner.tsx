// The proposal open (milestone 4, step 2, PP8): the banner beside the zoom
// controls that says the case shown is the proposal's, and the dialogs that
// accept or reject it.

import { useState } from 'react';
import type { Proposing } from './core/Core';
import { Button, Checkbox, ChevronDown, ChevronUp, Dialog, Field } from './design';
import { elementName } from './i18n/problems';
import type { Language, MessageKey } from './i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/**
 * Says that the diagram shows a proposal previewed, whose it is, how many
 * changes it makes (a button that shows them in the Review tab), what it
 * removes, and that edits go into it; steps through the nodes it marks; and
 * offers Accept…, Reject… and Back to the case. A legend says what the marks
 * on the diagram mean.
 */
export function ProposalBanner({
  id,
  client,
  proposing,
  marked,
  language,
  t,
  after = null,
  onAccept,
  onReject,
  onClose,
  onShowChanges,
  onStep,
}: {
  /** The proposal previewed. */
  id: string;
  /** The agent that made it, in words, if one did. */
  client: string | null;
  /** What it changes, of the revision shown; null until read. */
  proposing: Proposing | null;
  /** The nodes it marks on the diagram, added or changed, in the order stepped through. */
  marked: readonly string[];
  language: Language;
  t: T;
  /** Accepted only with the one it is built on, or after it: Accept is off. */
  after?: string | null;
  onAccept: () => void;
  onReject: () => void;
  onClose: () => void;
  onShowChanges: () => void;
  /** Selects and shows a marked node. */
  onStep: (node: string) => void;
}) {
  const [at, setAt] = useState(-1);
  const answers = proposing?.answers ?? null;
  const removed = proposing?.removed ?? [];
  const step = (by: number) => {
    if (marked.length === 0) return;
    // The first step back goes to the last.
    const from = at < 0 && by < 0 ? 0 : at;
    const next = (((from + by) % marked.length) + marked.length) % marked.length;
    setAt(next);
    onStep(marked[next]);
  };
  return (
    <div className="af-proposal-banner" role="status" data-testid="proposal-banner">
      <span className="af-proposal-name">
        {client !== null ? t('proposalPreviewingFrom', { id, client }) : t('proposalPreviewing', { id })}
        {answers && <> · {t('proposalAnswersTag', { finding: answers })}</>}
      </span>
      {proposing && (
        <Button variant="ghost" data-testid="proposal-commands" onClick={onShowChanges}>
          {t('proposalCommands', { count: proposing.commands })}
        </Button>
      )}
      {marked.length > 0 && (
        <span className="af-proposal-step">
          <Button variant="ghost" iconOnly icon={<ChevronUp />} aria-label={t('proposalStepBack')} title={t('proposalStepBack')} data-testid="proposal-step-back" onClick={() => step(-1)} />
          <Button variant="ghost" iconOnly icon={<ChevronDown />} aria-label={t('proposalStepNext')} title={t('proposalStepNext')} data-testid="proposal-step-next" onClick={() => step(1)} />
        </span>
      )}
      {removed.length > 0 && (
        <span data-testid="proposal-removes">{t('proposalRemoves', { nodes: removed.map((node) => elementName(node, language)).join(', ') })}</span>
      )}
      <span className="datum-meta af-proposal-legend" data-testid="proposal-legend">
        <span className="af-proposal-key af-proposal-key-added" aria-hidden="true" /> {t('proposalLegendAdded')}{' '}
        <span className="af-proposal-key af-proposal-key-changed" aria-hidden="true" /> {t('proposalLegendChanged')}
        {proposing?.after && (
          <span data-testid="proposal-legend-theirs">
            {' '}
            <span className="af-proposal-key af-proposal-key-theirs" aria-hidden="true" /> {t('proposalLegendTheirs', { ids: proposing.after.ids.join(', ') })}
          </span>
        )}
      </span>
      <span className="datum-meta" data-testid="proposal-edits-note">
        {t('proposalEditsGoIn')}
      </span>
      <Button
        variant="primary"
        data-testid="proposal-accept"
        onClick={onAccept}
        disabled={after !== null}
        title={after !== null ? t('proposalAcceptAfterFirst', { id: after }) : undefined}
      >
        {t('proposalAccept')}
      </Button>
      <Button data-testid="proposal-reject" onClick={onReject}>
        {t('proposalReject')}
      </Button>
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
  changes,
  chain = [],
  open,
  t,
  onAccept,
  onCancel,
}: {
  id: string;
  /** Accepted as a chain (AU4): it and those built on it, in order, each with its changes in a line. */
  chain?: readonly string[];
  /** How many changes it makes. */
  changes: number;
  /** The open finding it answers, if any. */
  finding: string | null;
  open: boolean;
  t: T;
  onAccept: (resolve: boolean) => void;
  onCancel: () => void;
}) {
  const [resolve, setResolve] = useState(true);
  return (
    <Dialog
      title={chain.length > 1 ? t('proposalAcceptChain', { id, count: chain.length - 1 }) : t('proposalAcceptTitle', { id })}
      open={open}
      onOpenChange={(next) => {
        if (!next) onCancel();
      }}
      actions={(close) => (
        <>
          <Button onClick={close}>{t('cancel')}</Button>
          <Button variant="primary" data-testid="proposal-accept-confirm" onClick={() => onAccept(finding !== null && resolve)}>
            {t('proposalAcceptConfirm')}
          </Button>
        </>
      )}
    >
      {chain.length > 1 ? (
        <>
          <p>{t('proposalAcceptChainText')}</p>
          <ul data-testid="proposal-accept-chain">
            {chain.map((each) => (
              <li key={each} className="datum-mono">
                {each}
              </li>
            ))}
          </ul>
        </>
      ) : (
        <p>{t('proposalAcceptText', { count: changes })}</p>
      )}
      {finding && (
        <Checkbox
          data-testid="proposal-accept-resolve"
          label={chain.length > 1 ? t('proposalAcceptChainResolve') : t('proposalAcceptResolve', { finding })}
          checked={resolve}
          onChange={(event) => setResolve(event.target.checked)}
        />
      )}
    </Dialog>
  );
}

/** Rejects a proposal, with an optional note of why (PP6). */
export function RejectProposalDialog({
  id,
  builtOnIt = [],
  open,
  t,
  onReject,
  onCancel,
}: {
  id: string;
  /** The undecided proposals built on it, which its rejection leaves stale (AU4). */
  builtOnIt?: readonly string[];
  open: boolean;
  t: T;
  /** With `those`, the proposals built on it are rejected too, with the same note. */
  onReject: (note: string, those: readonly string[]) => void;
  onCancel: () => void;
}) {
  const [note, setNote] = useState('');
  const [those, setThose] = useState(false);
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
          <Button variant="danger" data-testid="proposal-reject-confirm" onClick={() => onReject(note, those ? builtOnIt : [])}>
            {t('proposalRejectConfirm')}
          </Button>
        </>
      )}
    >
      <Field label={t('proposalRejectNote')} value={note} onChange={(event) => setNote(event.target.value)} data-testid="proposal-reject-note" />
      {builtOnIt.length > 0 && (
        <>
          <p data-testid="proposal-reject-built-on">{t('proposalRejectBuiltOn', { ids: builtOnIt.join(', ') })}</p>
          <Checkbox
            data-testid="proposal-reject-those"
            label={t('proposalRejectThoseToo')}
            checked={those}
            onChange={(event) => setThose(event.target.checked)}
          />
        </>
      )}
    </Dialog>
  );
}
