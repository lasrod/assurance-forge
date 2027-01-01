// The user's name for reviews (FI5 of docs/architecture/review-findings.md,
// RT10 of review-tab.md): set in a dialog whose (?) says where it is used
// (DRv1 of docs/roadmap/ui-text.md), which also asks for it before anything
// is recorded with none (#1925). It is shown at the top of the Review tab,
// and where it is recorded, in the dialogs that file, accept and reject and
// in the form that resolves, as "Recorded as …". The storage is reviewer.ts.

import { useEffect, useRef, useState } from 'react';
import { Button, Dialog, Field, HelpTip, ListBox, ReferenceLink } from '../design';
import { DialogForm } from '../shared/DialogForm';
import type { MessageKey } from '../i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** Sets the name, typed or chosen from `used`, those in the open review; one of nothing but spaces is not saved. */
export function ReviewerNameDialog({ name, used, t, onSave, onCancel }: { name: string | null; used: readonly string[]; t: T; onSave: (name: string) => void; onCancel: () => void }) {
  const [typed, setTyped] = useState(name ?? '');
  const save = useRef<HTMLButtonElement>(null);
  const missing = typed.trim() === '';
  // Once drawn, not with `autoFocus`: over another dialog, that one still holds the focus then, and takes it back.
  const field = useRef<HTMLInputElement>(null);
  useEffect(() => field.current?.focus(), []);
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
          <Button ref={save} variant="primary" unavailable={missing} reason={t('reviewerNameMissing')} data-testid="reviewer-name-save" onClick={() => !missing && onSave(typed)}>
            {t('reviewerNameSave')}
          </Button>
        </>
      )}
    >
      <DialogForm action={save} missing={missing} onDone={() => onSave(typed)}>
        <Field
          label={t('reviewerNameField')}
          toggletip={<HelpTip label={t('reviewerNameAbout')} text={t('reviewerNameWhere')} data-testid="reviewer-name-where" />}
          value={typed}
          required
          // The user's own name (WCAG 1.3.5, #1297).
          autoComplete="name"
          ref={field}
          onChange={(event) => setTyped(event.target.value)}
          data-testid="reviewer-name"
        />
        {used.length > 0 && (
          <div className="af-reviewers-used" data-testid="reviewer-names-used">
            {/* The list's label, seen: its name is the ListBox's own (DG2). */}
            <span className="datum-field-label" aria-hidden>
              {t('reviewerNamesUsed')}
            </span>
            <ListBox label={t('reviewerNamesUsed')} items={used.map((each) => ({ value: each, label: each }))} value={used.find((each) => each === typed.trim()) ?? null} onChange={setTyped} />
          </div>
        )}
      </DialogForm>
    </Dialog>
  );
}

/** "Recorded as {name}", and a link that changes it; or that no name is set, and one that sets it. */
export function RecordedAs({ name, t, onChange }: { name: string | null; t: T; onChange: () => void }) {
  return (
    <p className="datum-meta af-recorded-as" data-testid="recorded-as">
      {name === null ? t('reviewRecordedNoName') : t('reviewRecordedAs', { name })}{' '}
      <ReferenceLink onClick={onChange} data-testid="recorded-as-change">
        {t(name === null ? 'reviewRecordedSet' : 'reviewRecordedChange')}
      </ReferenceLink>
    </p>
  );
}

/** Who is reviewing, at the top of the Review tab (#1925): pressed, it opens the dialog that sets the name. */
export function ReviewingAs({ name, t, onChange }: { name: string | null; t: T; onChange: () => void }) {
  return (
    <p className="datum-meta af-reviewing-as">
      <ReferenceLink onClick={onChange} data-testid="reviewing-as">
        {name === null ? t('reviewingAsNobody') : t('reviewingAs', { name })}
      </ReferenceLink>
    </p>
  );
}
