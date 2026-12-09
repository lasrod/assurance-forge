// Until DATUM has a radio group whose each choice has a (?) of its own: a
// stand-in on DATUM's checkbox row (.datum-checkbox-group), with native
// radios in a fieldset named by its legend, so arrow keys, the form value
// and the group's semantics come from the browser. Each choice's (?) is
// beside its label, never inside it, as DATUM's Checkbox puts its own.
// SegmentedControl is for choices that need no explanation each.

import { useId, type ReactNode } from 'react';

import { HelpTip } from './HelpTip';

export interface Choice<V extends string> {
  value: V;
  label: ReactNode;
  /** What the choice means, behind its (?): the (?)'s name, and its text. */
  tip?: { label: string; text: string };
}

export function ChoiceGroup<V extends string>({
  legend,
  choices,
  value,
  onChange,
  name,
  className,
  'data-testid': testId,
}: {
  /** The group's name, shown above it. */
  legend: ReactNode;
  choices: ReadonlyArray<Choice<V>>;
  value: V;
  onChange: (value: V) => void;
  /** The radios' name; one is made when none is given. */
  name?: string;
  className?: string;
  'data-testid'?: string;
}) {
  const made = useId();
  const group = name ?? made;
  return (
    <fieldset className={['af-choice-group', className].filter(Boolean).join(' ')} data-testid={testId}>
      <legend className="datum-field-label">{legend}</legend>
      {choices.map((choice) => (
        <span key={choice.value} className="datum-checkbox-group af-choice" data-choice={choice.value}>
          <label className="datum-checkbox af-radio">
            <input type="radio" name={group} value={choice.value} checked={choice.value === value} onChange={() => onChange(choice.value)} />
            <span>{choice.label}</span>
          </label>
          {choice.tip && <HelpTip label={choice.tip.label} text={choice.tip.text} data-testid={testId ? `${testId}-tip-${choice.value}` : undefined} />}
        </span>
      ))}
    </fieldset>
  );
}
