// @vitest-environment happy-dom
//
// The stand-in for an unavailable menu item that says why when it is chosen
// (UT5 of docs/roadmap/ui-text.md), in DATUM's menu in a document: what a
// pointer, a keyboard and a screen reader meet. The browser checks are in
// e2e/menu-reasons.spec.ts.

import { act, type ReactNode } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { Menu, MenuSection } from '@assurance-forge/datum-react';
import { HelpTip } from './HelpTip';
import { MenuItem } from './MenuItem';
import { placeBeside, TIP_DELAY } from './tip';
import { Button } from './Unavailable';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let host: HTMLElement;
let root: Root;

beforeEach(() => {
  vi.useFakeTimers();
  host = document.createElement('div');
  document.body.append(host);
  root = createRoot(host);
});

afterEach(() => {
  act(() => root.unmount());
  host.remove();
  vi.useRealTimers();
});

function render(node: ReactNode) {
  act(() => root.render(node));
}

function wait(ms: number) {
  act(() => void vi.advanceTimersByTime(ms));
}

function key(target: Element, name: string) {
  const event = new KeyboardEvent('keydown', { key: name, bubbles: true, cancelable: true });
  act(() => void target.dispatchEvent(event));
  return event;
}

/** A pointer that hovers coming onto `target`, or leaving it. */
function pointer(target: Element, onto: boolean) {
  act(() => void target.dispatchEvent(new PointerEvent(onto ? 'pointerenter' : 'pointerleave', { pointerType: 'mouse' })));
}

function press(target: Element) {
  act(() => void target.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true, pointerType: 'mouse' })));
}

const NOT_EMPTY = 'Not empty';
const PREVIEWING = 'Not while previewing a proposal';

function menu(onAction = vi.fn(), extra: ReactNode = null) {
  render(
    <>
      <Menu label="Module" trigger={<Button>Module</Button>} onAction={onAction}>
        <MenuItem id="rename">Rename Module…</MenuItem>
        <MenuItem id="export" unavailable reason={PREVIEWING}>
          Export
        </MenuItem>
        <MenuItem id="remove" danger unavailable reason={NOT_EMPTY}>
          Remove Module
        </MenuItem>
      </Menu>
      {extra}
    </>,
  );
  const trigger = [...document.querySelectorAll('button')].find((button) => button.textContent === 'Module')!;
  act(() => trigger.click());
  wait(0);
  return onAction;
}

const item = (name: string) => [...document.querySelectorAll<HTMLElement>('[role="menuitem"]')].find((each) => each.textContent?.includes(name))!;
/** The reason beside an item: the element its description names. */
const reasonOf = (element: Element) => document.getElementById(element.getAttribute('aria-describedby')!.split(' ').at(-1)!)!;
const shown = (element: Element) => {
  const tip = reasonOf(element);
  return !tip.hidden && tip.style.visibility === 'visible';
};
/** What a screen reader is told politely in the menu. */
const said = () =>
  [...document.querySelectorAll('[data-testid="menu-reason-said"]')]
    .map((region) => region.textContent)
    .filter(Boolean)
    .join(' | ');
const description = (element: Element) =>
  (element.getAttribute('aria-describedby') ?? '')
    .split(' ')
    .map((id) => document.getElementById(id)?.textContent)
    .join(' ')
    .trim();

