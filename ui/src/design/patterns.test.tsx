// @vitest-environment happy-dom
//
// The toggletip and the popup at a control (UT2, UT3 of
// docs/roadmap/ui-text.md), DATUM's under the interface's names, and an
// unavailable control's reason (UT4), DATUM's, in a document: what a
// keyboard, a pointer and a screen reader meet. The browser checks are
// e2e/ui-patterns.spec.ts.

import { act, createRef, useState, type ReactNode } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { Button, Checkbox, TOGGLETIP_DELAY } from '@assurance-forge/datum-react';
import { Consequence } from './Consequence';
import { Dialog } from './Dialog';
import { HelpTip } from './HelpTip';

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

describe('unavailable with a reason (UT4), DATUM’s Button and Checkbox', () => {
  // How the reason is shown is DATUM's, and tested there; the browser checks
  // are e2e/ui-patterns.spec.ts. Here: what the interface relies on.
  const description = (control: Element) =>
    (control.getAttribute('aria-describedby') ?? '')
      .split(' ')
      .map((id) => document.getElementById(id)?.textContent)
      .join(' ');

  it('keeps a checkbox in the Tab order, announced as unavailable, its reason its description, and a click changes nothing', () => {
    const changed = vi.fn();
    render(<Checkbox label="Undeveloped" checked={false} unavailable reason="A supported Goal is not undeveloped." onChange={changed} />);
    const box = document.querySelector('input')!;
    expect(box.disabled).toBe(false);
    expect(box.tabIndex).toBe(0);
    expect(box.getAttribute('aria-disabled')).toBe('true');
    expect(description(box)).toBe('A supported Goal is not undeveloped.');
    act(() => box.click());
    expect(box.checked).toBe(false);
    expect(changed).not.toHaveBeenCalled();
  });

  it('keeps a button in the Tab order, its reason after its own description, and a click does nothing', () => {
    const clicked = vi.fn();
    render(
      <>
        <span id="other">Other.</span>
        <Button unavailable reason="Not while a proposal is previewed." aria-describedby="other" onClick={clicked}>
          File finding…
        </Button>
      </>,
    );
    const button = document.querySelector('button')!;
    expect(button.disabled).toBe(false);
    expect(button.getAttribute('aria-disabled')).toBe('true');
    expect(button.getAttribute('aria-describedby')!.split(' ')[0]).toBe('other');
    expect(description(button)).toBe('Other. Not while a proposal is previewed.');
    act(() => button.click());
    expect(clicked).not.toHaveBeenCalled();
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

  it('is an ordinary control where it is available', () => {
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

  /** What the dialog is described by: the text of each element its `aria-describedby` names. */
  const described = () =>
    (document.querySelector('[role="dialog"], [role="alertdialog"]')!.getAttribute('aria-describedby') ?? '')
      .split(' ')
      .filter(Boolean)
      .map((id) => document.getElementById(id)!.textContent);

  it('leaves the tip out of the dialog’s description, which is the body’s sentences alone (#1113)', async () => {
    const tip = <HelpTip tone="warning" warningLead="Warning:" label="Warning about the name Claude Code" text="The agent names itself." />;
    const question = (caution: boolean) => (
      <Dialog title={TITLE} titleTip={tip} role="alertdialog" open onOpenChange={() => undefined} actions={() => null}>
        <p>It reads them only in the folders it was allowed.</p>
        {caution && <p>A case from someone else may mislead an agent.</p>}
        <Checkbox label="Include my pattern library" toggletip={<HelpTip label="About the library" text="Its patterns go too." />} />
      </Dialog>
    );
    render(question(false));
    expect(described().join(' ')).toBe('It reads them only in the folders it was allowed.');
    // A paragraph that comes later is said too; the checkbox and the (?)s never are. An alert dialog, tip or
    // none, DATUM describes itself (lasrod/datum-ui#175).
    render(question(true));
    await act(async () => undefined);
    expect(described().join(' ')).toBe('It reads them only in the folders it was allowed. A case from someone else may mislead an agent.');
    render(question(false));
    await act(async () => undefined);
    expect(described().join(' ')).toBe('It reads them only in the folders it was allowed.');
  });

  it('describes an alert dialog by its sentences without a tip too, and by its body when it has none (#1113; DATUM, lasrod/datum-ui#175)', () => {
    const question = (sentence: boolean) => (
      <Dialog title={TITLE} role="alertdialog" open onOpenChange={() => undefined} actions={() => null}>
        {sentence && <p>Claude Code sends what it reads to its own model.</p>}
        <Checkbox label="Include my pattern library" toggletip={<HelpTip label="About the library" text="Its patterns go too." />} />
      </Dialog>
    );
    render(question(true));
    expect(described()).toEqual(['Claude Code sends what it reads to its own model.']);
    act(() => root.unmount());
    root = createRoot(host);
    render(question(false));
    expect(described()).toEqual([document.querySelector('.datum-dialog-body')!.textContent]);
    expect(described()[0]).toContain('Include my pattern library');
  });

  it('describes by a paragraph’s sentences without a (?) inside it, as the recovery question’s warnings have (#1113; DATUM, lasrod/datum-ui#175)', async () => {
    const question = (text: string) => (
      <Dialog title={TITLE} role="alertdialog" open onOpenChange={() => undefined} actions={() => null}>
        <p>Restore your changes?</p>
        <p>
          {text}
          <HelpTip tone="warning" warningLead="Warning:" label="About restoring over a changed file" text="Restoring puts your changes back over it." />
        </p>
      </Dialog>
    );
    render(question('The file has changed since.'));
    // DATUM describes an alert dialog by its paragraphs' words without their controls (lasrod/datum-ui#175).
    await act(async () => undefined);
    expect(described()).toEqual(['Restore your changes? The file has changed since.']);
    // Its words change: so does what it is described by.
    render(question('The file has changed on disk since.'));
    await act(async () => undefined);
    expect(described()).toEqual(['Restore your changes? The file has changed on disk since.']);
  });

  it('describes a dialog with no sentences by nothing, not by its controls (#1113)', () => {
    render(
      <Dialog title={TITLE} titleTip={<HelpTip label="About module references" text="It stands for another module’s whole argument." />} open onOpenChange={() => undefined} actions={() => null}>
        <Checkbox label="Public" />
      </Dialog>,
    );
    expect(described()).toEqual([]);
  });

  it('describes a dialog with neither a tip, a description nor an alert by nothing, its paragraphs and controls alike, as they come and go (#1139, #1148)', async () => {
    const settings = (pairing: boolean) => (
      <Dialog title={TITLE} open onOpenChange={() => undefined} actions={() => null}>
        <Checkbox label="Let my agents reach this case" toggletip={<HelpTip label="About agents" text="They read the case." />} />
        {pairing && <p>Pairing code K7QM-4TXD</p>}
        <p role="status">Connected.</p>
      </Dialog>
    );
    render(settings(false));
    expect(described()).toEqual([]);
    render(settings(true));
    await act(async () => undefined);
    expect(described()).toEqual([]);
    expect(document.querySelector('.af-dialog-titled')).toBeNull();
    expect(document.querySelector('.af-dialog-title-tip')).toBeNull();
  });

  it('describes a dialog by its description, the sentence DATUM draws first in its body, and by it alone (#1148)', async () => {
    const files = (description?: string) => (
      <Dialog title={TITLE} description={description} open onOpenChange={() => undefined} actions={() => null}>
        <ul>
          <li>linked-steering.sacm.xmi</li>
        </ul>
      </Dialog>
    );
    render(files('This file cites these files by a path from its folder.'));
    expect(described()).toEqual(['This file cites these files by a path from its folder.']);
    expect(document.querySelector('.datum-dialog-body')!.firstElementChild!.textContent).toBe('This file cites these files by a path from its folder.');
    // Without it, nothing; with it again, DATUM's again.
    render(files());
    await act(async () => undefined);
    expect(described()).toEqual([]);
    render(files('Keep them in the same place.'));
    await act(async () => undefined);
    expect(described()).toEqual(['Keep them in the same place.']);
  });

  it('takes no description beside a title tip, which must stay first in the body to be drawn on the title’s line', () => {
    const tipped = (
      // @ts-expect-error A dialog with a title tip is described by its sentences, never by DATUM's description.
      <Dialog title={TITLE} titleTip={<HelpTip label="About it" text="It is." />} description="A sentence." open onOpenChange={() => undefined} actions={() => null}>
        <p>Its body.</p>
      </Dialog>
    );
    expect(tipped).toBeTruthy();
  });

  it('describes a dialog whose description is its whole message by it, with no body besides', () => {
    render(<Dialog title="Open the review beside this case?" description="case.review.json" open onOpenChange={() => undefined} actions={() => null} />);
    expect(described()).toEqual(['case.review.json']);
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
