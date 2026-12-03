// The user's active review request (DL16), kept in the review and its
// report, at the top of the Review tab:
// what it covers, how much of it is checked, and how to start it, which is
// to ask one's own agent in its chat; Assurance Forge calls no AI itself
// (RA1). Withdraw ends it; once every node is checked it says so and offers
// Dismiss. Its nodes are marked on the diagram, and the strip says how.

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
  onAgents,
}: {
  request: ReviewRequestShown;
  t: T;
  /** Ends the request: Withdraw, or Dismiss once it is done. */
  onWithdraw: () => void;
  /** Opens Agents (MCP)…, when agents cannot reach the case; null where there is no such dialog. */
  onAgents: (() => void) | null;
}) {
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
          <Button data-testid="review-request-dismiss" disabled={!request.canEnd} title={request.canEnd ? undefined : t('reviewRequestPaused')} onClick={onWithdraw}>
            {t('reviewRequestDismiss')}
          </Button>
        ) : (
          <Button data-testid="review-request-withdraw" disabled={!request.canEnd} title={t(request.canEnd ? 'reviewRequestWithdrawTip' : 'reviewRequestPaused')} onClick={onWithdraw}>
            {t('reviewRequestWithdraw')}
          </Button>
        )}
      </div>
      <div className="af-review-request-row">
        <p className="datum-meta" data-testid="review-request-how">
          {t(request.done ? 'reviewRequestDone' : 'reviewRequestStart')}
        </p>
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
      {!request.reach && !request.done && (
        <div className="af-review-request-row" data-testid="review-request-unreachable">
          <p className="datum-meta">{t('reviewRequestUnreachable')}</p>
          {onAgents && (
            <Button data-testid="review-request-agents" onClick={onAgents}>
              {t('agentsMenu')}
            </Button>
          )}
        </div>
      )}
    </section>
  );
}
