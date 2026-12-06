import { Button, Dialog } from './design';
import type { MessageKey } from './i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** Names as one, in the interface language: "3 findings, 2 proposals and 4 checks". */
export type ListOf = (items: readonly string[]) => string;

/**
 * What a review holds that is not saved, as counts: "3 findings, 2
 * proposals and 4 checks"; empty when it holds none of them.
 */
export function heldCounts(held: { findings: number; proposals: number; marks: number; requests?: number }, t: T, list: ListOf): string {
  const counts = [
    held.findings > 0 ? t('countFindings', { count: held.findings }) : null,
    held.proposals > 0 ? t('countProposals', { count: held.proposals }) : null,
    held.marks > 0 ? t('countChecks', { count: held.marks }) : null,
    (held.requests ?? 0) > 0 ? t('countRequests', { count: held.requests ?? 0 }) : null,
  ].filter((each): each is string => each !== null);
  return list(counts);
}

/**
 * Asks before changes that are not saved would be lost: by Close, Open, a
 * recent file, a dropped file or closing the window (plan decision S8).
 * Save saves first and goes on only if the save was made; Don't save goes
 * on without; Cancel does neither.
 */
/**
 * Asks before the review's changes not saved to a report are lost (RR8, as
 * FI11 and PP11 asked before): closing the file, opening another or
 * quitting drops them. Save Review saves them first and goes on only if
 * it was saved; Close goes on without; Cancel keeps everything as it is.
 */
export function LosingDialog({
  findings,
  proposals,
  marks,
  open,
  t,
  list,
  onCancel,
  onClose,
  onSave,
}: {
  findings: number;
  /** And its proposals (PP11). */
  proposals: number;
  /** And its passes marked as having found nothing (PK7). */
  marks: number;
  open: boolean;
  t: T;
  list: ListOf;
  onCancel: () => void;
  onClose: () => void;
  onSave: () => void;
}) {
  const counts = heldCounts({ findings, proposals, marks }, t, list);
  return (
    <Dialog
      role="alertdialog"
      title={t('losingTitle')}
      open={open}
      onOpenChange={(next) => {
        if (!next) onCancel();
      }}
      actions={(close) => (
        <>
          <Button onClick={close}>{t('cancel')}</Button>
          <Button variant="danger" data-testid="losing-close" onClick={onClose}>
            {t('losingClose')}
          </Button>
          <Button variant="primary" data-testid="losing-save" onClick={onSave}>
            {t('losingSave')}
          </Button>
        </>
      )}
    >
      <p data-testid="losing-text">
        {/* Only review requests changed (DL16): nothing to count. */}
        {counts === '' ? t('losingTextChanges') : t('losingNotSaved', { counts })}
      </p>
    </Dialog>
  );
}

export function UnsavedDialog({
  name,
  open,
  t,
  onSave,
  onDiscard,
  onCancel,
}: {
  /** The open file's name. */
  name: string;
  open: boolean;
  t: T;
  onSave: () => void;
  onDiscard: () => void;
  onCancel: () => void;
}) {
  return (
    <Dialog
      role="alertdialog"
      title={t('unsavedTitle', { name })}
      open={open}
      onOpenChange={(next) => {
        if (!next) onCancel();
      }}
      actions={(close) => (
        <>
          <Button onClick={close}>{t('cancel')}</Button>
          <Button variant="danger" data-testid="unsaved-discard" onClick={onDiscard}>
            {t('dontSave')}
          </Button>
          <Button variant="primary" data-testid="unsaved-save" onClick={onSave}>
            {t('save')}
          </Button>
        </>
      )}
    >
      {/* The title asks it all (DU1). */}
      {null}
    </Dialog>
  );
}

/**
 * Asks before a review report replaces a review with changes not saved to
 * a report (RR6).
 */
export function ReplaceReviewDialog({ open, t, onCancel, onReplace }: { open: boolean; t: T; onCancel: () => void; onReplace: () => void }) {
  return (
    <Dialog
      role="alertdialog"
      title={t('replaceReviewTitle')}
      open={open}
      onOpenChange={(next) => {
        if (!next) onCancel();
      }}
      actions={(close) => (
        <>
          <Button onClick={close}>{t('cancel')}</Button>
          <Button variant="danger" data-testid="replace-review" onClick={onReplace}>
            {t('replaceReview')}
          </Button>
        </>
      )}
    >
      {/* The title asks it all (DU3). */}
      {null}
    </Dialog>
  );
}

/** Offers the review report beside a case the desktop opens (RR9). */
export function BesideReviewDialog({ name, t, onNot, onOpen }: { name: string; t: T; onNot: () => void; onOpen: () => void }) {
  return (
    <Dialog
      title={t('besideTitle')}
      open
      onOpenChange={(next) => {
        if (!next) onNot();
      }}
      actions={(close) => (
        <>
          <Button onClick={close}>{t('besideNot')}</Button>
          <Button variant="primary" data-testid="beside-open" onClick={onOpen}>
            {t('besideOpen')}
          </Button>
        </>
      )}
    >
      <p data-testid="beside-name">
        {name}
      </p>
    </Dialog>
  );
}
