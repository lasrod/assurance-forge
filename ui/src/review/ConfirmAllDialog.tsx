// Confirm all… (#1929, step 2; RT11 of docs/architecture/review-tab.md): the
// findings an agent said no longer apply, each with why, confirmed in one
// step that one Undo takes back. The user leaves out those that stay open.

import { useId, type ReactNode } from 'react';
import { Button, Checkbox, Dialog } from '../design';
import { agentName } from '../agents/agentNames';
import type { ReviewFinding } from '../core/Core';
import type { Language, MessageKey } from '../i18n/messages';
import { elementName } from '../i18n/problems';
import { findingSummary } from '../shared/findingSummary';
import { noLongerAppliesKey } from './ReviewPanel';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

export function ConfirmAllDialog({
  findings,
  left,
  onLeave,
  language,
  t,
  recorded = null,
  checking = false,
  busy = false,
  refusal = null,
  onConfirm,
  onCancel,
}: {
  /** Those to confirm, as they were when asked: what is confirmed is what was read. */
  findings: readonly ReviewFinding[];
  /** Those not ticked, by id. */
  left: ReadonlySet<string>;
  onLeave: (id: string, out: boolean) => void;
  language: Language;
  t: T;
  /** Who they are recorded as confirmed by, and a way to change it (RT10). */
  recorded?: ReactNode;
  /** The review is being checked: nothing is confirmed from what may be an older revision's (RS10). */
  checking?: boolean;
  /** The last press is being answered. */
  busy?: boolean;
  /** Why the last press confirmed none, in words. */
  refusal?: string | null;
  onConfirm: (chosen: readonly ReviewFinding[]) => void;
  onCancel: () => void;
}) {
  const ids = useId();
  const chosen = findings.filter((each) => !left.has(each.id));
  const none = chosen.length === 0;
  return (
    <Dialog
      title={t('confirmAllTitle')}
      open
      onOpenChange={(open) => {
        if (!open) onCancel();
      }}
      className="af-confirm-all"
      actions={(close) => (
        <>
          <Button onClick={close}>{t('cancel')}</Button>
          <Button
            variant="primary"
            unavailable={checking || none}
            reason={t(checking ? 'checking' : 'confirmAllNone')}
            data-testid="confirm-all-confirm"
            loading={busy}
            onClick={(event) => event.detail <= 1 && !busy && !checking && !none && onConfirm(chosen)}
          >
            {t('confirmAllConfirm', { count: chosen.length })}
          </Button>
        </>
      )}
    >
      {refusal && (
        <p role="alert" data-testid="confirm-all-refused">
          {refusal}
        </p>
      )}
      {/* The role is said, as Safari drops a list with no marker. */}
      <ul role="list" className="af-confirm-all-list" data-testid="confirm-all-list">
        {findings.map((finding) => {
          const word = finding.noLongerApplies;
          return (
            <li key={finding.id} data-testid="confirm-all-finding">
              <Checkbox
                label={t('confirmAllFinding', { id: finding.id, node: elementName(finding.node, language) })}
                aria-describedby={`${ids}-${finding.id}-problem ${ids}-${finding.id}-reason`}
                checked={!left.has(finding.id)}
                // What was sent is being answered: it is of those ticked then.
                disabled={busy}
                onChange={(event) => onLeave(finding.id, !event.target.checked)}
              />
              <p id={`${ids}-${finding.id}-problem`}>{findingSummary(finding.problem)}</p>
              {word && (
                // Said as the agent's word, never as a fact.
                <div id={`${ids}-${finding.id}-reason`}>
                  <p className="datum-meta">
                    {t(noLongerAppliesKey(word.by, word.client), {
                      reviewer: word.by ?? '',
                      client: agentName(word.client ?? '', t),
                      time: new Date(word.at).toLocaleString(language),
                    })}
                  </p>
                  <blockquote className="af-finding-text">{word.reason}</blockquote>
                  {word.standing === 'unknown' && <p>{t('reviewNoteAgeUnknown')}</p>}
                </div>
              )}
            </li>
          );
        })}
      </ul>
      {recorded}
    </Dialog>
  );
}
