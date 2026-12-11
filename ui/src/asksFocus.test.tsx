// @vitest-environment happy-dom
//
// What an item's detail asks, closed, leaves focus on what is still there,
// not on the page (#1043): on the place given; for a removal, once the item
// has gone; also when the click that closed it focused nothing, or only the
// panel around it, as in WebKit; and only then: once focus has moved on, or
// has gone to its place, a later render never moves it. The browser checks are in e2e/review.spec.ts,
// e2e/challenge-round.spec.ts and e2e/why.spec.ts.

import { act, useState } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { useAsksFocus } from './asksFocus';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

interface Shown {
  asks: boolean;
  item: boolean;
  rows: string[];
  selected: string | null;
}

let host: HTMLElement;
let root: Root;
let set: { shown: (change: Partial<Shown>) => void; hold: ReturnType<typeof useAsksFocus> };

function Detail() {
  const [shown, setShown] = useState<Shown>({ asks: true, item: true, rows: ['F1', 'F2'], selected: 'F1' });
  const hold = useAsksFocus(() => host.querySelector<HTMLElement>('.af-review-asks'));
  set = { shown: (change) => setShown((before) => ({ ...before, ...change })), hold };
  return (
    <div tabIndex={-1} data-testid="panel">
      <ul role="listbox">
        {shown.rows.map((row) => (
          <li key={row} role="option" tabIndex={-1} aria-selected={row === shown.selected} data-testid={row}>
            {row}
          </li>
        ))}
      </ul>
      {shown.item && (
        <article className="af-finding">
          <h3 tabIndex={-1} data-testid="heading">
            F1
          </h3>
          {shown.asks && (
            <div className="af-review-asks">
              <input data-testid="note" />
              <button data-testid="cancel">Cancel</button>
            </div>
          )}
        </article>
      )}
      <button data-testid="elsewhere">Elsewhere</button>
    </div>
  );
}

const element = (id: string) => host.querySelector<HTMLElement>(`[data-testid="${id}"]`)!;
const heading = () => host.querySelector<HTMLElement>('[data-testid="heading"]');
const firstRow = () => host.querySelector<HTMLElement>('[role="option"]');

beforeEach(() => {
  host = document.createElement('div');
  document.body.append(host);
  root = createRoot(host);
  act(() => root.render(<Detail />));
});
afterEach(() => {
  act(() => root.unmount());
  host.remove();
});

describe('focus when what a detail asks is closed', () => {
  it('goes to the first place, and stays there when that place later goes', () => {
    element('note').focus();
    set.hold(() => [heading(), firstRow()]);
    act(() => set.shown({ asks: false }));
    expect(document.activeElement).toBe(element('heading'));
    // A change the person did not make takes the heading away: focus is not moved to the list.
    act(() => set.shown({ item: false }));
    expect(document.activeElement).not.toBe(firstRow());
  });

  it('for a removal, goes to the list once the item has gone, not to its row before', () => {
    element('cancel').focus();
    set.hold(() => [firstRow()], true);
    // What was asked closes before the review catches up: F1, going, is not the place.
    act(() => set.shown({ asks: false }));
    expect(document.activeElement).not.toBe(element('F1'));
    act(() => set.shown({ item: false, rows: ['F2'], selected: null }));
    expect(document.activeElement).toBe(element('F2'));
  });

  it('is kept when the click that closed it focused nothing (WebKit)', () => {
    (document.activeElement as HTMLElement | null)?.blur();
    expect(document.activeElement).toBe(document.body);
    set.hold(() => [heading()]);
    act(() => set.shown({ asks: false }));
    expect(document.activeElement).toBe(element('heading'));
  });

  it('is kept when the click that closed it focused only the panel around it (WebKit)', () => {
    element('panel').focus();
    set.hold(() => [heading()]);
    act(() => set.shown({ asks: false }));
    expect(document.activeElement).toBe(element('heading'));
  });

  it('is not moved once focus has gone elsewhere', () => {
    element('note').focus();
    set.hold(() => [heading()]);
    element('elsewhere').focus();
    act(() => set.shown({ rows: ['F1'] }));
    act(() => set.shown({ asks: false }));
    expect(document.activeElement).toBe(element('elsewhere'));
  });
});
