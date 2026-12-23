// An open on its way (RS8 and RS9 of docs/roadmap/responsiveness.md, P7):
// after 300 ms, "Opening safety-case.sacm…" with the phase the core is in,
// "Reading the file", "Checking the case" or "Laying out the diagram", the
// bar counting the phases ("Step 2 of 3"); from 2 s, Cancel. In the status
// bar, and in the middle of the canvas while nothing is shown. A fast open
// shows nothing.

import { useEffect, useState } from 'react';
import { Button, ProgressBar } from '../design';
import { OPEN_PHASES, type OpenPhase } from '../core/Core';
import type { MessageKey } from '../i18n/messages';
import type { Opening } from '../document/documentState';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** How long an open runs before it is shown (the budgets' "progress shown"). */
export const OPENING_SHOWN_AFTER = 300;
/** How long an open runs before Cancel is offered (the budgets' "Cancel offered"). */
export const CANCEL_OFFERED_AFTER = 2000;

/** The phases in their order: a phase's step is its place, from 1. */
const PHASES: readonly OpenPhase[] = ['AF-OPEN-001', 'AF-OPEN-002', 'AF-OPEN-003'];

/** What of `opening` is shown now: its progress after 300 ms, its Cancel from 2 s. */
export function useOpeningShown(opening: Opening | null): { progress: boolean; cancel: boolean } {
  const [shown, setShown] = useState<{ id: number; cancel: boolean } | null>(null);
  const id = opening?.id ?? null;
  useEffect(() => {
    if (id === null) return;
    const progress = setTimeout(() => setShown({ id, cancel: false }), OPENING_SHOWN_AFTER);
    const cancel = setTimeout(() => setShown({ id, cancel: true }), CANCEL_OFFERED_AFTER);
    return () => {
      clearTimeout(progress);
      clearTimeout(cancel);
    };
  }, [id]);
  const now = shown !== null && shown.id === id ? shown : null;
  return { progress: now !== null, cancel: now?.cancel ?? false };
}

/** "Opening safety-case.sacm…", or without the name where it is not known yet. */
export function openingLabel(opening: Opening, t: T): string {
  return opening.name ? t('openingFile', { name: opening.name }) : t('openingUnnamed');
}

/**
 * The open's progress: one row in the status bar (`inline`), or the bar
 * with its phase below it in the middle of the canvas; with Cancel when
 * `cancel`.
 */
export function OpeningProgress({
  opening,
  inline,
  cancel,
  t,
  onCancel,
  fonts,
}: {
  opening: Opening;
  inline: boolean;
  cancel: boolean;
  t: T;
  onCancel: () => void;
  /** The Japanese faces the open waits for (#1124): said in place of its phase. */
  fonts?: boolean;
}) {
  // Before the core's first phase the page is reading the file itself.
  const phase = opening.phase ?? PHASES[0];
  const step = PHASES.indexOf(phase) + 1;
  const said = fonts ? t('fontsPhase') : t(phase);
  const values = { phase: said, step, count: OPEN_PHASES };
  return (
    <div className={inline ? 'af-opening af-opening-inline' : 'af-opening'} data-testid={inline ? 'opening' : 'opening-card'} data-phase={phase}>
      <ProgressBar
        inline={inline}
        label={openingLabel(opening, t)}
        value={step}
        minValue={0}
        maxValue={OPEN_PHASES}
        valueLabel={inline ? t('openingPhaseStep', values) : t('openingStep', values)}
        detail={inline ? undefined : said}
      />
      {cancel && (
        <Button onClick={onCancel} data-testid={inline ? 'opening-cancel' : 'opening-card-cancel'}>
          {t('cancel')}
        </Button>
      )}
    </div>
  );
}
