// @vitest-environment happy-dom
//
// Where the focus goes as a dialog closes (#1157, #1242, WCAG 2.4.3), in the
// order returnFocus.ts says: to what opened it, else to what is left of its
// panel, else to the diagram, else to the page's first button; also when
// what opened it goes after it got the focus. In a browser, from a real menu:
// e2e/dialog-focus.spec.ts.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, expect, it } from 'vitest';
import { Button } from '@assurance-forge/datum-react';
import { Dialog } from './Dialog';
import { PANEL_OF } from './returnFocus';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let host: HTMLElement;
let root: Root;

/** An element with its attributes, and what it holds. */
function made(tag: string, attributes: Record<string, string>, ...held: (Element | string)[]): HTMLElement {
  const element = document.createElement(tag);
  for (const [name, value] of Object.entries(attributes)) element.setAttribute(name, value);
  element.append(...held);
  return element;
}
const button = (id: string, words: string) => made('button', { id }, words);

/** The page: the diagram, a panel with a bar of two buttons and a list, and where the dialogs are drawn. */
beforeEach(() => {
  document.body.replaceChildren(
    made(
      'main',
      {},
      made(
        'div',
        { class: 'datum-workspace' },
        made('section', {}, button('first', 'Zoom in'), made('div', { class: 'af-canvas-host', tabindex: '0' })),
        made(
          'section',
          { id: 'panel' },
          made('div', { id: 'bar' }, button('opener', 'Accept'), button('beside', 'More')),
          made('ul', { role: 'tree' }, made('li', { id: 'above', tabindex: '-1' }, 'Above'), made('li', { id: 'chosen', tabindex: '0' }, 'Chosen')),
        ),
      ),
      made('div', { id: 'host' }),
    ),
  );
  host = at('host');
  root = createRoot(host);
  // What an earlier test left as the last place with the focus.
  at('first').focus();
});

afterEach(() => {
  act(() => root.unmount());
  document.body.replaceChildren();
});

const at = (id: string) => document.getElementById(id)!;
const canvas = () => document.querySelector<HTMLElement>('.af-canvas-host')!;
const focused = () => document.activeElement;

/** Draws the dialogs named, each with a button of its name; none is every one closed. Each is made anew, as the application's are. */
function shown(...names: string[]) {
  act(() =>
    root.render(
      names.map((name) => (
        <Dialog key={name} title={name} open onOpenChange={() => undefined} actions={() => <Button id={name}>{name}</Button>} />
      )),
    ),
  );
}

/** The frames after which a dialog that went has given the focus back, and one more for a place that then went. */
async function framesLater() {
  for (let frame = 0; frame < 5; frame += 1) await act(() => new Promise<void>((done) => requestAnimationFrame(() => done())));
}

/** The focus on nothing, as a menu or a file picker that went leaves it. */
function lost() {
  (document.activeElement as HTMLElement | null)?.blur();
  expect(focused()).toBe(document.body);
}

it('gives the focus back to what opened it', async () => {
  at('opener').focus();
  shown('Accept P1');
  expect(focused()).not.toBe(at('opener'));
  shown();
  await framesLater();
  expect(focused()).toBe(at('opener'));
});

it('gives it to what had it before a menu, whose item opened it and has gone', async () => {
  at('chosen').focus();
  const menu = made('div', { class: 'datum-popover' }, button('item', 'Rename'));
  document.body.append(menu);
  at('item').focus();
  shown('Rename');
  menu.remove();
  shown();
  await framesLater();
  expect(focused()).toBe(at('chosen'));
});

it('gives it to what was pressed, where the press gave the focus to what holds it, as in Safari', async () => {
  at('panel').tabIndex = 0;
  at('opener').dispatchEvent(new PointerEvent('pointerdown', { bubbles: true }));
  at('panel').focus();
  shown('Accept P1');
  shown();
  await framesLater();
  expect(focused()).toBe(at('opener'));
});

