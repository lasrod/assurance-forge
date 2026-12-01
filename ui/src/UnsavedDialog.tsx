import { Button, Dialog } from './design';
import type { MessageKey } from './i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/**
 * Asks before changes that are not saved would be lost: by Close, Open, a
 * recent file, a dropped file or closing the window (plan decision S8).
 * Save saves first and goes on only if the save was made; Don't save goes
 * on without; Cancel does neither.
 */
/**
 * Asks before the review's findings are lost (FI11): they are not saved with
 * the case, and closing the file, opening another or quitting drops them.
 * Cancel keeps everything as it is.
 */
export function LosingDialog({
  findings,
  proposals,
  marks,
  open,
  t,
  onCancel,
  onClose,
}: {
  findings: number;
  /** And its proposals (PP11). */
  proposals: number;
  /** And its passes marked as having found nothing (PK7). */
  marks: number;
  open: boolean;
  t: T;
  onCancel: () => void;
  onClose: () => void;
}) {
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
        </>
      )}
    >
      <p data-testid="losing-text">
        {findings === 0 && proposals === 0
          ? t('losingTextMarks', { count: marks })
          : proposals === 0
            ? t('losingText', { count: findings })
            : t('losingTextProposals', { findings, proposals })}
        {(findings > 0 || proposals > 0) && marks > 0 && ` ${t('losingAlsoMarks', { count: marks })}`}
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
      <p>{t('unsavedIntro')}</p>
    </Dialog>
  );
}
