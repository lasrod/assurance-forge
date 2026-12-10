// @vitest-environment happy-dom
//
// An action from the Review tab's bar that takes its own button away leaves
// focus in the bar, on its first action (#832, after the accessibility
// audit); and only then: once focus has moved elsewhere, after a refused
// action or any other, a later render never moves it. The browser check is in
// e2e/no-longer-applies.spec.ts.

import { act, useState } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { useBarFocus } from './barFocus';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let host: HTMLElement;
let root: Root;
let set: { confirmShown: (shown: boolean) => void; tick: () => void; focus: ReturnType<typeof useBarFocus> };

function Bar() {
  const focus = useBarFocus();
  const [confirmShown, confirm] = useState(true);
  const [, tick] = useState(0);
  set = { confirmShown: confirm, tick: () => tick((n) => n + 1), focus };
  return (
    <div>
      <div ref={focus.bar}>
        <button data-testid="resolve">Resolve…</button>
        {confirmShown && <button data-testid="confirm">Still applies</button>}
      </div>
      <button data-testid="elsewhere">Elsewhere</button>
    </div>
  );
}

const button = (id: string) => host.querySelector<HTMLButtonElement>(`[data-testid="${id}"]`)!;

beforeEach(() => {
  host = document.createElement('div');
  document.body.append(host);
  root = createRoot(host);
  act(() => root.render(<Bar />));
});
afterEach(() => {
  act(() => root.unmount());
  host.remove();
});

describe('focus in the action bar', () => {
  it('goes to the first action when the button that had it is taken away', () => {
    button('confirm').focus();
    set.focus.hold();
    act(() => set.confirmShown(false));
    expect(document.activeElement).toBe(button('resolve'));
  });

  it('is not moved by a later render once focus left the button, even to the page (a refused action keeps its button)', () => {
    button('confirm').focus();
    set.focus.hold();
    // The action is refused and its button stays; the person then leaves it.
    act(() => set.tick());
    act(() => (document.activeElement as HTMLElement).blur());
    act(() => set.tick());
    act(() => set.confirmShown(false));
    expect(document.activeElement).toBe(document.body);
  });

  it('follows nothing when the action ran without focus in the bar', () => {
    button('elsewhere').focus();
    set.focus.hold();
    act(() => (document.activeElement as HTMLElement).blur());
    act(() => set.confirmShown(false));
    expect(document.activeElement).toBe(document.body);
  });
});
