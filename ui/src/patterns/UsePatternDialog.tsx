// Use pattern… (W80, W81; pattern templates plan, T4, TP10 to TP12): the
// pattern file chosen, what it asks, and the Goal's branch as the use would
// leave it. Answers on the left: the Goal and whether it takes the pattern's
// statement, a value for each parameter asked once, a list of instances for
// each solid ball (one a line; a table where each has several values, TP11), and an
// explicit answer for each hollow ball, none by default (GSN v3 §2:8.2.6).
// A ball inside a solid ball's branch is asked once per instance of it (T7,
// §2:8.2.7): after the outer ball's list, a section for each line, headed by
// the outer ball's identifier and that line's values, holds the inner balls'
// questions for it. Past a few lines (#894) the sections give way to a
// master–detail: the lines listed, each with how many answers inside it are
// still to give, and the section of the line selected beside them; the first
// answer missing selects its line when Apply is pressed. A ball inside a
// hollow ball follows it while it is included. A choice (T9) lists its
// alternatives by identifier and statement, a checkbox each (filled in with
// the instance's values when the choice is asked per instance: #1192), and holds no
// more than its label's m; what an alternative holds is asked, in a section
// headed by it, while it is chosen.
// The preview on the right is the core's, made on a copy of the case and
// redrawn as the answers complete. Nothing changes the case before Apply,
// which is one command and one undo step.
//
// No sentence stands in it (U6 of docs/roadmap/ui-text.md): what a
// parameter means is behind its (?), that a spreadsheet's rows can be pasted
// behind the table's, and why Apply cannot be chosen yet on the button itself.

import { composing } from '../shared/composing';
import { createContext, useContext, useEffect, useId, useMemo, useRef, useState, type KeyboardEvent } from 'react';

import { PreviewPicture } from '../canvas/PreviewPicture';
import type { FormBall, FormChoice, PatternForm, PatternFormResult, PatternPreview, PatternUseAsk } from '../core/Core';
import { Button, Checkbox, Dialog, Field, FieldLabel, HelpTip, ListBox, PropertyGrid, PropertyRow, SegmentedControl, Status } from '../design';
import type { MessageKey } from '../i18n/messages';
import { caseText, langOf, quoting, slot } from '../shared/caseText';
import {
  allMissing,
  answerKey,
  askOf,
  ballsInside,
  heldAt,
  choicesInside,
  columnsOf,
  emptyAnswers,
  filled,
  listEdited,
  missingPerLine,
  pathTo,
  readList,
  scopeValues,
  type HollowAnswer,
  chosenCount,
  type ListDeletion,
  type Missing,
  type PatternAnswers,
} from './patternUse';
import { InstanceTable } from './InstanceTable';
import { complete, rowsOf, wrongCells } from './instanceRows';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** How long the answers rest before the preview is asked again. */
const PREVIEW_DELAY_MS = 250;

/**
 * The fewest lines a solid ball's list has for the answers inside it to be
 * asked master–detail rather than stacked (#894): Figure 2:8-1's few hazards
 * read well stacked, a long list of commands does not.
 */
export const MASTER_DETAIL_FROM = 6;

/** The line selected in a master–detail, by its key, and its row, which a line whose text alone changed keeps. */
interface Picked {
  line: string;
  row: number;
}

/**
 * What every master–detail reads (#894): each answer still missing, the line
 * selected in each solid ball's list, by the list's answer key, and how many
 * times the first answer missing was asked to be shown, so its line is
 * brought into view each time.
 */
interface MasterDetailState {
  missing: readonly Missing[];
  picked: Readonly<Record<string, Picked>>;
  revealed: number;
  pick: (list: string, picked: Picked) => void;
  repick: (next: (picked: Record<string, Picked>) => Record<string, Picked>) => void;
}

const MasterDetailContext = createContext<MasterDetailState>({ missing: [], picked: {}, revealed: 0, pick: () => {}, repick: () => {} });

/** The pattern file chosen and what the core read of it. */
export interface UsePatternAsk {
  /** The file's name. */
  file: string;
  /** Its text, which the core reads again for the preview and the use. */
  text: string;
  result: PatternFormResult;
  /** The revision of the case the dialog opened on: a use asked of another is refused (AF-EDIT-009). */
  revision: number;
  /** The Goal the use is made on, or null for a new top-level Goal. */
  /** Its statement with the statement's `lang` (#1171): null for none, undefined when not known. */
  goal: { id: string; identifier: string; statement: string | null; statementLanguage?: string | null } | null;
  /**
   * Instantiate… (T10; TP17): the pattern is the branch drawn under the Goal,
   * which the use moves into a pattern package of the case; `text` is empty
   * and no other file can be chosen.
   */
  instantiate?: boolean;
}

