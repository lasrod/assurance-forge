// A review in progress, said once in the window frame (RP1, RP3 of
// docs/roadmap/review-progress.md): the active review request's state in
// the status bar, whatever panel is open, as a button that opens the Review
// tab at the request. Waiting, quiet and disconnected are said in words,
// with a warning tone only for quiet and disconnected; in progress, an
// inline bar holds the count. No animation: the count changing is the
// motion. A status-bar item that is a button is a gap in DATUM: until it
// has one, the interface's own `af-status-button` inside DATUM's Status, as
// the problem counts are.

import { ProgressBar, Status } from './design';
import type { MessageKey } from './i18n/messages';
import type { RequestState } from './reviewRequest';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

export interface ReviewStatusShown {
  id: string;
  state: RequestState;
  checked: number;
  total: number;
}

/** What the status bar says of a request in `state`, in words. */
export function reviewStatusText({ id, state, checked, total }: ReviewStatusShown, t: T): string {
  switch (state.state) {
    case 'waiting':
      return t('reviewStatusWaiting', { id });
    case 'working':
      return t('reviewStatusWorking', { id, checked, total });
    case 'quiet':
      return t('reviewStatusQuiet', { id, checked, total, minutes: state.minutes });
    case 'off':
      return t('reviewStatusOff', { id });
    case 'unreachable':
      return t('reviewStatusUnreachable', { id });
    case 'unpaired':
      return t('reviewStatusUnpaired', { id });
    case 'done':
      return t('reviewStatusFinished', { id, checked, total });
  }
}

export function ReviewStatus({ shown, t, onOpen }: { shown: ReviewStatusShown; t: T; onOpen: () => void }) {
  const { state } = shown;
  const warning = state.state === 'quiet' || state.state === 'off' || state.state === 'unreachable' || state.state === 'unpaired';
  return (
    <Status tone={warning ? 'warning' : undefined} data-testid="review-status" data-state={state.state}>
      <button
        type="button"
        className="af-status-button af-review-status"
        title={t('reviewStatusTip')}
        // In a button the bar is only seen: its count is said in the name.
        aria-label={state.state === 'working' ? reviewStatusText(shown, t) : undefined}
        onClick={onOpen}
      >
        {state.state === 'working' ? (
          <span aria-hidden="true">
            <ProgressBar
              inline
              label={t('reviewStatusLabel', { id: shown.id })}
              value={shown.checked}
              maxValue={Math.max(shown.total, 1)}
              valueLabel={t('reviewRequestProgress', { checked: shown.checked, total: shown.total })}
            />
          </span>
        ) : (
          reviewStatusText(shown, t)
        )}
      </button>
    </Status>
  );
}
