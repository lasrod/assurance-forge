import { useLayoutEffect, useRef, useState } from 'react';
import { Button, Dialog, RadioList, Status } from '../design';
import type { MessageKey } from '../i18n/messages';
import { useDiscardOnce } from '../shell/discardOnce';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** A review the browser keeps, by its id, with when it was saved in the interface language. */
interface Kept {
  id: string;
  time: string;
}

/**
 * Asks, when a case opens in the browser, whether to open a review a Save
 * handed over as a second download (SG5 of the agent save plan), which the
 * browser may have blocked unseen: kept by the browser until the review is
 * saved by Save Review or opened from that report (decided by the user on 11
 * December 2026). Apart from the recovery copy's question, and after it.
 * Several, as tabs of one case keep, are listed by their times, the newest
 * chosen (decided by the maintainer on 27 December 2026, #1821). Open it and
 * Discard are of the one chosen. Open it brings that review back with changes
 * not saved, so its usual protections hold, and its report goes into it; the
 * others stay, asked about at the next opening. Not now, and Escape, leave
 * them all so, one or several (decided by the user on 27 December 2026). The
 * focus starts on Open it, which loses nothing either. Discard deletes the one
 * report, and asks on about the others: it stays in the list until it is gone,
 * and one that could not be deleted stays there, which is said beside the
 * buttons.
 */
export function ReportWaitingDialog({
  name,
  kept,
  failed,
  t,
  onOpen,
  onDiscard,
  onLater,
}: {
  /** The case opened, while its reviews are offered; null when none is. */
  name: string | null;
  /** The reviews kept, the newest first. */
  kept: readonly Kept[];
  /** How many Discards have failed, the last answered one of them; 0 when it did not. */
  failed: number;
  t: T;
  onOpen: (id: string) => void;
  onDiscard: (id: string) => void;
  /** None is opened or discarded: each is kept, and asked about when the case is next opened. */
  onLater: () => void;
}) {
  const [picked, setPicked] = useState<string | null>(null);
  // The one beside the one being discarded, chosen once that is gone.
  const [beside, setBeside] = useState<string | null>(null);
  const chosen = kept.find((each) => each.id === picked) ?? kept.find((each) => each.id === beside) ?? kept[0];
  // Once a list, it stays one until all are answered.
  const [listed, setListed] = useState(false);
  if (kept.length > 1 && !listed) setListed(true);
  // The next time it is asked, the newest is chosen again.
  if (kept.length === 0 && (listed || picked !== null || beside !== null)) {
    setListed(false);
    setPicked(null);
    setBeside(null);
  }
  const several = kept.length > 1;
  // The focus goes to the next one chosen, not to stay on Discard: a key
  // pressed twice, or held, discards one review and no more.
  const list = useRef<HTMLDivElement>(null);
  const openButton = useRef<HTMLButtonElement>(null);
  const toList = useRef(false);
  useLayoutEffect(() => {
    if (!toList.current) return;
    toList.current = false;
    list.current?.querySelector<HTMLInputElement>('input:checked')?.focus();
  }, [kept.length]);
  const once = useDiscardOnce(name === null ? null : kept.length);
  const open = () => chosen && onOpen(chosen.id);
  const discard = () => {
    if (!chosen) return;
    const at = kept.indexOf(chosen);
    setPicked(chosen.id);
    setBeside((kept[at + 1] ?? kept[at - 1])?.id ?? null);
    toList.current = several;
    onDiscard(chosen.id);
  };
  return (
    <Dialog
      role="alertdialog"
      title={t(several ? 'reportsWaitingTitle' : 'reportWaitingTitle', { name: name ?? '' })}
      // Its sentence alone: a list read out whole is no help.
      description={<span data-testid="report-waiting">{several ? t('reportsWaitingText') : t('reportWaitingText', { time: chosen?.time ?? '' })}</span>}
      open={name !== null}
      onOpenChange={(next) => {
        if (!next) onLater();
      }}
      initialFocus={openButton}
      actions={() => (
        <>
          <span className="datum-action-result" role="status" data-testid="report-waiting-result">
            {failed > 0 && (
              <Status key={failed} tone="error">
                {t('reportDiscardFailed')}
              </Status>
            )}
          </span>
          <div className="datum-action-row">
            <Button variant="danger" data-testid="report-waiting-discard" {...once(discard)}>
              {t(several ? 'reportsWaitingDiscard' : 'discard')}
            </Button>
            <Button data-testid="report-waiting-later" {...once(onLater, false)}>
              {t('reportWaitingLater')}
            </Button>
            <Button ref={openButton} variant="primary" data-testid="report-waiting-open" onClick={open}>
              {t('reportWaitingOpen')}
            </Button>
          </div>
        </>
      )}
    >
      {listed && chosen && (
        <div data-testid="report-waiting-list">
          <RadioList
            className="af-reports-kept"
            ref={list}
            label={t('reportsWaitingList')}
            hideLabel
            groups={[{ legend: t('reportsWaitingSaved'), choices: kept.map(({ id, time }) => ({ value: id, label: time })) }]}
            value={chosen.id}
            onChange={setPicked}
          />
        </div>
      )}
    </Dialog>
  );
}
