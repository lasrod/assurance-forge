// The user's active review request (DL16), kept in the review and its
// report, at the top of the Review tab: what it covers and how much of it
// is checked. Assurance Forge calls no AI itself (RA1): the user asks their
// own agent in its chat, and Copy the request for your agent puts the words
// for it on the clipboard (R9 of docs/roadmap/ui-text.md). While Agents
// (MCP) is off, Turn on agents turns it on (R10). Cancel review ends it,
// from waiting to disconnected, a proposal open or not; once every node is
// checked, Dismiss (RP4 of docs/roadmap/review-progress.md). Once anything
// was picked up, Cancel review asks first, at the button, focus on Keep
// reviewing (RP5). Its nodes are marked on the diagram, and the strip says
// how: to check, being checked and checked, by the marks' shapes. While an
// agent works on it, the node it is on: "Checking G5" (step 2). No
// sentence stands in it. A challenge request says so, its nodes challenged
// and the challenges open on them: "Challenge request R3 · Goal G1 and the
// 12 under it · 7 of 13 challenged · 9 open" (CR10 of the challenge round).

import { useEffect, useLayoutEffect, useRef, useState } from 'react';

import { Button, Check, Consequence } from '../design';
import type { RequestKind } from '../core/Core';
import type { MessageKey } from '../i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

export interface ReviewRequestShown {
  id: string;
  /** A review request, or a challenge request (CR3). */
  kind?: RequestKind;
  /** For a challenge request, the challenges open on its nodes (CR10). */
  open?: number;
  /** What it covers, in words: "Goal G3 and the 4 under it". */
  what: string;
  checked: number;
  total: number;
  done: boolean;
  /** Its nodes with a guideline that could not be judged. */
  notJudged?: number;
  /** The node an agent is on, as the core measured it, by its identifier ("G5"); null when none is said (`checkingNode`). */
  checking: string | null;
  /** The user's own agents can reach the case: Agents (MCP) is on. */
  reach: boolean;
  /** Its nodes are marked on the diagram now: no proposal is previewed. */
  marked: boolean;
  /** It can be dismissed now: not while a proposal is open (PP8). Cancel review can always. */
  canDismiss: boolean;
  /** What Cancel review asks first, once something was picked up (RP5); null when it acts at once. */
  confirmCancel: string | null;
}

