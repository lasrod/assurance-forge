// @vitest-environment happy-dom
//
// The toggletip and the popup at a control (UT2, UT3 of
// docs/roadmap/ui-text.md), DATUM's under the interface's names, and the
// stand-in for an unavailable control's reason (UT4), in a document: what a
// keyboard, a pointer and a screen reader meet. The browser checks are
// e2e/ui-patterns.spec.ts.

import { act, createRef, useState, type ReactNode } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { TOGGLETIP_DELAY } from '@assurance-forge/datum-react';
import { Consequence } from './Consequence';
import { Dialog } from './Dialog';
import { HelpTip } from './HelpTip';
import { placeBelow, TIP_CLOSE_DELAY, TIP_DELAY } from './tip';
import { Button, Checkbox } from './Unavailable';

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

const byName = (name: string) => [...document.querySelectorAll('button')].find((button) => button.getAttribute('aria-label') === name)!;
/** What a screen reader is told politely: the live region the button controls. */
const live = (button: Element) => document.getElementById(button.getAttribute('aria-controls')!)!;
/** The text in it, without the caret drawn beside it. */
const text = (button: Element) => live(button).querySelector('p');

function key(target: Element, name: string) {
  const event = new KeyboardEvent('keydown', { key: name, bubbles: true, cancelable: true });
  act(() => void target.dispatchEvent(event));
  return event;
}

/** A pointer that hovers coming onto `target`, or leaving it for `other`, as React and the page hear it. */
function pointer(target: Element, onto: boolean, other: Element = document.body) {
  const init = { pointerType: 'mouse', relatedTarget: other };
  act(() => {
    target.dispatchEvent(new PointerEvent(onto ? 'pointerover' : 'pointerout', { ...init, bubbles: true }));
    target.dispatchEvent(new PointerEvent(onto ? 'pointerenter' : 'pointerleave', init));
  });
}

function press(target: Element) {
  act(() => void target.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true, pointerType: 'mouse' })));
}

function wait(ms: number) {
  act(() => void vi.advanceTimersByTime(ms));
}

