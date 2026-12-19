// Until DATUM has a radio (lasrod/datum-ui, the issue named in
// standins.css): a native radio on DATUM's checkbox row, round, with its
// label. One name makes a group of radios wherever they are, so the arrow
// keys and the one checked come from the browser. ChoiceGroup and the
// finding dialog's guideline picker build on it.

import type { ReactNode } from 'react';

export function Radio({
  name,
  value,
  checked,
  onChange,
  label,
  describedBy,
}: {
  /** The group's name: every radio of one name is one choice. */
  name: string;
  value: string;
  checked: boolean;
  onChange: () => void;
  label: ReactNode;
  /** The id of what describes the choice, such as a line under it. */
  describedBy?: string;
}) {
  return (
    <label className="datum-checkbox af-radio">
      <input type="radio" name={name} value={value} checked={checked} onChange={onChange} aria-describedby={describedBy} />
      <span>{label}</span>
    </label>
  );
}
