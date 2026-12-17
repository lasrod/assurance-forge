// @vitest-environment happy-dom
//
// Enter on the canvas takes the focus to Element Properties' first field
// (#1293): a field in a closed section, or one hidden, is passed over, and
// the answer says whether the focus moved.

import { afterEach, describe, expect, it } from 'vitest';
import { focusDetailsField } from './detailsField';

/** An element `tag` with `attributes`, holding `children`. */
function made(tag: string, attributes: Record<string, string>, ...children: Element[]): HTMLElement {
  const element = document.createElement(tag);
  for (const [name, value] of Object.entries(attributes)) element.setAttribute(name, value);
  element.append(...children);
  return element;
}

const panel = (...children: Element[]) => document.body.append(made('section', { 'data-testid': 'element-properties' }, ...children));

afterEach(() => {
  document.body.replaceChildren();
});

describe('focusDetailsField', () => {
  it('focuses the first field that is shown', () => {
    panel(
      made('details', {}, made('summary', {}), made('div', { hidden: '' }, made('input', { id: 'closed' }))),
      made('div', { inert: '' }, made('input', { id: 'inert' })),
      made('div', { 'aria-hidden': 'true' }, made('input', { id: 'unseen' })),
      made('input', { id: 'first' }),
    );
    expect(focusDetailsField()).toBe(true);
    expect(document.activeElement?.id).toBe('first');
  });

  it('says false when no field takes the focus', () => {
    panel(made('div', { hidden: '' }, made('input', { id: 'closed' })));
    expect(focusDetailsField()).toBe(false);
    expect(document.activeElement).toBe(document.body);
  });

  it('goes on to the next field when one does not take the focus', () => {
    const refuses = made('input', { id: 'refuses' });
    refuses.focus = () => {};
    panel(refuses, made('input', { id: 'takes' }));
    expect(focusDetailsField()).toBe(true);
    expect(document.activeElement?.id).toBe('takes');
  });

  it('says false while the panel is not there', () => {
    expect(focusDetailsField()).toBe(false);
  });
});