it('gives it to what has it as a menu is asked for by key, not to what was pressed and took none', async () => {
  at('chosen').focus();
  // A row's open and close mark: pressed, it leaves the focus where it is.
  at('above').dispatchEvent(new PointerEvent('pointerdown', { bubbles: true }));
  at('chosen').dispatchEvent(new KeyboardEvent('keydown', { key: 'F10', shiftKey: true, bubbles: true }));
  const menu = made('div', { class: 'datum-popover' }, button('item', 'Rename'));
  document.body.append(menu);
  at('item').focus();
  shown('Rename');
  menu.remove();
  shown();
  await framesLater();
  expect(focused()).toBe(at('chosen'));
});

it('what opened it gone, stays in what is left round it: its bar, else its panel’s Tab stop', async () => {
  at('opener').focus();
  shown('Accept P1');
  at('opener').remove();
  shown();
  await framesLater();
  expect(focused()).toBe(at('beside'));

  shown('Accept P2');
  at('bar').remove();
  shown();
  await framesLater();
  expect(focused()).toBe(at('chosen'));
});

it('of what is left round it, the row chosen comes before the first Tab stop', async () => {
  at('opener').focus();
  shown('Accept P1');
  at('bar').replaceWith(button('filter', 'View'));
  at('chosen').setAttribute('role', 'treeitem');
  at('chosen').setAttribute('aria-selected', 'true');
  shown();
  await framesLater();
  expect(focused()).toBe(at('chosen'));
});

it('its panel gone, goes to the contract table that covers the diagram, not to the diagram under it (#1256)', async () => {
  at('opener').focus();
  shown('Accept P1');
  canvas().parentElement!.append(made('div', { inert: '' }, canvas()), made('div', { class: 'af-contract-table' }, button('row', 'G2')));
  at('panel').remove();
  shown();
  await framesLater();
  expect(focused()).toBe(at('row'));
});

/** A panel's content, named as the application draws it. */
const panelOf = (panel: string, ...held: Element[]) => made('div', { [PANEL_OF]: panel }, ...held);

/** A dock of two tabs, the Glossary shown, its Add term the opener. */
function glossaryInTabs() {
  const tab = (id: string, at: string) => made('button', { id: `d-tab-${id}`, role: 'tab', tabindex: at }, id);
  const bar = made('div', {}, tab('problems', '-1'), tab('glossary', '0'));
  document.querySelector('.datum-workspace')!.setAttribute('data-tier', 'narrow');
  const holder = made('div', { role: 'tabpanel', id: 'holder', tabindex: '0', 'aria-labelledby': 'd-tab-glossary' }, panelOf('glossary', button('filter', 'Terms'), button('add', 'Add term')));
  at('panel').replaceWith(made('div', { class: 'datum-workspace-dock' }, made('div', { class: 'datum-workspace-tabs' }, bar, holder)));
}

/** The dock's element showing Problems, where it showed the Glossary. */
function replaced() {
  at('holder').replaceChildren(panelOf('problems', button('errors', 'Errors 0')));
  at('holder').setAttribute('aria-labelledby', 'd-tab-problems');
}

/** The window made wider: the dock's element shows another panel, and the Glossary is drawn where `elsewhere` is, if it is. */
function widened(...elsewhere: Element[]) {
  replaced();
  document.querySelector('.datum-workspace')!.setAttribute('data-tier', 'wide');
  document.querySelector('.datum-workspace')!.append(...elsewhere);
}

it('its panel moved to another dock, gives it to the same control there, and never to the panel drawn in its place', async () => {
  glossaryInTabs();
  at('add').focus();
  shown('Add a term');
  widened(panelOf('glossary', button('filter-anew', 'Terms'), button('add-anew', 'Add term')));
  shown();
  await framesLater();
  expect(focused()).toBe(at('add-anew'));
});

it('its panel moved, gives it to the panel’s Tab stop where the control is called otherwise now, or was one of two', async () => {
  for (const names of [['Add term', 'Add a term'], ['Terms', 'Terms']]) {
    glossaryInTabs();
    at('add').textContent = names[0]!;
    at('add').focus();
    shown('Add a term');
    widened(panelOf('glossary', button('first-anew', 'View'), button('add-anew', names[1]!)));
    shown();
    await framesLater();
    expect(focused(), names.join()).toBe(at('first-anew'));
    document.querySelector('.datum-workspace-dock')!.replaceWith(made('section', { id: 'panel' }));
    document.querySelector(`[${PANEL_OF}]`)!.remove();
  }
});

