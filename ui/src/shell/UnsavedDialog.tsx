import { Button, Dialog } from '../design';
import type { MessageKey } from '../i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** Names as one, in the interface language: "3 findings, 2 proposals and 4 checks". */
export type ListOf = (items: readonly string[]) => string;

/** What a review holds that is not saved: findings, proposals, checks marked as having found nothing, review requests, decisions on reports a change affects. */
export interface Held {
  findings: number;
  proposals: number;
  marks: number;
  requests?: number;
  decisions?: number;
  suggestions?: number;
}

/** Each count held, with its words, whose singular the count chooses. */
function countsHeld(held: Held): { count: number; words: MessageKey }[] {
  return [
    { count: held.findings, words: 'countFindings' as const },
    { count: held.proposals, words: 'countProposals' as const },
    { count: held.marks, words: 'countChecks' as const },
    { count: held.requests ?? 0, words: 'countRequests' as const },
    { count: held.decisions ?? 0, words: 'countDecisions' as const },
    { count: held.suggestions ?? 0, words: 'countSuggestions' as const },
  ].filter((each) => each.count > 0);
}

/**
 * What a review holds that is not saved, as counts: "3 findings, 2
 * proposals and 4 checks", "1 finding"; empty when it holds none of them.
 */
export function heldCounts(held: Held, t: T, list: ListOf): string {
  return list(countsHeld(held).map((each) => t(each.words, { count: each.count })));
}

/** How many things the counts name: an English verb agrees with it, "1 finding is", "1 finding and 1 proposal are". */
export function heldTotal(held: Held): number {
  return countsHeld(held).reduce((total, each) => total + each.count, 0);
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
  decisions,
  suggestions,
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
  /** And its decisions on reports a change affects (#1489). */
  decisions: number;
  /** And what agents suggested be decided of them. */
  suggestions: number;
  open: boolean;
  t: T;
  list: ListOf;
  onCancel: () => void;
  onClose: () => void;
  onSave: () => void;
}) {
  const counts = heldCounts({ findings, proposals, marks, decisions, suggestions }, t, list);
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
        {/* Only review requests changed (DL16), or something was taken back: nothing to count. */}
        {counts === '' ? t('losingTextChanges') : t('losingNotSaved', { counts, count: heldTotal({ findings, proposals, marks, decisions, suggestions }) })}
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
 * Asks before a text the core refused is lost with the open file (S11):
 * it is in its field alone, so no save keeps it and none is offered.
 * Changes to the case not saved are asked about here too, once.
 */
export function UnappliedTextDialog({
  name,
  asked,
  t,
  onBack,
  onWithout,
}: {
  /** The open file's name. */
  name: string;
  /** How many texts, whether the case has changes not saved, and whether the file is closed, not another opened; null for no question. */
  asked: { count: number; modified: boolean; closes: boolean } | null;
  t: T;
  onBack: () => void;
  onWithout: () => void;
}) {
  const { count = 1, modified = false, closes = false } = asked ?? {};
  const title: MessageKey = closes ? (modified ? 'unappliedCloseUnsaved' : 'unappliedClose') : modified ? 'unappliedOpenUnsaved' : 'unappliedOpen';
  // The text and the changes are more than one thing.
  const things = modified ? count + 1 : count;
  return (
    <Dialog
      role="alertdialog"
      title={t(title, { count, name })}
      open={asked !== null}
      onOpenChange={(next) => {
        if (!next) onBack();
      }}
      actions={(close) => (
        <>
          <Button data-testid="unapplied-back" onClick={close}>
            {t('unappliedBack')}
          </Button>
          <Button variant="danger" data-testid="unapplied-without" onClick={onWithout}>
            {t(closes ? 'unappliedCloseWithout' : 'unappliedOpenWithout', { count: things })}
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
      // The review's name, which the title asks about (#1148).
      description={<span data-testid="beside-name">{name}</span>}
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
    />
  );
}
