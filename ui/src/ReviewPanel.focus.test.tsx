// @vitest-environment happy-dom
//
// Remove… is asked from its Cancel, the safe one, as it is asked; a removal
// refused keeps focus on Remove, so that Enter retries rather than cancels
// (#1043). The browser check is in e2e/review.spec.ts.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { translate, type MessageKey } from './i18n/messages';
import { ItemAsks } from './ReviewPanel';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const t = (key: MessageKey, values?: Record<string, string | number>) => translate('en', key, values);
const none = () => {};

let host: HTMLElement;
let root: Root;

function show(refusal: string | null) {
  act(() =>
    root.render(
      <ItemAsks
        asking="remove"
        refusal={refusal}
        id="F1"
        kind="finding"
        note=""
        onNote={none}
        t={t}
        reviewer={null}
        onName={none}
        onCancel={none}
        onResolve={none}
        ending="fixed"
        onEnding={none}
        alsoRecord={false}
        onAlsoRecord={none}
        challengedNode="G1"
        onEnd={none}
        onWhy={none}
        onRemove={none}
        checking={false}
      />,
    ),
  );
}

beforeEach(() => {
  host = document.createElement('div');
  document.body.append(host);
  root = createRoot(host);
});
afterEach(() => {
  act(() => root.unmount());
  host.remove();
});

describe('Remove… asked of a finding', () => {
  it('is asked from Cancel, and a refusal keeps focus on Remove', () => {
    show(null);
    const cancel = [...host.querySelectorAll('button')].find((button) => button.textContent === 'Cancel');
    expect(document.activeElement).toBe(cancel);
    const remove = host.querySelector<HTMLButtonElement>('[data-testid="review-remove-confirm"]')!;
    remove.focus();
    show('The review is being read again.');
    expect(document.activeElement).toBe(remove);
  });
});
