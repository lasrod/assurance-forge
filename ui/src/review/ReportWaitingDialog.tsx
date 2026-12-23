import { Button, Dialog } from '../design';
import type { MessageKey } from '../i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/**
 * Asks, when a case opens in the browser, whether to open the review its
 * last Save handed over as a second download (SG5 of the agent save plan),
 * which the browser may have blocked unseen: kept by the browser until the
 * review is saved by Save Review or opened from that report (decided by the
 * user on 11 December 2026). Apart from the recovery copy's question, and
 * after it. Open it brings the review back with changes not saved, so its
 * usual protections hold, and the report kept goes into it: the answer that
 * loses nothing, so Escape opens it too. Discard deletes the report kept.
 */
export function ReportWaitingDialog({
  name,
  t,
  onOpen,
  onDiscard,
}: {
  /** The case opened, while a report is offered; null when none is. */
  name: string | null;
  t: T;
  onOpen: () => void;
  onDiscard: () => void;
}) {
  return (
    <Dialog
      role="alertdialog"
      title={t('reportWaitingTitle', { name: name ?? '' })}
      open={name !== null}
      onOpenChange={(next) => {
        if (!next) onOpen();
      }}
      actions={() => (
        <>
          <Button variant="danger" data-testid="report-waiting-discard" onClick={onDiscard}>
            {t('discard')}
          </Button>
          {/* An alertdialog starts on the answer that loses nothing (DATUM's component contract): its first action that is not danger. */}
          <Button variant="primary" data-testid="report-waiting-open" onClick={onOpen}>
            {t('reportWaitingOpen')}
          </Button>
        </>
      )}
    >
      <p data-testid="report-waiting">{t('reportWaitingText')}</p>
    </Dialog>
  );
}
