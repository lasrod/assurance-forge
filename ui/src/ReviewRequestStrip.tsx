// The user's active review request (DL16), kept in the review and its
// report, at the top of the Review tab: what it covers and how much of it
// is checked. Assurance Forge calls no AI itself (RA1): the user asks their
// own agent in its chat, and Copy the request for your agent puts the words
// for it on the clipboard (R9 of docs/roadmap/ui-text.md). While Agents
// (MCP) is off, Turn on agents turns it on (R10). Withdraw ends it; once
// every node is checked, Dismiss. Its nodes are marked on the diagram, and
// the strip says how. No sentence stands in it.

import { Button, Check } from './design';
import type { MessageKey } from './i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

export interface ReviewRequestShown {
  id: string;
  /** What it covers, in words: "Goal G3 and the 4 under it". */
  what: string;
  checked: number;
  total: number;
  done: boolean;
  /** The user's own agents can reach the case: Agents (MCP) is on. */
  reach: boolean;
  /** Its nodes are marked on the diagram now: no proposal is previewed. */
  marked: boolean;
  /** It can be withdrawn or dismissed now: not while a proposal is open (PP8). */
  canEnd: boolean;
}

export function ReviewRequestStrip({
  request,
  t,
  onWithdraw,
  onCopy,
  onTurnOn,
}: {
  request: ReviewRequestShown;
  t: T;
  /** Ends the request: Withdraw, or Dismiss once it is done. */
  onWithdraw: () => void;
  /** Copies what to ask the agent, for the user to paste in its chat. */
  onCopy: (text: string) => void;
  /** Turns Agents (MCP) on, when agents cannot reach the case; null where there is no such setting. */
  onTurnOn: (() => void) | null;
}) {
  // Not while a proposal is previewed: unavailable, saying why when tried (RQ5).
  const held = request.canEnd ? undefined : t('previewingReason');
  const end = () => {
    if (request.canEnd) onWithdraw();
  };
  return (
    <section className="af-review-request" aria-label={t('reviewRequestTitle', { id: request.id })} data-testid="review-request" data-done={request.done}>
      <div className="af-review-request-row">
        <p>
          <strong>{t('reviewRequestTitle', { id: request.id })}</strong>
          {' · '}
          <span data-testid="review-request-what">{request.what}</span>
          {' · '}
          <span data-testid="review-request-progress">{t('reviewRequestProgress', { checked: request.checked, total: request.total })}</span>
        </p>
        {request.done ? (
          <Button data-testid="review-request-dismiss" unavailable={!request.canEnd} reason={held} onClick={end}>
            {t('reviewRequestDismiss')}
          </Button>
        ) : (
          <Button data-testid="review-request-withdraw" unavailable={!request.canEnd} reason={held} onClick={end}>
            {t('reviewRequestWithdraw')}
          </Button>
        )}
      </div>
      {(!request.done || request.marked) && (
        <div className="af-review-request-row">
          {!request.done &&
            (request.reach ? (
              <Button data-testid="review-request-copy" onClick={() => onCopy(t('reviewRequestCopyText', { id: request.id }))}>
                {t('reviewRequestCopy')}
              </Button>
            ) : (
              onTurnOn && (
                // No agent can read it while Agents (MCP) is off: the button turns it on (R10).
                <Button data-testid="review-request-turn-on" onClick={onTurnOn}>
                  {t('reviewRequestTurnOn')}
                </Button>
              )
            ))}
          {request.marked && (
            <p className="datum-meta af-review-request-legend" data-testid="review-request-legend">
              <span>{t('reviewRequestLegend')}</span>
              <span className="af-review-request-key">
                <span className="af-review-request-swatch" aria-hidden="true" />
                {t('reviewRequestLegendToCheck')}
              </span>
              <span className="af-review-request-key">
                <span className="af-review-request-swatch" data-checked aria-hidden="true">
                  <Check size={10} strokeWidth={3} />
                </span>
                {t('reviewRequestLegendChecked')}
              </span>
            </p>
          )}
        </div>
      )}
    </section>
  );
}
