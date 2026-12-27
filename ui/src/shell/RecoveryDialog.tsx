import { Button, Dialog, HelpTip } from '../design';
import type { MessageKey } from '../i18n/messages';
import { useDiscardOnce } from './discardOnce';
import { recoveryReason } from './recoveryOffers';
import { heldCounts, type ListOf } from './UnsavedDialog';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** A copy of changes not saved, found when its file was opened. */
export interface OfferedRecovery {
  name: string;
  /** When it was written, in milliseconds since 1970. */
  writtenAt: number;
  /** Whether the file holds what it held when the changes began (R6). */
  baseMatches: boolean;
  /** How many review findings it holds (FI12). */
  findings: number;
  /** And proposals (PP11). */
  proposals: number;
  /** And passes marked as having found nothing (PK8). */
  marks: number;
  /** And review requests (DL16). */
  requests: number;
  /** And decisions on reports a change affects (#1489). */
  decisions: number;
  /** And what agents suggested be decided of them. */
  suggestions: number;
  /** It holds a review alone, of a file of this name open read-only with other content (#1027). */
  reviewOfOtherFile: boolean;
  /** One of another session's, kept beside the file's own (#1062, #1828) and offered after it (#1088). */
  earlier?: boolean;
}

/**
 * Asks, before anything else, whether to restore the changes a copy kept
 * when the application ended without closing the file (plan decision R5).
 * Restore makes them one change, which Edit ▸ Undo takes back, and says so
 * after (DRc4 of docs/roadmap/ui-text.md), so it is the answer that loses
 * nothing: Escape restores too, and the question starts on it. Discard
 * deletes the copy.
 */
export function RecoveryDialog({
  offered,
  time,
  asksWhere,
  t,
  list,
  onRestore,
  onDiscard,
}: {
  offered: OfferedRecovery | null;
  /** When the copy was written, in the interface language. */
  time: string;
  /** Whether Save asks where after restoring a copy of other content (the desktop). */
  asksWhere: boolean;
  t: T;
  list: ListOf;
  onRestore: () => void;
  onDiscard: () => void;
}) {
  const name = offered?.name ?? '';
  const also = offered ? heldCounts(offered, t, list) : '';
  const once = useDiscardOnce(offered);
  return (
    <Dialog
      role="alertdialog"
      // The kept report's question waits until this has gone (#1071).
      className="af-recovery-question"
      title={t('recoveryTitle', { name })}
      open={offered !== null}
      onOpenChange={(next) => {
        if (!next) onRestore();
      }}
      actions={() => (
        <>
          <Button variant="danger" data-testid="recovery-discard" onClick={once(onDiscard)}>
            {t('discard')}
          </Button>
          {/* A destructive confirmation starts on the safe choice (DATUM's component contract, Overlays; #1059): DATUM's alert dialog starts on its first action that is not danger. */}
          <Button variant="primary" data-testid="recovery-restore" onClick={onRestore}>
            {t('restore')}
          </Button>
        </>
      )}
    >
      <p data-testid="recovery-intro">{t(offered?.earlier ? 'recoveryIntroEarlier' : 'recoveryIntro', { time })}</p>
      {/* A risk: said in a short line, with what restoring then does behind its warning sign (DRc2). */}
      {/* A review alone, of another file of this name (#1027): restored, it changes no content, but its findings go on other elements. */}
      {offered?.reviewOfOtherFile && (
        <p data-testid="recovery-other-review">
          {t('recoveryOtherReview')}
          <HelpTip
            tone="warning"
            warningLead={t('warningLead')}
            label={t('recoveryBaseChangedAbout')}
            text={t('recoveryOtherReviewTip')}
            data-testid="recovery-other-review-tip"
          />
        </p>
      )}
      {offered && !offered.baseMatches && !offered.reviewOfOtherFile && (
        <p data-testid="recovery-base-changed">
          {t(asksWhere ? 'recoveryBaseChanged' : 'recoveryBaseChangedWeb')}
          <HelpTip
            tone="warning"
            warningLead={t('warningLead')}
            label={t('recoveryBaseChangedAbout')}
            text={t(asksWhere ? 'recoveryBaseChangedTip' : 'recoveryBaseChangedWebTip')}
            data-testid="recovery-base-changed-tip"
          />
        </p>
      )}
      {/* What else comes back with it, counted (DRc3). */}
      {also !== '' && <p data-testid="recovery-also">{t('recoveryAlso', { counts: also })}</p>}
    </Dialog>
  );
}

/**
 * Asks whether to discard a copy of changes this version cannot read, which
 * was set aside (R7; decided by the maintainer on 27 December 2026, #1783).
 * It is kept unless the user chooses Discard: a later version may read it,
 * so the question starts on Keep it, and Escape keeps it.
 */
export function UnreadCopyDialog({
  name,
  asked,
  t,
  onKeep,
  onDiscard,
}: {
  name: string;
  /** Why it cannot be read, an `AF-RECOVER-*` code, and whether it is `another` than one asked about before; null while none is asked about. */
  asked: { code: string; another: boolean } | null;
  t: T;
  onKeep: () => void;
  onDiscard: () => void;
}) {
  const once = useDiscardOnce(asked);
  return (
    <Dialog
      role="alertdialog"
      // As the recovery question: what is asked after it waits until it has gone.
      className="af-recovery-question"
      title={t(asked?.another ? 'unreadCopyTitleAnother' : 'unreadCopyTitle', { name })}
      open={asked !== null}
      onOpenChange={(next) => {
        if (!next) onKeep();
      }}
      actions={() => (
        <>
          <Button variant="danger" data-testid="unread-copy-discard" onClick={once(onDiscard)}>
            {t('discard')}
          </Button>
          <Button variant="primary" data-testid="unread-copy-keep" onClick={onKeep}>
            {t('unreadCopyKeep')}
          </Button>
        </>
      )}
    >
      <p data-testid="unread-copy">{t('unreadCopyText', { reason: asked === null ? '' : recoveryReason(asked.code, t) })}</p>
    </Dialog>
  );
}
