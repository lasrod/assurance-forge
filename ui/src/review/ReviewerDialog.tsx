// The user's name for reviews (FI5 of "Review findings" in ARCHITECTURE.md,
// as RT10 amends it): set in Edit ▸ Your name for reviews…, whose (?) says
// where it is used (DRv1 of docs/roadmap/ui-text.md), and shown where it is recorded, in the dialogs that file,
// accept and reject and in the form that resolves, as "Recorded as …" with a
// link to change it. The storage is reviewer.ts.

import { useState } from 'react';
import { Button, Dialog, Field, HelpTip, ReferenceLink } from '../design';
import { DialogForm } from '../shared/DialogForm';
import type { MessageKey } from '../i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** Sets the name; empty records no name. */
export function ReviewerNameDialog({ name, t, onSave, onCancel }: { name: string; t: T; onSave: (name: string) => void; onCancel: () => void }) {
  const [typed, setTyped] = useState(name);
  return (
    <Dialog
      title={t('reviewerNameTitle')}
      open
      onOpenChange={(open) => {
        if (!open) onCancel();
      }}
      className="af-reviewer-dialog"
      actions={(close) => (
        <>
          <Button onClick={close}>{t('cancel')}</Button>
          <Button variant="primary" data-testid="reviewer-name-save" onClick={() => onSave(typed)}>
            {t('reviewerNameSave')}
          </Button>
        </>
      )}
    >
      <DialogForm onDone={() => onSave(typed)}>
        <Field
          label={t('reviewerNameField')}
          toggletip={<HelpTip label={t('reviewerNameAbout')} text={t('reviewerNameWhere')} data-testid="reviewer-name-where" />}
          value={typed}
          placeholder={t('reviewReviewerNone')}
          // The user's own name (WCAG 1.3.5, #1297).
          autoComplete="name"
          autoFocus
          onChange={(event) => setTyped(event.target.value)}
          data-testid="reviewer-name"
        />
      </DialogForm>
    </Dialog>
  );
}

/** "Recorded as {name}" or "Recorded with no name", and a link that changes it. */
export function RecordedAs({ name, t, onChange }: { name: string | null; t: T; onChange: () => void }) {
  return (
    <p className="datum-meta af-recorded-as" data-testid="recorded-as">
      {name === null ? t('reviewRecordedNoName') : t('reviewRecordedAs', { name })}{' '}
      <ReferenceLink onClick={onChange} data-testid="recorded-as-change">
        {t('reviewRecordedChange')}
      </ReferenceLink>
    </p>
  );
}
