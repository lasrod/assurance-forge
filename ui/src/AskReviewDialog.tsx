// Ask an agent to review… (milestone 5, step 2, DL16): what to review, the
// element alone, it and everything under it, or the whole case. Asking
// records the request, shown in the Review tab, which the user's own agent
// reads with `review_request` when the user asks it to in its chat.
// Assurance Forge calls no AI itself (RA1), as Agents (MCP) says; what to do
// next is said in the status line once the request is recorded (DAR1, DAR2
// of docs/roadmap/ui-text.md). Its (?) says what a review takes: about 2–3
// minutes a claim, on the user's own subscription (RP13 of
// docs/roadmap/review-progress.md).

import { useState } from 'react';

import type { ReviewScope } from './core/Core';
import { Button, Dialog, HelpTip, SegmentedControl } from './design';
import type { MessageKey } from './i18n/messages';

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
  replacing = null,
  t,
  onAsk,
  onClose,
}: {
  about: AskReviewFor;
  /** The request active now, which this one replaces. */
  replacing?: string | null;
  t: T;
  onAsk: (scope: ReviewScope) => void;
  onClose: () => void;
}) {
  const [scope, setScope] = useState<ReviewScope>('element');
  return (
    <Dialog
      title={t('askReviewTitle', { node: about.name })}
      titleTip={<HelpTip label={t('askReviewAbout')} text={t('askReviewTip')} data-testid="ask-review-tip" />}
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
        legend={t('askReviewWhat')}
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
        className="af-ask-review-scope"
      />
      {replacing && (
        <p className="datum-meta" data-testid="ask-review-replaces">
          {t('askReviewReplaces', { id: replacing })}
        </p>
      )}
    </Dialog>
  );
}
