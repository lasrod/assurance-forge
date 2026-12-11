// Until DATUM's ListBox has an action for its items (lasrod/datum-ui#128):
// its stand-in. DATUM's ListBox is a single-selection listbox whose
// selection follows focus, so its onChange answers the arrow keys as well as a click: a list whose items
// open something must not open one at each arrow (WCAG 2.2 SC 3.2.2, #1066).
// Here the arrow keys, Home and End move the focus and the selection, and
// a click, Enter or Space on an item acts on it. Selecting does nothing
// else, so the selection goes when focus leaves: an item left marked would
// read as chosen, and in forced colours as a second focus ring.

import { useState, type FocusEvent, type KeyboardEvent, type MouseEvent } from 'react';
import { ListBox, type ListItem } from '@assurance-forge/datum-react';

interface ActionListBoxProps<V extends string> {
  label: string;
  items: ReadonlyArray<ListItem<V>>;
  /** An item chosen: clicked, or Enter or Space pressed on it. */
  onAction: (value: V) => void;
  className?: string;
}

/** The item of the option an event came from, unless it is unavailable. */
function itemOf<V extends string>(target: EventTarget, items: ReadonlyArray<ListItem<V>>): ListItem<V> | null {
  if (!(target instanceof Element)) return null;
  const option = target.closest('[role="option"]');
  const list = option?.closest('[role="listbox"]');
  if (!option || !list) return null;
  const item = items[[...list.querySelectorAll('[role="option"]')].indexOf(option)];
  return item && !item.disabled ? item : null;
}

export function ActionListBox<V extends string>({ label, items, onAction, className }: ActionListBoxProps<V>) {
  // The item the arrows reached: shown selected, so the list keeps its place.
  const [current, setCurrent] = useState<V | null>(null);
  const shown = items.some((item) => item.value === current) ? current : null;
  const click = (event: MouseEvent) => {
    const item = itemOf(event.target, items);
    if (item) onAction(item.value);
  };
  const key = (event: KeyboardEvent) => {
    if (event.key !== 'Enter' && event.key !== ' ') return;
    if (event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return;
    const item = itemOf(event.target, items);
    if (!item) return;
    // Space would scroll the page.
    event.preventDefault();
    onAction(item.value);
  };
  const blur = (event: FocusEvent) => {
    if (!(event.relatedTarget instanceof Node && event.currentTarget.contains(event.relatedTarget))) setCurrent(null);
  };
  return (
    // The list's own keys and clicks reach it first; this acts on them after.
    <div className="af-action-list" onClick={click} onKeyDown={key} onBlur={blur}>
      <ListBox label={label} className={className} items={items} value={shown} onChange={setCurrent} />
    </div>
  );
}