describe('HelpTip, the toggletip (UT2)', () => {
  it('is a button named for what it is about, its live region in the page and empty until it opens', () => {
    render(<HelpTip label="About Undeveloped" text="Marks a Goal whose support is still to come." />);
    const button = byName('About Undeveloped');
    expect(button.tagName).toBe('BUTTON');
    expect(button.getAttribute('type')).toBe('button');
    expect(button.getAttribute('aria-expanded')).toBe('false');
    expect(live(button).getAttribute('role')).toBe('status');
    expect(live(button).textContent).toBe('');
  });

  it('opens and closes on a click, as Enter and Space give one, and the focus stays on the button', () => {
    render(<HelpTip label="About Undeveloped" text="Marks a Goal whose support is still to come." />);
    const button = byName('About Undeveloped');
    act(() => button.focus());
    act(() => button.click());
    // Said by the screen reader without the focus moving: its text is put in the live region.
    expect(live(button).textContent).toBe('Marks a Goal whose support is still to come.');
    expect(button.getAttribute('aria-expanded')).toBe('true');
    expect(document.activeElement).toBe(button);
    act(() => button.click());
    expect(live(button).textContent).toBe('');
    expect(document.activeElement).toBe(button);
  });

  it('does not open on keyboard focus alone', () => {
    render(<HelpTip label="About Undeveloped" text="Marks a Goal whose support is still to come." />);
    const button = byName('About Undeveloped');
    act(() => button.focus());
    wait(10 * TOGGLETIP_DELAY);
    expect(live(button).textContent).toBe('');
  });

  it('closes on Escape, which does nothing else, and the focus stays on the button', () => {
    const elsewhere = vi.fn();
    document.addEventListener('keydown', elsewhere);
    render(<HelpTip label="About Undeveloped" text="Marks a Goal whose support is still to come." />);
    const button = byName('About Undeveloped');
    act(() => button.focus());
    act(() => button.click());
    const event = key(button, 'Escape');
    expect(live(button).textContent).toBe('');
    expect(document.activeElement).toBe(button);
    // A dialog it is in does not hear it.
    expect(event.defaultPrevented).toBe(true);
    expect(elsewhere).not.toHaveBeenCalled();
    document.removeEventListener('keydown', elsewhere);
  });

  it('closes on a press outside it, and not on a press on its text', () => {
    render(<HelpTip label="About Undeveloped" text="Marks a Goal whose support is still to come." />);
    const button = byName('About Undeveloped');
    act(() => button.click());
    press(text(button)!);
    expect(live(button).textContent).not.toBe('');
    press(document.body);
    expect(live(button).textContent).toBe('');
  });

  it('opens on hover after its delay, and stays while the pointer is on it or its text', () => {
    render(<HelpTip label="About Undeveloped" text="Marks a Goal whose support is still to come." />);
    const button = byName('About Undeveloped');
    pointer(button, true);
    wait(TOGGLETIP_DELAY - 1);
    expect(live(button).textContent).toBe('');
    wait(1);
    expect(live(button).textContent).toBe('Marks a Goal whose support is still to come.');
    // Onto its text: it stays (WCAG 1.4.13, hoverable), however long.
    pointer(button, false, live(button));
    pointer(live(button), true, button);
    wait(60_000);
    expect(live(button).textContent).not.toBe('');
    // Off both: it closes once the pointer has not come back.
    pointer(live(button), false);
    wait(1000);
    expect(live(button).textContent).toBe('');
  });

  it('is open one at a time', () => {
    render(
      <>
        <HelpTip label="About Undeveloped" text="One." />
        <HelpTip label="About Public" text="Two." />
      </>,
    );
    const first = byName('About Undeveloped');
    const second = byName('About Public');
    act(() => first.click());
    expect(live(first).textContent).toBe('One.');
    act(() => second.click());
    expect(live(first).textContent).toBe('');
    expect(live(second).textContent).toBe('Two.');
  });

  it('draws a warning sign for a state that needs attention, its text led by the lead given', () => {
    render(<HelpTip label="Warning about Undeveloped" text="It has support, so the mark is out of date." tone="warning" warningLead="注意：" />);
    const button = byName('Warning about Undeveloped');
    expect(button.dataset.variant).toBe('warning');
    act(() => button.click());
    expect(text(button)!.querySelector('strong')!.textContent).toBe('注意：');
    expect(text(button)!.textContent).toBe('注意：\u2060It has support, so the mark is out of date.');
  });

  it('marks its text’s language where it is not the interface’s', () => {
    render(<HelpTip label="About the candidates" text="Candidate finding only." lang="en" />);
    const button = byName('About the candidates');
    act(() => button.click());
    expect(text(button)!.querySelector('[lang="en"]')!.textContent).toBe('Candidate finding only.');
  });

  it('is left out of the Tab order when it is not tabbable, as in a row not chosen, and opens all the same (U8)', () => {
    render(<HelpTip label="About AF-GSN-023" text="GSN 1:4.7.3" tabbable={false} />);
    const button = byName('About AF-GSN-023');
    expect(button.tabIndex).toBe(-1);
    act(() => button.click());
    expect(button.getAttribute('aria-expanded')).toBe('true');
    expect(text(button)!.textContent).toBe('GSN 1:4.7.3');
    render(<HelpTip label="About AF-GSN-023" text="GSN 1:4.7.3" tabbable />);
    expect(byName('About AF-GSN-023').tabIndex).toBe(0);
  });
});