export function ReviewRequestStrip({
  request,
  t,
  onCancel,
  onDismiss,
  onCopy,
  onTurnOn,
}: {
  request: ReviewRequestShown;
  t: T;
  /** Cancels the request: answered, when it asks first. */
  onCancel: () => void;
  /** Dismisses it once it is done. */
  onDismiss: () => void;
  /** Copies what to ask the agent, for the user to paste in its chat. */
  onCopy: (text: string) => void;
  /** Turns Agents (MCP) on, when agents cannot reach the case; null where there is no such setting. */
  onTurnOn: (() => void) | null;
}) {
  const challenge = request.kind === 'challenge';
  /** The strip's words, a challenge request's where it has its own. */
  const word = (review: MessageKey, ofChallenge: MessageKey) => (challenge ? ofChallenge : review);
  // Not while a proposal is previewed: unavailable, saying why when tried (RQ5).
  const held = request.canDismiss ? undefined : t('previewingReason');
  const dismiss = () => {
    if (request.canDismiss) onDismiss();
  };
  const section = useRef<HTMLElement | null>(null);
  const cancelButton = useRef<HTMLButtonElement | null>(null);
  const dismissButton = useRef<HTMLButtonElement | null>(null);
  const [asking, setAsking] = useState(false);
  // Focus never falls to the page (DATUM's keyboard contract). The strip
  // goes with its request, cancelled or dismissed: focus moves to the
  // Review list that stands in its place, or with no list, its filter.
  useLayoutEffect(() => {
    const at = section.current;
    return () => {
      // WebKit leaves a button pressed with the mouse unfocused: the page then.
      const active = document.activeElement;
      if (!at || (active !== document.body && !at.contains(active))) return;
      const panel = at.closest('[data-testid="review-panel"]');
      requestAnimationFrame(() => {
        if (document.activeElement && document.activeElement !== document.body) return;
        const option = panel?.querySelector<HTMLElement>('[role="listbox"] [role="option"]');
        (option ?? panel?.querySelector<HTMLElement>('input:checked, button:not([disabled])'))?.focus();
      });
    };
  }, []);
  // A run that finishes while Cancel review asks: the question goes, and
  // focus moves to Dismiss, where Cancel review was. Only as it finishes,
  // never for a strip shown already finished.
  const wasDone = useRef(request.done);
  const wasAsking = useRef(false);
  wasAsking.current = asking;
  useEffect(() => {
    const finishing = request.done && !wasDone.current;
    wasDone.current = request.done;
    if (!finishing || !wasAsking.current) return;
    setAsking(false);
    requestAnimationFrame(() => {
      if (document.activeElement && document.activeElement !== document.body) return;
      if (section.current?.isConnected) dismissButton.current?.focus({ preventScroll: true });
    });
  }, [request.done]);
  const cancel = () => {
    if (request.confirmCancel === null) onCancel();
    else {
      // The popup gives focus back to what had it, and WebKit does not
      // focus a button pressed with the mouse: the button takes it first.
      cancelButton.current?.focus({ preventScroll: true });
      setAsking(true);
    }
  };
  return (
    <section ref={section} className="af-review-request" aria-label={t(word('reviewRequestTitle', 'challengeRequestTitle'), { id: request.id })} data-testid="review-request" data-kind={request.kind ?? 'review'} data-done={request.done}>
      <div className="af-review-request-row">
        <p>
          <strong>{t(word('reviewRequestTitle', 'challengeRequestTitle'), { id: request.id })}</strong>
          {' · '}
          <span data-testid="review-request-what">{request.what}</span>
          {' · '}
          <span data-testid="review-request-progress">{t(word('reviewRequestProgress', 'challengeRequestProgress'), { checked: request.checked, total: request.total })}</span>
          {!!request.notJudged && (
            <>
              {' · '}
              <span data-testid="review-request-not-judged">{t('reviewCoverageNotJudged', { count: request.notJudged })}</span>
            </>
          )}
          {challenge && (
            <>
              {' · '}
              <span data-testid="review-request-open">{t('challengeRequestOpen', { count: request.open ?? 0 })}</span>
            </>
          )}
          {request.checking !== null && (
            <>
              {' · '}
              <span data-testid="review-request-checking">{t(word('reviewRequestChecking', 'challengeRequestChecking'), { node: request.checking })}</span>
            </>
          )}
        </p>
        {request.done ? (
          <Button ref={dismissButton} data-testid="review-request-dismiss" unavailable={!request.canDismiss} reason={held} onClick={dismiss}>
            {t('reviewRequestDismiss')}
          </Button>
        ) : (
          <Button ref={cancelButton} data-testid="review-request-cancel" onClick={cancel}>
            {t(word('reviewRequestCancel', 'challengeRequestCancel'))}
          </Button>
        )}
        <Consequence
          open={asking && !request.done && request.confirmCancel !== null}
          anchor={cancelButton}
          confirm={{ label: t(word('reviewRequestCancel', 'challengeRequestCancel')), keepLabel: t(word('reviewRequestKeep', 'challengeRequestKeep')), onConfirm: onCancel, risky: true }}
          onDismiss={() => setAsking(false)}
        >
          {request.confirmCancel}
        </Consequence>
      </div>
      {(!request.done || request.marked) && (
        <div className="af-review-request-row">
          {!request.done &&
            (request.reach ? (
              <Button data-testid="review-request-copy" onClick={() => onCopy(t(word('reviewRequestCopyText', 'challengeRequestCopyText'), { id: request.id }))}>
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
              {/* As the canvas draws them (draw.ts, drawRequestedMarks): a ring, a half-filled disc, a disc with a tick. */}
              <span className="af-review-request-key" data-key="to-check">
                <span className="af-review-request-swatch" aria-hidden="true">
                  <span className="af-review-request-mark" />
                </span>
                {t(word('reviewRequestLegendToCheck', 'challengeRequestLegendToCheck'))}
              </span>
              {/* A node is challenged or not: none is being checked. */}
              {!challenge && (
                <span className="af-review-request-key" data-key="being">
                  <span className="af-review-request-swatch" aria-hidden="true">
                    <span className="af-review-request-mark" data-being />
                  </span>
                  {t('reviewRequestLegendBeing')}
                </span>
              )}
              <span className="af-review-request-key" data-key="checked">
                <span className="af-review-request-swatch" aria-hidden="true">
                  <span className="af-review-request-mark" data-checked>
                    <Check size={8} strokeWidth={3.5} />
                  </span>
                </span>
                {t(word('reviewRequestLegendChecked', 'challengeRequestLegendChecked'))}
              </span>
            </p>
          )}
        </div>
      )}
    </section>
  );
}
