// Add covered item… (#1489, W106): what a cited report covers, chosen from
// what the file has already or named anew, with the version the report
// examined. Choosing one keeps two reports on the same component saying so
// of one component. One undo step; a refusal is shown at the field at fault
// and the dialog stays.

import { useEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import type { CaseInputs, EditLanguages } from '../core/Core';
import { caseText, quoting, slot } from '../shared/caseText';
import { folded } from '../diagram/ConnectDialog';
import { Button, Dialog, Field, HelpTip, SegmentedControl, Table, type TableColumn } from '../design';
import { DialogForm } from '../shared/DialogForm';
import type { MessageKey } from '../i18n/messages';
import { nameOptions } from '../properties/LanguageFields';
import { nameChoice } from '../languages/languages';
import type { CoveredRow } from '../properties/Covers';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

type CaseInput = CaseInputs['inputs'][number];

/** What the dialog asks for: another thing the report `artifact` covers, at what `revision` lists. */
export interface CoverAsk {
  artifact: string;
  report: { text: string; language: string | null | undefined };
  /** What it covers already: listed last, and not added again. */
  covered: readonly CoveredRow[];
  revision: number;
  inputs: readonly CaseInput[];
}

/** What is added: a key the file has (`name` null), or a new one with its name in `language`. */
export interface CoverChoice {
  key: string;
  name: string | null;
  language: string | null;
  version: string;
  /** How the status names it. */
  said: { text: string; language: string | null | undefined };
}

/** Why it was not added, in words, and the field at fault; the whole dialog's when null. */
export interface CoverRefusal {
  field: 'name' | 'key' | 'version' | null;
  text: string;
}

/** The key a name gives until the user writes another: lower case, each run of anything but letters and digits a hyphen. Letters of every script are kept. */
export function keyFor(name: string): string {
  return name
    .normalize('NFKC')
    .toLowerCase()
    .replace(/[^\p{L}\p{M}\p{N}]+/gu, '-')
    .replace(/^-+|-+$/g, '');
}

/** The things of the file whose name, key or version holds `text`; all of them when it is blank. */
export function inputFilter(inputs: readonly CaseInput[], text: string): readonly CaseInput[] {
  const wanted = folded(text.trim());
  if (!wanted) return inputs;
  return inputs.filter((each) => [each.name ?? '', each.key, ...each.versions].some((held) => folded(held).includes(wanted)));
}

/** In the file's order, those the report covers already last. */
export function inputOrder(inputs: readonly CaseInput[], covered: readonly CoveredRow[]): readonly CaseInput[] {
  const has = (each: CaseInput) => covered.some((row) => row.key === each.key);
  return [...inputs.filter((each) => !has(each)), ...inputs.filter(has)];
}

function nameOf(input: CaseInput): { text: string; language: string | null | undefined } {
  const name = input.name?.trim();
  return name ? { text: name, language: input.nameLanguage } : { text: input.key, language: undefined };
}

interface Props {
  ask: CoverAsk | null;
  t: T;
  languages: EditLanguages;
  onCancel: () => void;
  /** Adds it; answers why it was not, or null. */
  onDone: (ask: CoverAsk, choice: CoverChoice) => Promise<CoverRefusal | null>;
}

export function AddCoveredDialog(props: Props) {
  const { ask } = props;
  return <Body key={ask ? `${ask.artifact}|${ask.revision}` : 'closed'} {...props} />;
}

function Body({ ask, t, languages, onCancel, onDone }: Props) {
  const inputs = useMemo(() => inputOrder(ask?.inputs ?? [], ask?.covered ?? []), [ask]);
  const [mode, setMode] = useState<'held' | 'new'>(inputs.length > 0 ? 'held' : 'new');
  const [text, setText] = useState('');
  const rows = useMemo(() => inputFilter(inputs, text), [inputs, text]);
  const [chosenKey, setChosenKey] = useState<string | null>(null);
  const chosen = rows.find((each) => each.key === chosenKey) ?? null;
  const already = chosen === null ? null : (ask?.covered.find((row) => row.key === chosen.key) ?? null);
  const [name, setName] = useState('');
  const choice = useMemo(() => nameChoice(null, undefined, languages), [languages]);
  const [language, setLanguage] = useState<string | null>(null);
  const [ownKey, setOwnKey] = useState<string | null>(null);
  const key = ownKey ?? keyFor(name);
  // Typed for the item it is beside, and for no other: until then a row with one version gives it.
  const [ownVersion, setOwnVersion] = useState<string | null>(null);
  const version = ownVersion ?? (mode === 'held' && chosen?.versions.length === 1 ? chosen.versions[0] : '');
  const [refusal, setRefusal] = useState<CoverRefusal | null>(null);
  const [busy, setBusy] = useState(false);
  const action = useRef<HTMLButtonElement>(null);
  const nameField = useRef<HTMLInputElement>(null);
  const keyField = useRef<HTMLInputElement>(null);
  const versionField = useRef<HTMLInputElement>(null);
  useEffect(() => {
    const at = refusal?.field;
    if (at) ({ name: nameField, key: keyField, version: versionField })[at].current?.focus();
  }, [refusal]);

  const why =
    mode === 'held' && chosen === null
      ? t('coversNoneChosen')
      : mode === 'held' && already
        ? already.versions.length > 0
          ? t('coversAlready', { version: already.versions.join(t('listSeparator')) })
          : t('coversAlreadyNoVersion')
        : mode === 'new' && name.trim() === ''
          ? t('nameMissing')
          : mode === 'new' && key.trim() === ''
            ? t('coversKeyMissing')
            : version.trim() === ''
              ? t('coversEnterVersion')
              : null;

  const add = () => {
    if (!ask || busy || why !== null) return;
    if (mode === 'new' && ask.inputs.some((each) => each.key === key.trim())) {
      setRefusal({ field: 'key', text: t('coversKeyTaken') });
      return;
    }
    const done: CoverChoice =
      mode === 'held' && chosen
        ? { key: chosen.key, name: null, language: null, version: version.trim(), said: nameOf(chosen) }
        : {
            key: key.trim(),
            name: name.trim(),
            language: language ?? choice.choice,
            version: version.trim(),
            said: { text: name.trim(), language: language ?? choice.choice },
          };
    setBusy(true);
    void onDone(ask, done).then((reason) => {
      setBusy(false);
      setRefusal(reason);
    });
  };

  const choose = (id: string | null) => {
    if (id !== chosenKey) setOwnVersion(null);
    setChosenKey(id);
    setRefusal(null);
  };

  const columns = useMemo<TableColumn<CaseInput>[]>(
    () => [
      {
        id: 'name',
        header: t('coversName'),
        share: 3,
        minWidth: '10rem',
        rowHeader: true,
        icon: () => <span className="af-away-radio" aria-hidden="true" />,
        cell: (each): ReactNode => {
          const named = nameOf(each);
          return named.language === undefined ? <span className="datum-mono">{named.text}</span> : caseText(named.text, named.language);
        },
      },
      { id: 'key', header: t('coversKey'), share: 2, minWidth: '8rem', cell: (each) => each.key, className: 'datum-mono' },
      {
        id: 'versions',
        header: t('coversVersions'),
        share: 1,
        minWidth: '8rem',
        cell: (each) => (
          <>
            {each.versions.length > 0 ? <span className="datum-mono">{each.versions.join(t('listSeparator'))}</span> : <span className="af-away-none">{t('citeNoValue')}</span>}
            {ask?.covered.some((row) => row.key === each.key) && <span className="af-away-none af-cite-own">{t('coversAlreadyNoVersion')}</span>}
          </>
        ),
      },
    ],
    [t, ask],
  );
  const errorAt = (field: CoverRefusal['field']) => (refusal?.field === field ? refusal?.text : undefined);
  const versionInput = (
    <Field
      ref={versionField}
      label={t('propertyVersion')}
      value={version}
      error={errorAt('version')}
      errorLabel={t('severityError')}
      required
      mono
      autoComplete="off"
      spellCheck={false}
      onChange={(event) => {
        setOwnVersion(event.target.value);
        setRefusal(null);
      }}
      data-testid="covered-new-version"
    />
  );
  return (
    <Dialog
      className="af-away-dialog"
      title={ask ? quoting(t('coversAddTitle', { name: slot(0) }), [ask.report]) : ''}
      open={ask !== null}
      onOpenChange={(next) => {
        if (!next) onCancel();
      }}
      actions={(close) => (
        <>
          <Button onClick={close}>{t('cancel')}</Button>
          <Button ref={action} variant="primary" unavailable={why !== null} reason={why ?? undefined} loading={busy} onClick={add} data-testid="covered-confirm">
            {t('coversAddAction')}
          </Button>
        </>
      )}
    >
      <DialogForm action={action} missing={why !== null} className="af-away-add" onDone={add} data-testid="covered-dialog">
        {inputs.length > 0 && (
          <SegmentedControl<'held' | 'new'>
            legend={t('coversFrom')}
            name="covered-from"
            options={[
              { value: 'held', label: t('coversHeld') },
              { value: 'new', label: t('coversNew') },
            ]}
            value={mode}
            onChange={(next) => {
              setMode(next);
              setOwnVersion(null);
              setRefusal(null);
            }}
          />
        )}
        {mode === 'held' ? (
          <>
            <Field
              key="filter"
              label={t('awayFilter')}
              placeholder={t('coversFilterHint')}
              value={text}
              autoFocus
              autoComplete="off"
              spellCheck={false}
              onChange={(event) => {
                setText(event.target.value);
                setRefusal(null);
              }}
              data-testid="covered-filter"
            />
            <div className="af-away-table" data-testid="covered-table">
              <Table
                label={t('coversTable')}
                columns={columns}
                rows={rows}
                getRowId={(each) => each.key}
                selected={chosen?.key ?? null}
                onSelect={choose}
                onAction={(id) => {
                  choose(id);
                  versionField.current?.focus();
                }}
                actionHint={t('coversActionHint')}
                emptyLabel={t('awayNoMatch', { text: text.trim() })}
              />
            </div>
            <p className="datum-meta af-away-count" role="status" data-testid="covered-count">
              {text.trim() ? t('coversShown', { shown: rows.length, count: inputs.length }) : t('coversCount', { count: inputs.length })}
            </p>
            {/* Covered already, its version is changed in Element Properties, not here. */}
            <p className={already ? 'datum-meta' : 'af-visually-hidden'} role="status" data-testid="covered-already">
              {already ? why : ''}
            </p>
            {!already && versionInput}
          </>
        ) : (
          <>
            {choice.offered && (
              <SegmentedControl<string>
                legend={t('nameLanguage')}
                showLegend
                name="covered-name-language"
                options={nameOptions(choice.options, languages.interface, t)}
                value={language ?? choice.choice}
                onChange={setLanguage}
              />
            )}
            <Field
              key="name"
              ref={nameField}
              label={t('coversName')}
              value={name}
              lang={choice.offered ? (language ?? choice.choice) : undefined}
              error={errorAt('name')}
              errorLabel={t('severityError')}
              required
              autoFocus={inputs.length === 0}
              autoComplete="off"
              onChange={(event) => {
                setName(event.target.value);
                setRefusal(null);
              }}
              data-testid="covered-name"
            />
            <Field
              ref={keyField}
              label={t('coversKey')}
              toggletip={<HelpTip label={t('coversKeyAbout')} text={t('coversKeyIs')} />}
              value={key}
              error={errorAt('key')}
              errorLabel={t('severityError')}
              required
              mono
              autoComplete="off"
              spellCheck={false}
              onChange={(event) => {
                setOwnKey(event.target.value);
                setRefusal(null);
              }}
              data-testid="covered-key"
            />
            {versionInput}
          </>
        )}
        {refusal?.field === null && (
          <p className="af-away-refusal" role="alert" data-testid="covered-refusal">
            {refusal.text}
          </p>
        )}
      </DialogForm>
    </Dialog>
  );
}