describe('an unavailable menu item with a reason (UT5)', () => {
  it('is in the menu, announced as unavailable, its reason its description and no line under its name', () => {
    menu();
    const remove = item('Remove Module');
    expect(remove).toBeTruthy();
    expect(remove.getAttribute('aria-disabled')).toBe('true');
    expect(description(remove)).toBe(NOT_EMPTY);
    // Not part of its name: the label is the item's name alone.
    expect(remove.textContent).toBe('Remove Module');
    expect(document.querySelector('.datum-menu-item-note')).toBeNull();
    expect(shown(remove)).toBe(false);
    expect(said()).toBe('');
    // An available item has no reason.
    expect(item('Rename Module').getAttribute('aria-describedby')).toBeNull();
  });

  it('chosen with a click, says why beside it, keeps the menu open, does nothing, and is announced', () => {
    const chosen = menu();
    const remove = item('Remove Module');
    press(remove);
    act(() => remove.click());
    wait(20);
    expect(chosen).not.toHaveBeenCalled();
    expect(remove.isConnected).toBe(true);
    expect(shown(remove)).toBe(true);
    expect(reasonOf(remove).textContent).toBe(NOT_EMPTY);
    // The bubble is not read twice: the live region says it.
    expect(reasonOf(remove).getAttribute('aria-hidden')).toBe('true');
    expect(said()).toBe(NOT_EMPTY);
  });

  it('chosen with Enter or Space, says why; Escape closes the reason first and the menu stays open', () => {
    menu();
    const remove = item('Remove Module');
    act(() => remove.focus());
    key(remove, 'Enter');
    wait(20);
    expect(shown(remove)).toBe(true);
    expect(said()).toBe(NOT_EMPTY);
    const heard = vi.fn();
    const list = remove.closest('[role="menu"]')!;
    list.addEventListener('keydown', heard);
    const escape = key(remove, 'Escape');
    list.removeEventListener('keydown', heard);
    expect(escape.defaultPrevented).toBe(true);
    expect(heard).not.toHaveBeenCalled();
    expect(shown(remove)).toBe(false);
    expect(said()).toBe('');
    expect(remove.isConnected).toBe(true);
    key(remove, ' ');
    wait(20);
    expect(shown(remove)).toBe(true);
    expect(said()).toBe(NOT_EMPTY);
  });

  it('shows on hover after the tooltip delay, and not at once', () => {
    menu();
    const remove = item('Remove Module');
    pointer(remove, true);
    expect(shown(remove)).toBe(false);
    wait(TIP_DELAY);
    expect(shown(remove)).toBe(true);
    // Hovered, not chosen: nothing is announced.
    expect(said()).toBe('');
    // Escape closes it and is let through to the menu, to close it as well.
    const heard = vi.fn();
    const list = remove.closest('[role="menu"]')!;
    list.addEventListener('keydown', heard);
    key(remove, 'Escape');
    list.removeEventListener('keydown', heard);
    expect(heard).toHaveBeenCalled();
    wait(0);
    expect(document.querySelector('[data-testid="menu-reason"]:not([hidden])')).toBeNull();
  });

  it('closes as the focus moves to another item, and on a press elsewhere', () => {
    menu();
    const remove = item('Remove Module');
    const exporting = item('Export');
    act(() => remove.focus());
    key(remove, 'Enter');
    wait(20);
    expect(shown(remove)).toBe(true);
    act(() => exporting.focus());
    expect(shown(remove)).toBe(false);
    key(exporting, 'Enter');
    wait(20);
    expect(shown(exporting)).toBe(true);
    press(document.body);
    expect(shown(exporting)).toBe(false);
  });

  it('is one reason open at a time, a toggletip’s included', async () => {
    menu(vi.fn(), <HelpTip label="About Undeveloped" text="Support is still to come." />);
    const remove = item('Remove Module');
    const exporting = item('Export');
    act(() => remove.click());
    wait(20);
    expect(shown(remove)).toBe(true);
    act(() => exporting.click());
    wait(20);
    expect(shown(exporting)).toBe(true);
    expect(shown(remove)).toBe(false);
    expect(said()).toBe(PREVIEWING);
    // A toggletip opened closes the reason.
    const help = [...document.querySelectorAll('button')].find((button) => button.getAttribute('aria-label') === 'About Undeveloped')!;
    await act(async () => help.click());
    expect(help.getAttribute('aria-expanded')).toBe('true');
    expect(shown(exporting)).toBe(false);
    // And a reason chosen closes the toggletip.
    act(() => exporting.click());
    wait(20);
    expect(shown(exporting)).toBe(true);
    expect(help.getAttribute('aria-expanded')).toBe('false');
  });

  it('says why as a choice of a section, as a line’s Multiplicity offers them, and chooses nothing', () => {
    const chosen = vi.fn();
    render(
      <Menu label="Multiplicity" trigger={<Button>Multiplicity</Button>} onAction={chosen}>
        <MenuSection label="Multiplicity" selection="single" selected={['none']}>
          <MenuItem id="none">None</MenuItem>
          <MenuItem id="many" unavailable reason="Under several parents">
            Many (solid ball)
          </MenuItem>
        </MenuSection>
      </Menu>,
    );
    const trigger = [...document.querySelectorAll('button')].find((button) => button.textContent === 'Multiplicity')!;
    act(() => trigger.click());
    wait(0);
    const many = [...document.querySelectorAll<HTMLElement>('[role="menuitemradio"]')].find((each) => each.textContent?.includes('Many'))!;
    expect(many.getAttribute('aria-disabled')).toBe('true');
    expect(description(many)).toBe('Under several parents');
    act(() => many.click());
    wait(20);
    expect(chosen).not.toHaveBeenCalled();
    expect(shown(many)).toBe(true);
    expect(said()).toBe('Under several parents');
    expect(many.getAttribute('aria-checked')).toBe('false');
  });

  it('is an available item as DATUM draws it, chosen as one', () => {
    const chosen = menu();
    const rename = item('Rename Module');
    expect(rename.getAttribute('aria-disabled')).toBeNull();
    act(() => rename.click());
    wait(0);
    expect(chosen).toHaveBeenCalledWith('rename', expect.anything());
  });
});

describe('placeBeside, where a menu item’s reason goes', () => {
  const room = { width: 1000, height: 800 };
  const size = { width: 150, height: 30 };
  const item = { x: 100, y: 200, width: 200, height: 28 };
  const menu = { x: 100, y: 150, width: 200, height: 160 };

  it('goes past the menu’s end edge, level with the item', () => {
    expect(placeBeside(item, menu, size, room)).toEqual({ x: 304, y: 200 });
  });

  it('goes before the menu where it does not fit after', () => {
    const right = { ...menu, x: 700 };
    expect(placeBeside({ ...item, x: 700 }, right, size, room)).toEqual({ x: 546, y: 200 });
  });

  it('goes below the whole menu, or above it, where it fits beside neither: never over the other items', () => {
    const narrow = { width: 360, height: 800 };
    const wide = { ...menu, x: 20, width: 300 };
    expect(placeBeside({ ...item, x: 20 }, wide, size, narrow)).toEqual({ x: 20, y: 314 });
    const low = { ...wide, y: 600, height: 180 };
    expect(placeBeside({ ...item, x: 20, y: 700 }, low, size, narrow)).toEqual({ x: 20, y: 566 });
  });

  it('stays in the window', () => {
    expect(placeBeside({ ...item, y: 790 }, { ...menu, height: 650 }, size, room).y).toBe(762);
  });
});
