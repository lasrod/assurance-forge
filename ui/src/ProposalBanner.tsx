// The proposal open (milestone 4, step 2, PP8): the banner beside the zoom
// controls that says the case shown is the proposal's, and the dialogs that
// accept or reject it.

import { useState } from 'react';
import type { Proposing } from './core/Core';
import { Button, Checkbox, Dialog, Field } from './design';
import { elementName } from './i18n/problems';
import type { Language, MessageKey } from './i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/**
 * Says which proposal is shown, the finding it answers, how many changes it
 * makes and what it removes, with Accept…, Reject… and Close.
 */
export function ProposalBanner({
  id,
  proposing,
  language,
  t,
  onAccept,
  onReject,
  onClose,
}: {
  /** The proposal open. */
  id: string;
  /** What it changes, of the revision shown; null until read. */
  proposing: Proposing | null;
  language: Language;
  t: T;
  onAccept: () => void;
  onReject: () => void;
  onClose: () => void;
}) {
  const answers = proposing?.answers ?? null;
  const removed = proposing?.removed ?? [];
  return (
    <div className="af-proposal-banner" role="status" data-testid="proposal-banner">
      <span className="af-proposal-name">{answers ? t('proposalAnswering', { id, finding: answers }) : t('proposalShown', { id })}</span>
      {proposing && <span data-testid="proposal-commands">{t('proposalCommands', { count: proposing.commands })}</span>}
      {removed.length > 0 && (
        <span data-testid="proposal-removes">{t('proposalRemoves', { nodes: removed.map((node) => elementName(node, language)).join(', ') })}</span>
      )}
      <Button variant="primary" data-testid="proposal-accept" onClick={onAccept}>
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
  open,
  t,
  onAccept,
  onCancel,
}: {
  id: string;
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
      title={t('proposalAcceptTitle', { id })}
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
      <p>{t('proposalAcceptText')}</p>
      {finding && (
        <Checkbox
          data-testid="proposal-accept-resolve"
          label={t('proposalAcceptResolve', { finding })}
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
  open,
  t,
  onReject,
  onCancel,
}: {
  id: string;
  open: boolean;
  t: T;
  onReject: (note: string) => void;
  onCancel: () => void;
}) {
  const [note, setNote] = useState('');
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
          <Button variant="danger" data-testid="proposal-reject-confirm" onClick={() => onReject(note)}>
            {t('proposalRejectConfirm')}
          </Button>
        </>
      )}
    >
      <Field label={t('proposalRejectNote')} value={note} onChange={(event) => setNote(event.target.value)} data-testid="proposal-reject-note" />
    </Dialog>
  );
}