describe('unavailable with a reason (UT4)', () => {
  const description = (control: Element) =>
    (control.getAttribute('aria-describedby') ?? '')
      .split(' ')
      .map((id) => document.getElementById(id)?.textContent)
      .join(' ');
  const shown = (control: Element) => {
    const tip = document.getElementById(control.getAttribute('aria-describedby')!.split(' ').at(-1)!)!;
    // Placed by its control: hidden until it is.
    return !tip.hidden && tip.style.visibility === 'visible';
  };

  it('keeps a checkbox in the Tab order, announced as unavailable, its reason its description', () => {
    const changed = vi.fn();
    render(<Checkbox label="Undeveloped" checked={false} unavailable reason="A supported Goal is not undeveloped." onChange={changed} />);
    const box = document.querySelector('input')!;
    expect(box.disabled).toBe(false);
    expect(box.tabIndex).toBe(0);
    expect(box.getAttribute('aria-disabled')).toBe('true');
    expect(description(box)).toBe('A supported Goal is not undeveloped.');
    act(() => box.focus());
    expect(document.activeElement).toBe(box);
  });

  it('shows the reason on focus, on a click, which changes nothing, and on hover', () => {
    const changed = vi.fn();
    render(<Checkbox label="Undeveloped" checked={false} unavailable reason="A supported Goal is not undeveloped." onChange={changed} />);
    const box = document.querySelector('input')!;
    expect(shown(box)).toBe(false);
    act(() => box.focus());
    expect(shown(box)).toBe(true);
    act(() => box.blur());
    expect(shown(box)).toBe(false);
    act(() => box.click());
    expect(box.checked).toBe(false);
    expect(changed).not.toHaveBeenCalled();
    expect(shown(box)).toBe(true);
    key(box, 'Escape');
    expect(shown(box)).toBe(false);
    pointer(box.closest('label')!, true);
    wait(TIP_DELAY);
    expect(shown(box)).toBe(true);
  });

  it('keeps a button in the Tab order, its reason its description, and a click does nothing but show it', () => {
    const clicked = vi.fn();
    render(
      <Button unavailable reason="Not while a proposal is previewed." aria-describedby="other" onClick={clicked}>
        File finding…
      </Button>,
    );
    const button = document.querySelector('button')!;
    expect(button.disabled).toBe(false);
    expect(button.getAttribute('aria-disabled')).toBe('true');
    expect(button.getAttribute('aria-describedby')!.split(' ')[0]).toBe('other');
    expect(description(button).trim()).toBe('Not while a proposal is previewed.');
    act(() => button.click());
    expect(clicked).not.toHaveBeenCalled();
    expect(shown(button)).toBe(true);
    press(document.body);
    expect(shown(button)).toBe(false);
  });

  it('stays the same control, with the focus, as it becomes unavailable and available again', () => {
    const view = (unavailable: boolean) => (
      <>
        <Checkbox label="Undeveloped" checked={false} unavailable={unavailable} reason="A supported Goal is not undeveloped." onChange={() => undefined} />
        <Button unavailable={unavailable} reason="Not while a proposal is previewed.">
          File finding…
        </Button>
      </>
    );
    render(view(false));
    const box = document.querySelector('input')!;
    const button = document.querySelector('button')!;
    act(() => box.focus());
    render(view(true));
    expect(document.querySelector('input')).toBe(box);
    expect(document.activeElement).toBe(box);
    expect(box.getAttribute('aria-disabled')).toBe('true');
    act(() => button.focus());
    render(view(false));
    expect(document.querySelector('button')).toBe(button);
    expect(document.activeElement).toBe(button);
    expect(box.hasAttribute('aria-disabled')).toBe(false);
    expect(box.hasAttribute('aria-describedby')).toBe(false);
  });

  it('stays open while the pointer moves from the label to the reason and back', () => {
    render(<Checkbox label="Undeveloped" checked={false} unavailable reason="A supported Goal is not undeveloped." onChange={() => undefined} />);
    const box = document.querySelector('input')!;
    const label = box.closest('label')!;
    pointer(label, true);
    wait(TIP_DELAY);
    const tip = document.getElementById(box.getAttribute('aria-describedby')!)!;
    pointer(label, false, tip);
    pointer(tip, true, label);
    pointer(tip, false, label);
    pointer(label, true, tip);
    wait(10 * TIP_CLOSE_DELAY);
    expect(shown(box)).toBe(true);
    pointer(label, false);
    wait(TIP_CLOSE_DELAY);
    expect(shown(box)).toBe(false);
  });

  it('keeps the caller’s own handlers', () => {
    const captured = vi.fn();
    render(
      <Button unavailable reason="Not while a proposal is previewed." onClickCapture={captured}>
        File finding…
      </Button>,
    );
    act(() => document.querySelector('button')!.click());
    expect(captured).toHaveBeenCalledOnce();
  });

  it('is DATUM’s own control where it is available', () => {
    const clicked = vi.fn();
    render(
      <>
        <Button reason="Unused." onClick={clicked}>
          File finding…
        </Button>
        <Checkbox label="Undeveloped" defaultChecked={false} />
      </>,
    );
    const button = document.querySelector('button')!;
    act(() => button.click());
    expect(clicked).toHaveBeenCalledOnce();
    expect(button.hasAttribute('aria-disabled')).toBe(false);
    expect(button.hasAttribute('aria-describedby')).toBe(false);
    const box = document.querySelector('input')!;
    act(() => box.click());
    expect(box.checked).toBe(true);
  });

  it('is one open at a time with a toggletip beside it, whichever is pressed', () => {
    render(
      <>
        <HelpTip label="About Undeveloped" text="One." />
        <Checkbox label="Undeveloped" checked={false} unavailable reason="Two." onChange={() => undefined} />
      </>,
    );
    const help = byName('About Undeveloped');
    const box = document.querySelector('input')!;
    act(() => help.click());
    press(box);
    act(() => box.click());
    expect(live(help).textContent).toBe('');
    expect(shown(box)).toBe(true);
    press(help);
    act(() => help.click());
    expect(live(help).textContent).toBe('One.');
    expect(shown(box)).toBe(false);
  });

  it('is one open at a time with a toggletip beside it, opened with no press: by the keyboard or on hover', async () => {
    render(
      <>
        <HelpTip label="About Undeveloped" text="One." />
        <Checkbox label="Undeveloped" checked={false} unavailable reason="Two." onChange={() => undefined} />
      </>,
    );
    const help = byName('About Undeveloped');
    const box = document.querySelector('input')!;
    // The toggletip open, the reason opens on hover: the toggletip closes.
    act(() => help.click());
    pointer(box.closest('label')!, true);
    wait(TIP_DELAY);
    expect(shown(box)).toBe(true);
    expect(live(help).textContent).toBe('');
    // The reason open, the toggletip opens from the keyboard: the reason closes.
    await act(async () => help.click());
    expect(live(help).textContent).toBe('One.');
    expect(shown(box)).toBe(false);
  });
});

