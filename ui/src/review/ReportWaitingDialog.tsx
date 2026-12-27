import { useLayoutEffect, useRef, useState } from 'react';
import { Button, Dialog, RadioGroup } from '../design';
import type { MessageKey } from '../i18n/messages';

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
 * chosen (decided by the maintainer on 27 December 2026, #1821), and both
 * answers are of the one chosen. Open it brings that review back with changes
 * not saved, so its usual protections hold, and its report goes into it; the
 * others stay, asked about at the next opening: the answer that loses
 * nothing, so Escape opens it too. Discard deletes the one report, and asks
 * on about the others.
 */
export function ReportWaitingDialog({
  name,
  kept,
  t,
  onOpen,
  onDiscard,
}: {
  /** The case opened, while its reviews are offered; null when none is. */
  name: string | null;
  /** The reviews kept, the newest first. */
  kept: readonly Kept[];
  t: T;
  onOpen: (id: string) => void;
  onDiscard: (id: string) => void;
}) {
  const [picked, setPicked] = useState<string | null>(null);
  const chosen = kept.find((each) => each.id === picked) ?? kept[0];
  // Once a list, it stays one until all are answered.
  const [listed, setListed] = useState(false);
  if (kept.length > 1 && !listed) setListed(true);
  if (kept.length === 0 && listed) setListed(false);
  // The focus goes to the next one chosen, not to stay on Discard: a key
  // pressed twice, or held, discards one review and no more.
  const list = useRef<HTMLFieldSetElement>(null);
  const toList = useRef(false);
  useLayoutEffect(() => {
    if (!toList.current) return;
    toList.current = false;
    list.current?.querySelector<HTMLInputElement>('input:checked')?.focus();
  }, [kept.length]);
  const open = () => chosen && onOpen(chosen.id);
  const discard = () => {
    if (!chosen) return;
    const at = kept.indexOf(chosen);
    setPicked((kept[at + 1] ?? kept[at - 1])?.id ?? null);
    toList.current = kept.length > 1;
    onDiscard(chosen.id);
  };
  return (
    <Dialog
      role="alertdialog"
      title={t(listed ? 'reportsWaitingTitle' : 'reportWaitingTitle', { name: name ?? '' })}
      open={name !== null}
      onOpenChange={(next) => {
        if (!next) open();
      }}
      actions={() => (
        <>
          <Button variant="danger" data-testid="report-waiting-discard" onClick={discard}>
            {t('discard')}
          </Button>
          {/* An alertdialog starts on the answer that loses nothing (DATUM's component contract): its first action that is not danger. */}
          <Button variant="primary" data-testid="report-waiting-open" onClick={open}>
            {t('reportWaitingOpen')}
          </Button>
        </>
      )}
    >
      {listed && chosen ? (
        <div data-testid="report-waiting-list">
          <RadioGroup
            ref={list}
            legend={t('reportsWaitingText')}
            showLegend
            choices={kept.map(({ id, time }) => ({ value: id, label: time }))}
            value={chosen.id}
            onChange={setPicked}
          />
        </div>
      ) : (
        <p data-testid="report-waiting">{t('reportWaitingText', { time: chosen?.time ?? '' })}</p>
      )}
    </Dialog>
  );
}
