// @vitest-environment happy-dom
//
// The stand-in that keeps focus on the same control when the docks regroup
// (#1118): which control it finds again. The browser checks are in
// e2e/workspace.spec.ts.

import { afterEach, describe, expect, it } from 'vitest';
import { focusTargets, heldFocus } from './workspaceFocus';

afterEach(() => document.body.replaceChildren());

/** An element with its attributes and children, built rather than parsed (GP15). */
function el(tag: string, attributes: Record<string, string> = {}, ...children: Array<Node | string>): HTMLElement {
  const element = document.createElement(tag);
  for (const [name, value] of Object.entries(attributes)) element.setAttribute(name, value);
  element.append(...children);
  return element;
}

/** A view drawn as DATUM draws a stacked one: a header with Hide, then the body. */
function view(...body: Node[]): HTMLElement {
  const place = el('div', {}, el('header', {}, el('button', { 'data-workspace-hide-view': 'v' }, 'Hide')), el('div', { class: 'datum-panel-body' }, ...body));
  document.body.append(place);
  return place;
}

const item = (text: string, attributes: Record<string, string> = {}) => el('li', { role: 'treeitem', tabindex: '-1', ...attributes }, text);
const tree = () => el('ul', { role: 'tree' }, item('G2'), item('G1'), item('G2', { tabindex: '0' }));

describe('the control found again (#1118)', () => {
  it('is the one at the same place among those alike: the second tree item for one element', () => {
    const before = view(tree());
    const held = heldFocus('v', before.querySelectorAll('[role="treeitem"]')[2]!, before);
    before.remove();
    const after = view(tree());
    expect(focusTargets(after, held)[0]).toBe(after.querySelectorAll('[role="treeitem"]')[2]);
  });

  it('is never one that cannot take focus, and never the header’s Hide', () => {
    const before = view(item('Context', { tabindex: '0', 'data-testid': 'row' }));
    const held = heldFocus('v', before.querySelector('[role="treeitem"]')!, before);
    before.remove();
    // A wrapper of the same role and words, which cannot take focus, before it; then nothing alike.
    const after = view(el('div', { role: 'treeitem', 'data-testid': 'row' }, 'Context'), el('input', { 'aria-label': 'Name' }));
    expect(focusTargets(after, held)).toEqual([after.querySelector('input')]);
  });

  it('is a field by its label, or by none, not by the text typed in it', () => {
    const before = view(el('textarea', {}, 'Old'));
    const held = heldFocus('v', before.querySelector('textarea')!, before);
    before.remove();
    const after = view(el('button', {}, 'Other'), el('textarea', {}, 'Typed since'));
    expect(focusTargets(after, held)[0]).toBe(after.querySelector('textarea'));
  });
});