export function UsePatternDialog(props: {
  ask: UsePatternAsk | null;
  t: T;
  /** The words for a refusal's code. */
  refusal: (code: string) => string;
  preview: (text: string, ask: PatternUseAsk) => Promise<PatternPreview>;
  /** Makes the use: null when it is made, else the code it was refused with. */
  onApply: (text: string, ask: PatternUseAsk) => Promise<string | null>;
  onChooseAnother: () => void;
  onCancel: () => void;
}) {
  // A fresh body for each file and Goal, so no answer of another stays.
  const key = props.ask ? `${props.ask.file}|${props.ask.goal?.id ?? ''}|${props.ask.text.length}` : 'closed';
  return <UsePatternBody key={key} {...props} />;
}

function UsePatternBody({
  ask,
  t,
  refusal,
  preview,
  onApply,
  onChooseAnother,
  onCancel,
}: {
  ask: UsePatternAsk | null;
  t: T;
  refusal: (code: string) => string;
  preview: (text: string, ask: PatternUseAsk) => Promise<PatternPreview>;
  onApply: (text: string, ask: PatternUseAsk) => Promise<string | null>;
  onChooseAnother: () => void;
  onCancel: () => void;
}) {
  const result = ask?.result ?? null;
  const form = result?.kind === 'form' ? result.form : null;
  const open = ask !== null;
  const onOpenChange = (next: boolean) => {
    if (!next) onCancel();
  };
  if (!form) {
    // The file is refused: why, and another can be chosen.
    const why = [ask?.file ? t('usePatternRefused', { file: ask.file }) : '', result?.kind === 'refused' ? refusal(result.code) : '', result?.kind === 'refused' && result.line ? t('usePatternLine', { line: result.line }) : ''].filter((each) => each !== '').join(' ');
    return (
      <Dialog
        title={t(ask?.instantiate ? 'instantiateRefusedTitle' : 'usePatternRefusedTitle')}
        // Described by why, the dialog's whole message, and by nothing while it has nothing to say (#1148).
        description={
          why === '' ? undefined : (
            <span className="af-away-refusal" role="alert" data-testid="use-pattern-refused">
              {why}
            </span>
          )
        }
        open={open}
        onOpenChange={onOpenChange}
        actions={(close) => (
          <>
            <Button onClick={close}>{t('cancel')}</Button>
            {!ask?.instantiate && (
              <Button variant="primary" onClick={onChooseAnother} data-testid="use-pattern-another">
                {t('usePatternChooseAnother')}
              </Button>
            )}
          </>
        )}
      />
    );
  }
  return <Answering ask={ask as UsePatternAsk} form={form} t={t} refusal={refusal} preview={preview} onApply={onApply} onOpenChange={onOpenChange} />;
}

/** The outer instances a ball is asked for, outermost first, as a phrase. */
function instancePhrase(instance: readonly string[]): string {
  return instance.join(' › ');
}

/**
 * What names a ball to the user: its element's identifier, or, for a ball on
 * the line into a choice (G5-Q1), which has none, the choice by the Goal
 * above it, as the choice's own question names it.
 */
function ballName(ball: { identifier: string; choice: string | null }, t: T): string {
  return ball.choice === null ? ball.identifier : t('choiceName', { identifier: ball.choice });
}

/** A ball's part of its test ids: its identifier, or `choice-` and the Goal above its choice. */
function ballTestId(ball: FormBall): string {
  return ball.choice === null ? ball.identifier : `choice-${ball.choice}`;
}

/** Why Apply cannot be chosen yet: the first answer missing, and for which outer instance. */
function missingPhrase(missing: Missing, t: T): string {
  if (missing.kind === 'value') return t('usePatternMissingValue', { token: missing.token });
  const identifier = missing.kind === 'choice' ? missing.identifier : ballName(missing, t);
  const inner = missing.instance.length > 0;
  const instance = instancePhrase(missing.instance);
  switch (missing.kind) {
    case 'list':
      return inner ? t('usePatternMissingListFor', { identifier, instance }) : t('usePatternMissingList', { identifier });
    case 'line':
      return inner
        ? t('usePatternBadLineFor', { identifier, instance, line: missing.line })
        : t('usePatternBadLine', { identifier, line: missing.line });
    case 'hollow':
      return inner ? t('usePatternMissingHollowFor', { identifier, instance }) : t('usePatternMissingHollow', { identifier });
    case 'choice':
      if (missing.bound === null) {
        return inner ? t('usePatternMissingChoiceAnyFor', { identifier, instance }) : t('usePatternMissingChoiceAny', { identifier });
      }
      return inner
        ? t('usePatternMissingChoiceFor', { identifier, instance, bound: missing.bound, total: missing.total })
        : t('usePatternMissingChoice', { identifier, bound: missing.bound, total: missing.total });
  }
}

