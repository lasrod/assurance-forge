// A review in progress, said once in the window frame (RP1, RP3 of
// docs/roadmap/review-progress.md): the active review request's state in
// the status bar, whatever panel is open, as a button that opens the Review
// tab at the request. Waiting, quiet and disconnected are said in words,
// with a warning tone only for quiet and disconnected; in progress, a
// count beside a bar. No animation: the count changing is the motion.
// DATUM's status-bar button, as the problem counts are. A challenge request
// says so, and counts its nodes challenged (CR10 of the challenge round).

import { StatusBarButton } from '../design';
import type { RequestKind } from '../core/Core';
import type { MessageKey } from '../i18n/messages';
import type { RequestState } from './reviewRequest';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

export interface ReviewStatusShown {
  id: string;
  /** A review request, or a challenge request (CR3). */
  kind?: RequestKind;
  state: RequestState;
  checked: number;
  total: number;
}

/** What the status bar says of a request in `state`, in words. */
export function reviewStatusText({ id, kind, state, checked, total }: ReviewStatusShown, t: T): string {
  const challenge = kind === 'challenge';
  switch (state.state) {
    case 'waiting':
      return t(challenge ? 'challengeStatusWaiting' : 'reviewStatusWaiting', { id });
    case 'working':
      return t(challenge ? 'challengeStatusWorking' : 'reviewStatusWorking', { id, checked, total });
    case 'quiet':
      return t(challenge ? 'challengeStatusQuiet' : 'reviewStatusQuiet', { id, checked, total, minutes: state.minutes });
    case 'off':
      return t(challenge ? 'challengeStatusOff' : 'reviewStatusOff', { id });
    case 'unreachable':
      return t(challenge ? 'challengeStatusUnreachable' : 'reviewStatusUnreachable', { id });
    case 'unpaired':
      return t(challenge ? 'challengeStatusUnpaired' : 'reviewStatusUnpaired', { id });
    case 'done':
      return t(challenge ? 'challengeStatusFinished' : 'reviewStatusFinished', { id, checked, total });
  }
}

export function ReviewStatus({ shown, t, onOpen }: { shown: ReviewStatusShown; t: T; onOpen: () => void }) {
  const { state } = shown;
  const warning = state.state === 'quiet' || state.state === 'off' || state.state === 'unreachable' || state.state === 'unpaired';
  const working = state.state === 'working';
  const progress = shown.kind === 'challenge' ? 'challengeRequestProgress' : 'reviewRequestProgress';
  return (
    <StatusBarButton
      tone={warning ? 'warning' : undefined}
      // The count is text in the button, after the bar, so its name reads "Review R1: 3 of 5 checked".
      progress={
        working
          ? {
              value: shown.checked,
              max: Math.max(shown.total, 1),
              valueLabel: t(progress, { checked: shown.checked, total: shown.total }),
              longestValueLabel: t(progress, { checked: shown.total, total: shown.total }),
            }
          : undefined
      }
      title={t('reviewStatusTip')}
      onClick={onOpen}
      data-testid="review-status"
      data-state={state.state}
    >
      {working ? t(shown.kind === 'challenge' ? 'challengeStatusLabel' : 'reviewStatusLabel', { id: shown.id }) : reviewStatusText(shown, t)}
    </StatusBarButton>
  );
}
