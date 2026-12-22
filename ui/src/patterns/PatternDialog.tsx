// File ▸ New pattern… (W64; pattern templates plan, TP2, TP3): the
// pattern's name, its identifier and its version, asked for before it is
// made, as a new module's name is (W57). The identifier follows the name
// until the user types one of their own. While one is blank Create is
// unavailable and says which (UT4).

import { useRef, useState } from 'react';
import { Button, Dialog, Field, HelpTip } from '../design';
import { DialogForm } from '../shared/DialogForm';
import type { MessageKey } from '../i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** What the dialog gives: the pattern's name, identifier and version, each trimmed. */
export interface PatternAsked {
  name: string;
  identifier: string;
  version: string;
}

/**
 * An identifier made from a pattern's name: its letters and digits in lower
 * case, every run of anything else one hyphen, none at either end. A
 * catalogue knows a pattern by it (GSN v3 §1:3.4.1); the user may write
 * another.
 */
export function patternIdentifier(name: string): string {
  return name
    .normalize('NFKC')
    .toLowerCase()
    .replace(/[^\p{L}\p{N}]+/gu, '-')
    .replace(/^-+|-+$/g, '');
}

/**
 * The file a new pattern is saved as until the user names another: its
 * name, with what a file name cannot hold made a hyphen, and `.sacm` (NC6);
 * `fallback` when nothing is left of the name.
 */
export function patternFileName(name: string, fallback: string): string {
  // eslint-disable-next-line no-control-regex
  const kept = name.replace(/[\\/:*?"<>|\u0000-\u001f]+/g, '-').trim().replace(/^\.+/, '');
  return kept === '' ? fallback : `${kept}.sacm`;
}

/** What New pattern still needs, the first in the fields' order, as a message key; null when it can be made. */
export function patternMissing(asked: PatternAsked): MessageKey | null {
  if (asked.name.trim() === '') return 'nameMissing';
  if (asked.identifier.trim() === '') return 'patternIdentifierMissing';
  if (asked.version.trim() === '') return 'patternVersionMissing';
  return null;
}

export function PatternDialog(props: {
  /** Open with these first values, or closed (null). */
  ask: PatternAsked | null;
  t: T;
  onCancel: () => void;
  onDone: (asked: PatternAsked) => void;
}) {
  // A fresh body for each ask, so the name is there when the field takes the focus.
  const key = props.ask ? `${props.ask.name}|${props.ask.identifier}|${props.ask.version}` : 'closed';
  return <PatternDialogBody key={key} {...props} />;
}

function PatternDialogBody({
  ask,
  t,
  onCancel,
  onDone,
}: {
  ask: PatternAsked | null;
  t: T;
  onCancel: () => void;
  onDone: (asked: PatternAsked) => void;
}) {
  const [name, setName] = useState(ask?.name ?? '');
  // Null while it follows the name.
  const [typed, setTyped] = useState<string | null>(null);
  const [version, setVersion] = useState(ask?.version ?? '');
  const identifier = typed ?? patternIdentifier(name);
  const missing = patternMissing({ name, identifier, version });
  const action = useRef<HTMLButtonElement>(null);
  const done = () => {
    if (!ask || missing !== null) return;
    onDone({ name: name.trim(), identifier: identifier.trim(), version: version.trim() });
  };
  return (
    <Dialog
      title={t('patternNewTitle')}
      open={ask !== null}
      onOpenChange={(next) => {
        if (!next) onCancel();
      }}
      actions={(close) => (
        <>
          <Button onClick={close}>{t('cancel')}</Button>
          <Button ref={action} variant="primary" unavailable={missing !== null} reason={missing !== null ? t(missing) : undefined} onClick={done} data-testid="pattern-confirm">
            {t('patternCreate')}
          </Button>
        </>
      )}
    >
      <DialogForm action={action} missing={missing !== null} className="af-pattern-form" onDone={done}>
        <Field
          label={t('patternName')}
          value={name}
          required
          autoFocus
          autoComplete="off"
          onChange={(event) => setName(event.target.value)}
          onFocus={(event) => event.target.select()}
          data-testid="pattern-name"
        />
        <Field
          label={t('patternIdentifier')}
          toggletip={<HelpTip label={t('patternIdentifierAbout')} text={t('patternIdentifierHint')} data-testid="pattern-identifier-tip" />}
          value={identifier}
          required
          autoComplete="off"
          onChange={(event) => setTyped(event.target.value)}
          data-testid="pattern-identifier"
        />
        <Field
          label={t('patternVersion')}
          placeholder={t('patternVersionPlaceholder')}
          value={version}
          required
          autoComplete="off"
          onChange={(event) => setVersion(event.target.value)}
          data-testid="pattern-version"
        />
      </DialogForm>
    </Dialog>
  );
}