function Answering({
  ask,
  form,
  t,
  refusal,
  preview,
  onApply,
  onOpenChange,
}: {
  ask: UsePatternAsk;
  form: PatternForm;
  t: T;
  refusal: (code: string) => string;
  preview: (text: string, ask: PatternUseAsk) => Promise<PatternPreview>;
  onApply: (text: string, ask: PatternUseAsk) => Promise<string | null>;
  onOpenChange: (open: boolean) => void;
}) {
  const [answers, setAnswers] = useState<PatternAnswers>(() => emptyAnswers(form));
  const [refused, setRefused] = useState<string | null>(null);
  const [applying, setApplying] = useState(false);
  const [picked, setPicked] = useState<Record<string, Picked>>({});
  const [revealed, setRevealed] = useState(0);
  const goal = ask.goal;
  const everyMissing = useMemo(() => allMissing(form, answers), [form, answers]);
  const missing = everyMissing[0] ?? null;
  const masterDetail = useMemo<MasterDetailState>(
    () => ({
      missing: everyMissing,
      picked,
      revealed,
      pick: (list, line) => setPicked((now) => ({ ...now, [list]: line })),
      repick: setPicked,
    }),
    [everyMissing, picked, revealed],
  );
  /** Selects the line of each list on the way to the first answer missing, so it is shown. */
  const showMissing = () => {
    if (missing === null) return;
    const path = pathTo(missing);
    if (path.length === 0) return;
    setPicked((now) => {
      const next = { ...now };
      for (const { list, line } of path) {
        const row = rowOf(form, answers, list, line);
        next[list] = { line, row };
      }
      return next;
    });
    setRevealed((now) => now + 1);
  };
  const instantiate = ask.instantiate === true;
  const asked = useMemo(() => {
    const made = askOf(form, answers, goal?.id ?? null);
    // Instantiate…: the Goal keeps its statement, the pattern's top being its copy.
    return made && instantiate ? { ...made, takeStatement: false, instantiate: true } : made;
  }, [form, answers, goal, instantiate]);
  const askedKey = asked ? JSON.stringify(asked) : null;

  // The preview, asked once the answers rest, for the answers it was asked for.
  // A preview of null: the core could not be asked, and none is coming.
  const [shown, setShown] = useState<{
    key: string;
    preview: PatternPreview | null;
  } | null>(null);
  useEffect(() => {
    if (!asked || !askedKey) return;
    let live = true;
    const timer = setTimeout(() => {
      void preview(ask.text, asked).then(
        (made) => {
          if (live) setShown({ key: askedKey, preview: made });
        },
        () => {
          if (live) setShown({ key: askedKey, preview: null });
        },
      );
    }, PREVIEW_DELAY_MS);
    return () => {
      live = false;
      clearTimeout(timer);
    };
    // The answers are named by their key: a new object of the same answers asks nothing.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [askedKey, ask.text, preview]);

  const change = (next: (answers: PatternAnswers) => PatternAnswers) => {
    setAnswers(next);
    setRefused(null);
  };
  const apply = () => {
    if (!asked || applying) return;
    setApplying(true);
    void onApply(ask.text, asked).then(
      (code) => {
        setApplying(false);
        // Not made: the answers stay, and the dialog says why when the core did.
        if (code !== null) setRefused(code ? refusal(code) : null);
      },
      () => setApplying(false),
    );
  };
  const applyButton = useRef<HTMLButtonElement>(null);
  const onKeyDown = (event: KeyboardEvent) => {
    if (!composing(event.nativeEvent) && event.key === 'Enter' && (event.ctrlKey || event.metaKey)) {
      event.preventDefault();
      // Not all answered: Apply takes the focus and says what is missing
      // first, and the line it is asked for is shown.
      if (missing !== null) {
        applyButton.current?.focus();
        showMissing();
      } else apply();
    }
  };
  const topFilled = form.topStatement && !instantiate ? filled(form.topStatement, answers.values) : null;
  const name = form.name ?? form.identifier;
  const current = shown && shown.key === askedKey ? shown.preview : null;
  const failed = shown !== null && shown.key === askedKey && shown.preview === null;
  const previewHeading = useId();

  return (
    <Dialog
      // Its name in its language (#1190); an identifier in its place, as Instantiate pattern… names its, keeps the interface's.
      title={quoting(t(instantiate ? 'instantiateTitle' : 'usePatternTitle', { name: slot(0) }), [{ text: name, language: form.name !== null && !instantiate ? form.nameLanguage : undefined }])}
      open
      onOpenChange={onOpenChange}
      className="af-use-pattern-dialog"
      actions={(close) => (
        <>
          <Button onClick={close}>{t('cancel')}</Button>
          <Button
            variant="primary"
            unavailable={missing !== null}
            reason={missing ? missingPhrase(missing, t) : undefined}
            loading={applying}
            onClick={apply}
            // A press on Apply unavailable shows its reason and, in a master–detail, the line it names.
            onClickCapture={missing !== null ? showMissing : undefined}
            ref={applyButton}
            aria-keyshortcuts="Control+Enter Meta+Enter"
            data-testid="use-pattern-apply"
          >
            {t('usePatternApply')}
          </Button>
        </>
      )}
    >
      <div className="af-use-pattern" onKeyDown={onKeyDown} data-testid="use-pattern">
        <div className="af-use-pattern-answers">
          <PropertyGrid data-values="text" className="af-use-pattern-about">
            <PropertyRow label={t('patternIdentifier')} value={form.identifier} mono />
            <PropertyRow label={t('patternVersion')} value={form.version} mono />
            {/* The pattern file's texts, each in its language (WCAG 3.1.2, #1190). */}
            {form.intent && <PropertyRow label={t('patternIntent')} value={caseText(form.intent, form.intentLanguage)} />}
            {form.applicability && <PropertyRow label={t('patternApplicability')} value={caseText(form.applicability, form.applicabilityLanguage)} />}
            {form.consequences && <PropertyRow label={t('patternConsequences')} value={caseText(form.consequences, form.consequencesLanguage)} />}
          </PropertyGrid>

          <fieldset className="af-use-pattern-group" data-testid="use-pattern-goal">
            <legend className="datum-field-label">{t('usePatternOn')}</legend>
            {goal ? (
              <p className="af-use-pattern-node">
                <span className="datum-mono">{goal.identifier}</span> {goal.statement !== null && caseText(goal.statement, goal.statementLanguage)}
              </p>
            ) : (
              <p className="af-use-pattern-node">{t('usePatternNewGoal')}</p>
            )}
            {topFilled !== null && (
              <PropertyGrid data-values="text">
                <PropertyRow
                  label={t('usePatternTopStatement')}
                  value={
                    <span data-testid="use-pattern-top" lang={langOf(form.topStatementLanguage)}>
                      {topFilled}
                    </span>
                  }
                />
              </PropertyGrid>
            )}
            {goal && topFilled !== null && (
              <Checkbox
                label={t('usePatternTakeStatement')}
                checked={answers.takeStatement}
                onChange={(event) => {
                  const checked = event.target.checked;
                  change((now) => ({ ...now, takeStatement: checked }));
                }}
                data-testid="use-pattern-take"
              />
            )}
          </fieldset>

          {form.parameters.length > 0 && (
            <fieldset className="af-use-pattern-group" data-testid="use-pattern-parameters">
              <legend className="datum-field-label">{t('usePatternParameters')}</legend>
              {form.parameters.map((parameter, index) => (
                <Field
                  key={parameter.token}
                  label={parameter.token}
                  value={answers.values[parameter.token] ?? ''}
                  required
                  autoComplete="off"
                  autoFocus={index === 0}
                  toggletip={
                    parameter.definition ? (
                      <HelpTip
                        label={t('usePatternParameterAbout', {
                          token: parameter.token,
                        })}
                        text={parameter.definition}
                        lang={langOf(parameter.definitionLanguage)}
                        data-testid="use-pattern-parameter-tip"
                      />
                    ) : undefined
                  }
                  onChange={(event) => {
                    const value = event.target.value;
                    change((now) => ({
                      ...now,
                      values: { ...now.values, [parameter.token]: value },
                    }));
                  }}
                  data-testid={`use-pattern-value-${parameter.token}`}
                />
              ))}
            </fieldset>
          )}

          <MasterDetailContext value={masterDetail}>
            <Inside form={form} outer={null} alternative={null} scope={[]} answers={answers} t={t} change={change} />
          </MasterDetailContext>
        </div>

        <section className="af-use-pattern-preview" aria-labelledby={previewHeading} data-testid="use-pattern-preview">
          <h3 id={previewHeading} className="datum-field-label">
            {t('usePatternPreview')}
          </h3>
          {!asked ? (
            <Status data-testid="use-pattern-unanswered">{t('usePatternNotAnswered')}</Status>
          ) : failed ? (
            <p className="af-away-refusal" role="status" data-testid="use-pattern-preview-failed">
              {t('usePatternPreviewFailed')}
            </p>
          ) : current?.kind === 'refused' ? (
            // Polite: it may follow the answers as they are typed.
            <p className="af-away-refusal" role="status" data-testid="use-pattern-preview-refused">
              {refusal(current.code)}
            </p>
          ) : current?.kind === 'preview' ? (
            <PreviewPicture
              diagram={current.diagram}
              added={current.added}
              addedLines={current.addedLines}
              changed={current.changed}
              label={t('usePatternPreviewLabel', {
                count: current.added.length,
              })}
            />
          ) : (
            <div className="af-preview-picture" aria-busy="true" />
          )}
        </section>
      </div>
      {/* Beside the actions, out of the answers' scroll: Apply keeps the focus. */}
      {refused && (
        <p className="af-away-refusal" role="alert" data-testid="use-pattern-refusal">
          {refused}
        </p>
      )}
    </Dialog>
  );
}

/** The questions of the balls and choices one place holds: `outer`'s branch, or a choice's `alternative`'s, or the top. */
function Inside({
  form,
  outer,
  alternative,
  scope,
  answers,
  t,
  change,
}: {
  form: PatternForm;
  outer: string | null;
  alternative: string | null;
  scope: readonly string[];
  answers: PatternAnswers;
  t: T;
  change: (next: (answers: PatternAnswers) => PatternAnswers) => void;
}) {
  return (
    <>
      {ballsInside(form, outer, alternative).map((inner) => (
        <Ball key={inner.element} form={form} ball={inner} scope={scope} answers={answers} t={t} change={change} />
      ))}
      {choicesInside(form, outer, alternative).map((inner) => (
        <Choice key={inner.element} form={form} choice={inner} scope={scope} answers={answers} t={t} change={change} />
      ))}
    </>
  );
}

/** The row of line `line` in the list keyed `list`, or 0 when it is not found. */
function rowOf(form: PatternForm, answers: PatternAnswers, list: string, line: string): number {
  const element = list.startsWith('[') ? ((JSON.parse(list) as string[])[0] ?? '') : list;
  const ball = form.balls.find((each) => each.element === element);
  if (!ball) return 0;
  const read = readList(heldAt(answers.lists, list) ?? '', columnsOf(ball));
  return read.kind === 'rows' ? Math.max(0, read.keys.indexOf(line)) : 0;
}

/** Whether `form` holds a question inside `outer`'s branch, or its `alternative`'s. */
function holdsQuestions(form: PatternForm, outer: string, alternative: string | null = null): boolean {
  return ballsInside(form, outer, alternative).length > 0 || choicesInside(form, outer, alternative).length > 0;
}

/**
 * One choice's question (T9), for the outer instances `scope` names: its
 * alternatives, a checkbox each, by identifier and statement, the
 * statement filled in as the instance would build it; once its
 * label's m are chosen, one left out not counted, the others wait until one is cleared. Then, for each
 * alternative chosen that holds questions, a section headed by it.
 */
function Choice({
  form,
  choice,
  scope,
  answers,
  t,
  change,
}: {
  form: PatternForm;
  choice: FormChoice;
  scope: readonly string[];
  answers: PatternAnswers;
  t: T;
  change: (next: (answers: PatternAnswers) => PatternAnswers) => void;
}) {
  const countId = useId();
  const key = answerKey(choice.element, scope);
  const chosen = heldAt(answers.chosen, key) ?? [];
  const count = chosenCount(form, choice, answers, scope);
  const full = choice.bound !== null && count >= choice.bound;
  // Each alternative's statement as this instance would build it (#1192): the
  // parameters asked once and the columns of the lines around it filled in.
  const values = { ...answers.values, ...scopeValues(form, choice.within, choice.alternative, scope) };
  // Filled in, the pattern's text keeps its language (#1190).
  const statementOf = (each: FormChoice['alternatives'][number]) => (each.statement === null ? null : caseText(filled(each.statement, values), each.statementLanguage));
  const toggle = (element: string, on: boolean) =>
    change((now) => {
      const before = heldAt(now.chosen, key) ?? [];
      const after = on ? [...before.filter((each) => each !== element), element] : before.filter((each) => each !== element);
      return { ...now, chosen: { ...now.chosen, [key]: after } };
    });
  return (
    <fieldset className="af-use-pattern-group" data-testid={`use-pattern-choice-${choice.goal}`}>
      <legend className="datum-field-label">{t('usePatternChoiceLegend', { identifier: choice.goal })}</legend>
      <div className="af-use-pattern-alternatives" role="group" aria-describedby={countId}>
        {choice.alternatives.map((each) => {
          const checked = chosen.includes(each.element);
          return (
            <Checkbox
              key={each.element}
              label={
                <>
                  <span className="datum-mono">{each.identifier}</span> {statementOf(each)}
                </>
              }
              checked={checked}
              unavailable={!checked && full}
              reason={!checked && full ? t('usePatternChoiceFull', { bound: choice.bound ?? 0, total: choice.alternatives.length }) : undefined}
              onChange={(event) => toggle(each.element, event.target.checked)}
              data-testid={`use-pattern-alternative-${each.identifier}`}
            />
          );
        })}
      </div>
      {/* What a choice builds behind its (?), after the count: outside the legend, so the group's name is the legend alone. */}
      <div className="af-use-pattern-count-row">
        <p id={countId} className="datum-meta af-use-pattern-count" data-testid={`use-pattern-chosen-${choice.goal}`}>
          {t('usePatternChosenCount', { count })}
          {chosen.length > count && ` · ${t('usePatternChosenLeftOut', { count: chosen.length - count })}`}
          {choice.label && (
            <>
              {' · '}
              {t('usePatternChoiceLabel')}: {caseText(choice.label, choice.labelLanguage)}
            </>
          )}
        </p>
        <HelpTip label={t('usePatternChoiceAbout', { identifier: choice.goal })} text={t('usePatternChoiceTip')} data-testid={`use-pattern-choice-tip-${choice.goal}`} />
      </div>
      {choice.alternatives
        .filter((each) => chosen.includes(each.element) && holdsQuestions(form, choice.element, each.element))
        .map((each) => (
          <fieldset key={each.element} className="af-use-pattern-group af-use-pattern-instance" data-testid="use-pattern-alternative-section">
            <legend className="datum-field-label">
              <span className="datum-mono">{each.identifier}</span> {statementOf(each)}
            </legend>
            <Inside form={form} outer={choice.element} alternative={each.element} scope={scope} answers={answers} t={t} change={change} />
          </fieldset>
        ))}
    </fieldset>
  );
}

/**
 * One ball's question, for the outer instances `scope` names (the keys of
 * their lines, outermost first; none for a ball no solid ball holds): a
 * solid ball's list, then a section per line for the balls inside it; or a
 * hollow ball's answer, then, while it is included, the balls inside it.
 */
function Ball({
  form,
  ball,
  scope,
  answers,
  t,
  change,
}: {
  form: PatternForm;
  ball: FormBall;
  scope: readonly string[];
  answers: PatternAnswers;
  t: T;
  change: (next: (answers: PatternAnswers) => PatternAnswers) => void;
}) {
  const listId = useId();
  const labelId = useId();
  const countId = useId();
  const statementId = useId();
  const key = answerKey(ball.element, scope);
  const inside = holdsQuestions(form, ball.element);
  const { picked, repick } = useContext(MasterDetailContext);
  // The deletion being made in the list, letter by letter.
  const deletion = useRef<ListDeletion<Picked> | null>(null);
  // Before the last step in the table that no field can take back, and what it made.
  const step = useRef<{ answers: PatternAnswers; selected: Record<string, Picked>; made: { answers: PatternAnswers; selected: Record<string, Picked> } } | null>(null);
  const [held, setHeld] = useState<number | null>(null);
  const name = ballName(ball, t);
  const testId = ballTestId(ball);
  // A ball on the line into a choice is named by its Goal, in words. It has
  // no statement of its own: the choice's label is shown in each instance's
  // question, beside the count it bounds, not here beside the list's count.
  const legend = <legend className={ball.choice === null ? 'datum-field-label datum-mono' : 'datum-field-label'}>{name}</legend>;
  // Otherwise its statement, filled in as a choice's alternatives are
  // (#1213): the parameters asked once and the columns of the lines around
  // it. Its own columns, which its list gives, stay as their tokens.
  const values = { ...answers.values, ...scopeValues(form, ball.within, ball.alternative, scope) };
  const statement = ball.choice === null && ball.statement !== null ? filled(ball.statement, values) : null;
  if (ball.kind === 'optional') {
    const answer = heldAt(answers.hollow, key) ?? '';
    return (
      <fieldset className="af-use-pattern-group" data-testid={`use-pattern-ball-${testId}`}>
        {legend}
        {statement !== null && (
          <p className="af-use-pattern-node" lang={langOf(ball.statementLanguage)}>
            {statement}
          </p>
        )}
        <SegmentedControl<Exclude<HollowAnswer, ''>>
          legend={t('usePatternMissingHollow', { identifier: name })}
          options={[
            { value: 'include', label: t('usePatternInclude') },
            { value: 'leave', label: t('usePatternLeaveOut') },
          ]}
          // None chosen until the user answers (§2:8.2.6): a question the pattern's use needs answered.
          value={answer === '' ? null : answer}
          required
          onChange={(value) =>
            change((now) => ({
              ...now,
              hollow: { ...now.hollow, [key]: value },
            }))
          }
        />
        {answer === 'include' && inside && <Inside form={form} outer={ball.element} alternative={null} scope={scope} answers={answers} t={t} change={change} />}
      </fieldset>
    );
  }
  const columns = columnsOf(ball);
  const text = heldAt(answers.lists, key) ?? '';
  const read = readList(text, columns);
  const rows = columns.length > 1 ? rowsOf(text, columns.length) : null;
  const count = read.kind === 'rows' ? read.rows.length : (rows?.filter(complete).length ?? 0);
  // The first row to show as wrong: not one still being typed, though Apply waits for it.
  const wrong = rows?.findIndex((row, at) => wrongCells(row, at === held).includes(true)) ?? -1;
  // Several are asked in a table, a field each (#1967); one is a list, a line each.
  const several = columns.length > 1;
  const only = ball.parameters[0];
  const describedBy = statement !== null ? `${statementId} ${countId}` : countId;
  // A line whose text alone changed keeps the answers inside it, and stays selected.
  const edit = (value: string, caret: number, whole = false) => {
    const edited = listEdited(form, { answers, selected: picked as Record<string, Picked> }, ball, scope, value, caret, deletion.current);
    deletion.current = edited.deletion;
    step.current = whole ? { answers, selected: picked as Record<string, Picked>, made: edited } : null;
    change(() => edited.answers);
    repick(() => edited.selected);
  };
  const undo = () => {
    const last = step.current;
    if (last?.made.answers !== answers) return false;
    step.current = null;
    deletion.current = null;
    change(() => last.answers);
    // A line selected since stays so.
    repick((now) => (now === last.made.selected ? last.selected : now));
    return true;
  };
  return (
    <fieldset className="af-use-pattern-group" data-testid={`use-pattern-ball-${testId}`}>
      {legend}
      {statement !== null && (
        <p id={statementId} className="af-use-pattern-node" lang={langOf(ball.statementLanguage)}>
          {statement}
        </p>
      )}
      <div className="af-text-property datum-field" data-multiline="">
        <FieldLabel
          htmlFor={listId}
          labelId={labelId}
          className="af-field-label-row"
          toggletip={
            several ? (
              <HelpTip label={t('usePatternInstancesAbout')} text={t('usePatternInstancesTip')} data-testid="use-pattern-instances-tip" />
            ) : only?.definition ? (
              <HelpTip label={t('usePatternParameterAbout', { token: only.token })} text={only.definition} lang={langOf(only.definitionLanguage)} data-testid="use-pattern-column-tip" />
            ) : undefined
          }
        >
          {columns.length > 0 && !several
            ? t('usePatternInstances', { identifier: name, columns: columns.join(t('listSeparator')) })
            : t(several ? 'usePatternInstancesRows' : 'usePatternInstancesNoColumns', { identifier: name })}
        </FieldLabel>
        {several ? (
          <InstanceTable
            columns={ball.parameters}
            text={text}
            identifier={name}
            held={held}
            firstId={listId}
            labelledBy={labelId}
            describedBy={describedBy}
            t={t}
            onHold={setHeld}
            onEdit={edit}
            onUndo={undo}
            testId={`use-pattern-list-${testId}`}
          />
        ) : (
          <textarea
            id={listId}
            className="datum-input af-text-input af-use-pattern-list"
            rows={4}
            value={text}
            spellCheck={false}
            aria-describedby={describedBy}
            aria-invalid={read.kind === 'bad' || undefined}
            onChange={(event) => edit(event.target.value, event.target.selectionStart)}
            data-testid={`use-pattern-list-${testId}`}
          />
        )}
        <p id={countId} className="datum-meta af-use-pattern-count" data-testid={`use-pattern-count-${testId}`}>
          {wrong >= 0 ? (
            <span className="af-away-refusal">{t('usePatternBadLine', { identifier: name, line: wrong + 1 })}</span>
          ) : (
            t('usePatternInstanceCount', { count })
          )}
          {ball.label && (
            <>
              {' · '}
              {t('multiplicity')}: {caseText(ball.label, ball.labelLanguage)}
            </>
          )}
        </p>
      </div>
      {/* T7: the balls inside, asked once per line of this list; master–detail for a long one (#894). */}
      {inside && read.kind === 'rows' && read.rows.length >= MASTER_DETAIL_FROM && (
        <MasterDetail form={form} ball={ball} scope={scope} listKey={key} read={read} answers={answers} t={t} change={change} />
      )}
      {inside &&
        read.kind === 'rows' &&
        read.rows.length < MASTER_DETAIL_FROM &&
        read.rows.map((_, row) => {
          const line = read.keys[row] ?? '';
          return (
            <fieldset key={line} className="af-use-pattern-group af-use-pattern-instance" data-testid="use-pattern-instance">
              <legend className="datum-field-label">
                <InstanceOf ball={ball} label={read.labels[row]} t={t} />
              </legend>
              <Inside form={form} outer={ball.element} alternative={null} scope={[...scope, line]} answers={answers} t={t} change={change} />
            </fieldset>
          );
        })}
    </fieldset>
  );
}

/**
 * What heads an instance's section: the ball's identifier, set as one, and
 * the instance's `label`; or, for a ball on the line into a choice, which has
 * no identifier, the choice for the instance in words ("G1’s choice for
 * overheating"), as one face would run a name into its value.
 */
function InstanceOf({ ball, label, t }: { ball: FormBall; label: string | undefined; t: T }) {
  if (ball.choice !== null) return <>{t('usePatternChoiceFor', { identifier: ball.choice, instance: label ?? '' })}</>;
  return (
    <>
      <span className="datum-mono">{ball.identifier}</span> {label}
    </>
  );
}

/**
 * A long list's inner answers, master–detail (#894): its lines, a listbox
 * with how many answers inside each are still to give, and beside it the
 * section of the line selected, as the stacked layout heads it. The answers
 * are the dialog's, kept by line, so moving between lines loses none. The
 * line selected is kept by key, or by row while the line's text alone
 * changes; the first line until one is chosen.
 */
function MasterDetail({
  form,
  ball,
  scope,
  listKey,
  read,
  answers,
  t,
  change,
}: {
  form: PatternForm;
  ball: FormBall;
  scope: readonly string[];
  listKey: string;
  read: { keys: string[]; labels: string[] };
  answers: PatternAnswers;
  t: T;
  change: (next: (answers: PatternAnswers) => PatternAnswers) => void;
}) {
  const { missing, picked, revealed, pick } = useContext(MasterDetailContext);
  const listRef = useRef<HTMLDivElement>(null);
  const was = heldAt(picked, listKey);
  const row = was === undefined ? 0 : read.keys.includes(was.line) ? read.keys.indexOf(was.line) : Math.min(was.row, read.keys.length - 1);
  const line = read.keys[row] ?? '';
  const perLine = missingPerLine(missing, ball.element, scope);
  const counts = read.keys.map((each) => perLine.get(each) ?? 0);
  const answered = counts.filter((count) => count === 0).length;
  // The line selected stays in view in the list, chosen here or by the first
  // answer missing; the list alone scrolls, not the answers around it.
  useEffect(() => {
    const list = listRef.current?.querySelector<HTMLElement>('[role="listbox"]');
    const option = list?.querySelector<HTMLElement>('[role="option"][aria-selected="true"]');
    if (!list || !option) return;
    const top = option.getBoundingClientRect().top - list.getBoundingClientRect().top - list.clientTop + list.scrollTop;
    if (top < list.scrollTop) list.scrollTop = top;
    else if (top + option.offsetHeight > list.scrollTop + list.clientHeight) list.scrollTop = top + option.offsetHeight - list.clientHeight;
  }, [line, revealed]);
  // A line found by its row, its own gone: the line now there is the one selected from here on.
  useEffect(() => {
    if (was !== undefined && was.line !== line && line !== '') pick(listKey, { line, row });
  }, [was, line, row, listKey, pick]);
  const label = t('usePatternAnswersBy', { identifier: ballName(ball, t) });
  return (
    <div className="af-use-pattern-master-detail" data-testid="use-pattern-master-detail">
      <div className="af-use-pattern-master-detail-grid">
        <div className="af-use-pattern-master" ref={listRef}>
          <div className="af-use-pattern-master-head">
            {/* The list's label, seen: its name is the ListBox's own (DG2). */}
            <span className="datum-field-label" aria-hidden>
              {label}
            </span>
            <span className="datum-meta" data-testid={`use-pattern-answered-${ballTestId(ball)}`}>
              {t('usePatternInstancesAnswered', { done: answered, count: read.keys.length })}
            </span>
          </div>
          <ListBox
            label={label}
            className="af-use-pattern-master-list"
            items={read.keys.map((each, at) => ({
              value: each,
              label: read.labels[at] ?? each,
              meta: (
                <span data-missing={counts[at] ?? 0} data-testid="use-pattern-missing">
                  {(counts[at] ?? 0) > 0 ? t('usePatternInstanceMissing', { count: counts[at] ?? 0 }) : t('usePatternInstanceAnswered')}
                </span>
              ),
            }))}
            value={line}
            onChange={(next) => pick(listKey, { line: next, row: Math.max(0, read.keys.indexOf(next)) })}
          />
        </div>
        <fieldset key={line} className="af-use-pattern-group af-use-pattern-instance" data-testid="use-pattern-instance">
          <legend className="datum-field-label">
            <InstanceOf ball={ball} label={read.labels[row]} t={t} />
          </legend>
          <Inside form={form} outer={ball.element} alternative={null} scope={[...scope, line]} answers={answers} t={t} change={change} />
        </fieldset>
      </div>
    </div>
  );
}