describe('a toggletip beside a dialog’s title or a checkbox’s label (UT2)', () => {
  const TITLE = 'Add a module reference under G2';
  const dialog = (titleTip?: ReactNode) => (
    <Dialog title={TITLE} titleTip={titleTip} open onOpenChange={() => undefined} actions={() => null}>
      <p>Its body.</p>
    </Dialog>
  );
  const named = () => {
    const shown = document.querySelector('[role="dialog"]')!;
    return document.getElementById(shown.getAttribute('aria-labelledby')!)!;
  };

  it('is drawn first in the dialog’s body, not in its title, so the dialog’s name is the title’s alone', () => {
    render(dialog(<HelpTip label="About module references" text="It stands for another module’s whole argument." />));
    const tip = byName('About module references');
    expect(named().textContent).toBe(TITLE);
    expect(named().contains(tip)).toBe(false);
    expect(document.querySelector('.datum-dialog-body')!.firstElementChild!.contains(tip)).toBe(true);
    expect(document.querySelector('.af-dialog-titled')).not.toBeNull();
  });

  it('leaves DATUM’s dialog as it is without one', () => {
    render(dialog());
    expect(named().textContent).toBe(TITLE);
    expect(document.querySelector('.af-dialog-titled')).toBeNull();
    expect(document.querySelector('.af-dialog-title-tip')).toBeNull();
  });

  it('is beside a checkbox’s label, not in it, so the checkbox’s name is the label’s alone', () => {
    render(<Checkbox label="Public" toggletip={<HelpTip label="About Public" text="Other modules can cite it." />} />);
    const tip = byName('About Public');
    expect(document.querySelector('input')!.closest('label')!.textContent).toBe('Public');
    expect(document.querySelector('label')!.contains(tip)).toBe(false);
  });
});