it('its panel not shown any more, gives it to the panel’s tab', async () => {
  glossaryInTabs();
  at('add').focus();
  shown('Add a term');
  widened();
  shown();
  await framesLater();
  expect(focused()).toBe(at('d-tab-glossary'));
});

it('its panel replaced by the application, gives it to the tab of the one shown now', async () => {
  glossaryInTabs();
  at('add').focus();
  shown('Ask an agent');
  shown();
  await framesLater();
  expect(focused()).toBe(at('add'));
  replaced();
  await framesLater();
  expect(focused()).toBe(at('d-tab-problems'));
});

it('opened with a panel’s tab focused, which has gone, gives it to that panel and not to another’s tab', async () => {
  glossaryInTabs();
  at('d-tab-glossary').focus();
  shown('Unsaved changes');
  at('d-tab-glossary').remove();
  widened(panelOf('glossary', button('filter-anew', 'Terms')));
  shown();
  await framesLater();
  expect(focused()).toBe(at('filter-anew'));
});

it.each([
  ['pressed, the dock’s element given the focus, as in Safari', true, 'add-anew'],
  ['the dock’s element with the focus itself', false, 'filter-anew'],
])('its panel moved, %s: not left on what shows another panel', async (_, press, place) => {
  glossaryInTabs();
  if (press) at('add').dispatchEvent(new PointerEvent('pointerdown', { bubbles: true }));
  at('holder').focus();
  shown('Add a term');
  widened(panelOf('glossary', button('filter-anew', 'Terms'), button('add-anew', 'Add term')));
  shown();
  await framesLater();
  expect(focused()).toBe(at(place));
});

it('pressed in a dialog, where the press gave the focus to the dialog, as in Safari, gives it to what was pressed', async () => {
  at('opener').focus();
  shown('File finding');
  at('File finding').dispatchEvent(new PointerEvent('pointerdown', { bubbles: true }));
  document.querySelector<HTMLElement>('[role="dialog"]')!.focus();
  shown('File finding', 'Your name');
  shown('File finding');
  await framesLater();
  expect(focused()).toBe(at('File finding'));
});

it('its panel gone too, gives it to the diagram, and with no diagram to the page’s first button', async () => {
  at('opener').focus();
  shown('Accept P1');
  at('panel').remove();
  shown();
  await framesLater();
  expect(focused()).toBe(canvas());

  shown('Accept P2');
  document.querySelector('.datum-workspace')!.remove();
  // The case closed: the welcome page is drawn in its place.
  host.before(made('div', {}, button('welcome', 'Open a file…')));
  shown();
  await framesLater();
  expect(focused()).toBe(at('welcome'));
});

it('what opened it going once it has the focus again, moves it on', async () => {
  at('opener').focus();
  shown('Accept P1');
  shown();
  await framesLater();
  expect(focused()).toBe(at('opener'));
  // The review read again, its proposal accepted.
  at('opener').remove();
  lost();
  await framesLater();
  expect(focused()).toBe(at('beside'));
});

it('leaves the focus where the person, or the page, has put it since', async () => {
  at('opener').focus();
  shown('Accept P1');
  shown();
  await framesLater();
  at('chosen').focus();
  at('opener').remove();
  at('chosen').remove();
  lost();
  await framesLater();
  expect(focused()).toBe(document.body);
});

it('one after another, as Choose another file… asks: the second goes back to what opened the first', async () => {
  at('opener').focus();
  shown('One file');
  shown();
  // The file picker, and no focus as the second opens.
  lost();
  shown('Another file');
  shown();
  await framesLater();
  expect(focused()).toBe(at('opener'));
});

it('one over another: the second gives it back to the first, and the first to what opened it', async () => {
  at('opener').focus();
  shown('Accept P1');
  at('Accept P1').focus();
  shown('Accept P1', 'Your name');
  at('Your name').focus();
  shown('Accept P1');
  await framesLater();
  expect(focused()).toBe(at('Accept P1'));
  shown();
  await framesLater();
  expect(focused()).toBe(at('opener'));
});
