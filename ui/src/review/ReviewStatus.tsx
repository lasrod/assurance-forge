// A review in progress, said once in the window frame (RP1, RP3 of
// docs/roadmap/review-progress.md): the active review request's state in
// the status bar, whatever panel is open, as a button that opens the Review
// tab at the request. Waiting, quiet and disconnected are said in words,
// with a warning tone only for a lost connection or agents off; in progress, a
// count beside a bar. No animation: the count changing is the motion.
// DATUM's status-bar button, as the problem counts are. A challenge request
// says so, and counts its nodes challenged (CR10 of the challenge round).

import { StatusBarButton } from '../design';
import type { FileReading, RequestKind } from '../core/Core';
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
  node?: string | null;
  reading?: FileReading | null;
  last?: number;
}

/** The last work seen on the request. A report never changes the count. */
function action({ kind, checked, node, reading, last }: ReviewStatusShown, t: T): string {
  // Only an agent's call starts it: what a person filed is no call.
  if (!node) return checked === 0 && last !== undefined ? t('reviewStatusStarted') : '';
  if (reading) return t(reading === 'reported' ? 'reviewStatusReported' : 'reviewStatusReading', { node });
  return t(kind === 'challenge' ? 'challengeRequestChecking' : 'reviewRequestChecking', { node });
}

function label(shown: ReviewStatusShown, t: T): string {
  const title = t(shown.kind === 'challenge' ? 'challengeStatusLabel' : 'reviewStatusLabel', { id: shown.id });
  const work = action(shown, t);
  return work ? `${title} ${work} ·` : title;
}

/** What the status bar says of a request in `state`, in words. */
export function reviewStatusText(shown: ReviewStatusShown, t: T): string {
  const { id, kind, state, checked, total } = shown;
  const challenge = kind === 'challenge';
  switch (state.state) {
    case 'waiting':
      return t(challenge ? 'challengeStatusWaiting' : 'reviewStatusWaiting', { id });
    case 'working':
      return `${label(shown, t)} ${t(challenge ? 'challengeRequestProgress' : 'reviewRequestProgress', { checked, total })}`;
    case 'quiet': {
      const last = t(challenge ? 'challengeStatusQuiet' : 'reviewStatusQuiet', { id, checked, total, minutes: state.minutes });
      const work = action(shown, t);
      return work ? `${last} · ${work}` : last;
    }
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

export function ReviewStatus({ shown, language, t, onOpen }: { shown: ReviewStatusShown; language: string; t: T; onOpen: () => void }) {
  const { state } = shown;
  const warning = state.state === 'off' || state.state === 'unreachable' || state.state === 'unpaired';
  const working = state.state === 'working';
  const tip = shown.last !== undefined && (working || state.state === 'quiet')
    ? t('reviewStatusLastCall', { time: new Date(shown.last).toLocaleTimeString(language) })
    : t('reviewStatusTip');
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
      title={tip}
      onClick={onOpen}
      data-testid="review-status"
      data-state={state.state}
    >
      {working ? label(shown, t) : reviewStatusText(shown, t)}
    </StatusBarButton>
  );
}