describe('Consequence, the popup at the control (UT3)', () => {
  const SAID = 'G3 marked as undeveloped, in place of its to-be-supported-by-contract mark.';
  function Harness({ onUndo, onDismissed }: { onUndo: () => void; onDismissed: () => void }) {
    const [open, setOpen] = useState(false);
    const anchor = createRef<HTMLInputElement>();
    return (
      <>
        <input ref={anchor} type="checkbox" aria-label="Undeveloped" onChange={() => setOpen(true)} />
        <Consequence
          open={open}
          anchor={anchor}
          action={{ label: 'Undo', onClick: () => (onUndo(), setOpen(false)) }}
          onDismiss={() => (onDismissed(), setOpen(false))}
        >
          {SAID}
        </Consequence>
        <button type="button">Elsewhere</button>
      </>
    );
  }
  /** DATUM's popover, in the page's overlay layer. */
  const popup = () => document.querySelector<HTMLElement>('.datum-consequence')!;
  const isOpen = () => popup().hasAttribute('data-open');
  const said = () => popup().querySelector('[role="status"]')!;
  const undo = () => [...popup().querySelectorAll('button')].find((button) => button.textContent === 'Undo')!;

  function opened() {
    const onUndo = vi.fn();
    const onDismissed = vi.fn();
    render(<Harness onUndo={onUndo} onDismissed={onDismissed} />);
    const box = document.querySelector('input')!;
    act(() => box.focus());
    act(() => box.click());
    return { box, onUndo, onDismissed };
  }

  it('has its live region in the page before its text, and is closed until the action', () => {
    render(<Harness onUndo={vi.fn()} onDismissed={vi.fn()} />);
    expect(said().textContent).toBe('');
    expect(isOpen()).toBe(false);
  });

  it('says what the action did politely, takes no focus, and F6 reaches its Undo', () => {
    const { box } = opened();
    expect(said().textContent).toBe(SAID);
    expect(isOpen()).toBe(true);
    expect(document.activeElement).toBe(box);
    key(box, 'F6');
    expect(document.activeElement).toBe(undo());
    // And back.
    key(undo(), 'F6');
    expect(document.activeElement).toBe(box);
    expect(isOpen()).toBe(true);
  });

  it('never closes on a timer', () => {
    opened();
    wait(10 * 60_000);
    expect(isOpen()).toBe(true);
  });

  it('closes on Escape from its control, which does nothing else, and the focus stays there', () => {
    const elsewhere = vi.fn();
    document.addEventListener('keydown', elsewhere);
    const { box, onDismissed } = opened();
    const event = key(box, 'Escape');
    expect(onDismissed).toHaveBeenCalledOnce();
    expect(event.defaultPrevented).toBe(true);
    expect(elsewhere).not.toHaveBeenCalled();
    expect(isOpen()).toBe(false);
    expect(document.activeElement).toBe(box);
    document.removeEventListener('keydown', elsewhere);
  });

  it('closes on a press elsewhere, not on a press in it', () => {
    const { onDismissed } = opened();
    press(popup().querySelector('.datum-consequence-message')!);
    expect(onDismissed).not.toHaveBeenCalled();
    press([...document.querySelectorAll('button')].find((button) => button.textContent === 'Elsewhere')!);
    expect(onDismissed).toHaveBeenCalledOnce();
    expect(isOpen()).toBe(false);
  });

  it('undoes from its button, and gives the focus back to the control', () => {
    const { box, onUndo } = opened();
    key(box, 'F6');
    act(() => undo().click());
    expect(onUndo).toHaveBeenCalledOnce();
    expect(isOpen()).toBe(false);
    expect(document.activeElement).toBe(box);
  });
});

describe('placeBelow, where a tip or a popup goes', () => {
  const room = { width: 1000, height: 800 };

  it('goes below the control, start-aligned', () => {
    expect(placeBelow({ x: 100, y: 100, width: 20, height: 20 }, { width: 200, height: 40 }, room)).toEqual({ x: 100, y: 124 });
  });

  it('goes above where it does not fit below, and stays in the window', () => {
    expect(placeBelow({ x: 100, y: 760, width: 20, height: 20 }, { width: 200, height: 40 }, room)).toEqual({ x: 100, y: 716 });
    expect(placeBelow({ x: 950, y: 100, width: 20, height: 20 }, { width: 200, height: 40 }, room)).toEqual({ x: 792, y: 124 });
    expect(placeBelow({ x: 2, y: 100, width: 20, height: 20 }, { width: 200, height: 40 }, room).x).toBe(8);
  });
});
