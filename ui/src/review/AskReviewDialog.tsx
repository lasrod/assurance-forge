// Ask an agent to review… (milestone 5, step 2, DL16): what to review, the
// element alone, it and everything under it, or the whole case. Asking
// records the request, shown in the Review tab, which the user's own agent
// reads with `review_request` when the user asks it to in its chat.
// Assurance Forge calls no AI itself (RA1), as Agents (MCP) says; what to do
// next is said in the status line once the request is recorded (DAR1, DAR2
// of docs/roadmap/ui-text.md). Its (?) says what a review takes: about 2–3
// minutes a claim, on the user's own subscription (RP13 of
// docs/roadmap/review-progress.md). Ask an agent to challenge… is the same
// dialog for a challenge request (CR3 of the challenge round), with the
// same scopes.

import { useState } from 'react';

import type { RequestKind, ReviewScope } from '../core/Core';
import { Button, Dialog, HelpTip, SegmentedControl } from '../design';
import type { MessageKey } from '../i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** The node a request is about, as the interface names it, and how many nodes each wider scope adds. */
export interface AskReviewFor {
  node: string;
  name: string;
  /** How many nodes are under it, as the Argument Navigator nests them. */
  under: number;
  /** How many nodes the case has. */
  whole: number;
}

export function AskReviewDialog({
  about,
  kind = 'review',
  replacing = null,
  t,
  onAsk,
  onClose,
}: {
  about: AskReviewFor;
  /** What is asked for: a review, or a challenge (CR3). */
  kind?: RequestKind;
  /** The request active now, which this one replaces. */
  replacing?: string | null;
  t: T;
  onAsk: (scope: ReviewScope) => void;
  onClose: () => void;
}) {
  const [scope, setScope] = useState<ReviewScope>('element');
  const challenge = kind === 'challenge';
  return (
    <Dialog
      title={t(challenge ? 'askChallengeTitle' : 'askReviewTitle', { node: about.name })}
      toggletip={
        <HelpTip label={t(challenge ? 'askChallengeAbout' : 'askReviewAbout')} text={t(challenge ? 'askChallengeTip' : 'askReviewTip')} data-testid="ask-review-tip" />
      }
      // What asking does to the request there is, first: it describes the dialog too.
      description={replacing ? <span data-testid="ask-review-replaces">{t('askReviewReplaces', { id: replacing })}</span> : undefined}
      open
      onOpenChange={(open) => {
        if (!open) onClose();
      }}
      className="af-ask-review-dialog"
      actions={(close) => (
        <>
          <Button onClick={close}>{t('cancel')}</Button>
          <Button variant="primary" data-testid="ask-review-ask" onClick={() => onAsk(scope)}>
            {t('askReviewAsk')}
          </Button>
        </>
      )}
    >
      <SegmentedControl<ReviewScope>
        legend={t(challenge ? 'askChallengeWhat' : 'askReviewWhat')}
        showLegend
        name="ask-review-scope"
        options={[
          { value: 'element', label: t('askReviewElement') },
          {
            value: 'branch',
            label: t('askReviewBranch', { count: about.under }),
            unavailable: about.under === 0 ? t('askReviewBranchNone') : undefined,
          },
          { value: 'case', label: t('askReviewCase', { count: about.whole }) },
        ]}
        value={scope}
        onChange={setScope}
      />
    </Dialog>
  );
}
