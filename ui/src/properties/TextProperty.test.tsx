// @vitest-environment happy-dom
//
// Escape in a text field (#861): it puts back the element's text and keeps
// the focus in the field, as DATUM's draft and commit has it; a second
// Escape, with nothing to put back, goes on to the panel. The browser check
// is in e2e/editing.spec.ts.

import { act, StrictMode, useLayoutEffect, useRef, useState } from 'react';
import { flushSync } from 'react-dom';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { applyTyped } from '../shared/applyTyped';
import { isMac } from '../shell/shortcuts';
import { refusalHeardBy, type TextAnswer, type TextOutcome } from './textDraft';
import { RefusalWordsContext, TextProperty, shown } from './TextProperty';
import { FIELDS_OF, fileShown, unappliedTexts } from './keptDraft';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let panel: HTMLElement;
let host: HTMLElement;
let root: Root;
// What reached the panel: Escape presses the field let through.
let panelKeys: string[];
let commits: string[];

beforeEach(() => {
  // The panel around the field: React listens at its root, inside it.
  panel = document.createElement('div');
  panel.addEventListener('keydown', (event) => panelKeys.push(event.key));
  host = document.createElement('div');
  panel.append(host);
  document.body.append(panel);
  root = createRoot(host);
  // Nothing is held from the test before (keptDraft.ts).
  fileShown();
  panelKeys = [];
  commits = [];
});

afterEach(() => {
  act(() => root.unmount());
  panel.remove();
});

const onCommit = vi.fn(async (text: string): Promise<TextOutcome> => {
  commits.push(text);
  return 'applied';
});

function show(multiline = false) {
  act(() => root.render(<TextProperty what="field" label="Name" value="Braking is safe" onCommit={onCommit} hint="" multiline={multiline} data-testid="field" />));
  const field = host.querySelector('[data-testid="field"]') as HTMLInputElement | HTMLTextAreaElement;
  field.focus();
  return field;
}

async function type(field: HTMLInputElement | HTMLTextAreaElement, text: string) {
  await act(async () => {
    const prototype = field instanceof HTMLTextAreaElement ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype;
    Object.getOwnPropertyDescriptor(prototype, 'value')?.set?.call(field, text);
    field.dispatchEvent(new Event('input', { bubbles: true }));
  });
}

async function escape(field: HTMLElement) {
  let event!: KeyboardEvent;
  await act(async () => {
    event = new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true });
    field.dispatchEvent(event);
  });
  return event;
}

async function press(field: HTMLElement, key: string, shift = false) {
  let event!: KeyboardEvent;
  await act(async () => {
    event = new KeyboardEvent('keydown', { key, shiftKey: shift, ctrlKey: !isMac(), metaKey: isMac(), bubbles: true, cancelable: true });
    field.dispatchEvent(event);
  });
  return event;
}

async function leave(field: HTMLElement) {
  await act(async () => {
    field.blur();
  });
}

describe('Escape in a text field', () => {
  for (const multiline of [false, true]) {
    const kind = multiline ? 'prose' : 'a single line';
    it(`puts back the text and keeps the focus in ${kind}`, async () => {
      const field = show(multiline);
      await type(field, 'Not kept');
      const event = await escape(field);
      expect(field.value).toBe('Braking is safe');
      expect(document.activeElement).toBe(field);
      expect(event.defaultPrevented).toBe(true);
      // The first press is the field's alone.
      expect(panelKeys).toEqual([]);
    });
  }

  it('lets a second Escape, with nothing to put back, go on to the panel', async () => {
    const field = show();
    await type(field, 'Not kept');
    await escape(field);
    const second = await escape(field);
    expect(second.defaultPrevented).toBe(false);
    expect(panelKeys).toEqual(['Escape']);
    expect(document.activeElement).toBe(field);
  });

  it('puts the text back as an edit of the field’s own, the old text selected and replaced', async () => {
    const field = show();
    await type(field, 'Not kept');
    const calls: [string, unknown][] = [];
    const execCommand = vi.fn((command: string, _ui?: boolean, value?: string) => {
      calls.push([command, field.value.slice(field.selectionStart ?? 0, field.selectionEnd ?? 0)]);
      return command === 'insertText' && value !== undefined;
    });
    const before = document.execCommand;
    document.execCommand = execCommand as typeof document.execCommand;
    try {
      await escape(field);
    } finally {
      document.execCommand = before;
    }
    expect(execCommand).toHaveBeenCalledWith('insertText', false, 'Braking is safe');
    // What was typed was selected, so the text replaces it.
    expect(calls).toEqual([['insertText', 'Not kept']]);
    expect(field.value).toBe('Braking is safe');
  });

  it('leaves undo and redo to the browser, after Escape and after typing undone', async () => {
    const field = show();
    await type(field, 'Not kept');
    await escape(field);
    expect((await press(field, 'z')).defaultPrevented).toBe(false);
    expect((await press(field, 'y')).defaultPrevented).toBe(false);
    expect((await press(field, 'z', true)).defaultPrevented).toBe(false);
    // Typed, then deleted back to the element's text.
    await type(field, 'Braking is safex');
    await type(field, 'Braking is safe');
    expect((await press(field, 'z')).defaultPrevented).toBe(false);
    expect((await press(field, 'z', true)).defaultPrevented).toBe(false);
    // Right after Enter applied it.
    await type(field, 'Braking is always safe');
    await press(field, 'Enter');
    expect(commits).toEqual(['Braking is always safe']);
    expect((await press(field, 'z')).defaultPrevented).toBe(false);
  });

  it('applies nothing when the field is left after Escape', async () => {
    const field = show();
    await type(field, 'Not kept');
    await escape(field);
    await leave(field);
    expect(commits).toEqual([]);
  });

  for (const then of ['left', 'gone'] as const) {
    it(`applies nothing when the field is ${then} at once after Escape, before it is drawn`, async () => {
      const field = show();
      await type(field, 'Not kept');
      await act(async () => {
        field.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }));
        if (then === 'left') field.blur();
        else flushSync(() => root.render(null));
      });
      expect(commits).toEqual([]);
    });
  }

  it('applies what is typed after Escape', async () => {
    const field = show();
    await type(field, 'Not kept');
    await escape(field);
    await type(field, 'Braking is always safe');
    await leave(field);
    expect(commits).toEqual(['Braking is always safe']);
  });
});

// A panel drawn anew takes its fields off the page with the focus in them,
// which sends no blur (#1251).
describe('a single line applied with the focus kept, as by Ctrl+S (#1958)', () => {
  let value: string;
  const draw = () =>
    act(async () => root.render(<TextProperty what="field" label="Name" value={value} onCommit={onCommit} hint="" data-testid="field" />));
  const drawn = async (text = 'Braking is safe') => {
    value = text;
    await draw();
    const field = host.querySelector('[data-testid="field"]') as HTMLInputElement;
    field.focus();
    return field;
  };
  const apply = (field: HTMLElement) => act(async () => applyTyped(field));

  for (const [typed, caret] of [
    ['Braking is ', 11],
    [' Braking is', 4],
  ] as const) {
    it(`sends "${typed}" without its outer space, and leaves it and the caret in the field until it is left`, async () => {
      const field = await drawn();
      await type(field, typed);
      field.setSelectionRange(caret, caret);
      await apply(field);
      expect(commits).toEqual(['Braking is']);
      expect(document.activeElement).toBe(field);
      expect([field.value, field.selectionStart]).toEqual([typed, caret]);
      // The element's text comes, and the shortcut again sends nothing.
      value = 'Braking is';
      await draw();
      await apply(field);
      expect([field.value, field.selectionStart]).toEqual([typed, caret]);
      await leave(field);
      expect(field.value).toBe('Braking is');
      expect(commits).toEqual(['Braking is']);
    });
  }

  it('goes on from what is typed', async () => {
    const field = await drawn();
    await type(field, 'Braking is ');
    await apply(field);
    await type(field, `${field.value}safe`);
    await leave(field);
    expect(commits).toEqual(['Braking is', 'Braking is safe']);
  });

  it('keeps space typed around the text it has, sends nothing, and lets it go as it is left', async () => {
    const field = await drawn();
    await type(field, 'Braking is safe ');
    await apply(field);
    expect(field.value).toBe('Braking is safe ');
    await leave(field);
    expect(field.value).toBe('Braking is safe');
    expect(commits).toEqual([]);
  });
});

describe('a text field that goes with a draft in it', () => {
  const gone = () => act(async () => root.render(null));

  for (const multiline of [false, true]) {
    it(`applies what is typed once, in ${multiline ? 'prose' : 'a single line'}`, async () => {
      await type(show(multiline), 'Braking is always safe');
      await gone();
      expect(commits).toEqual(['Braking is always safe']);
    });
  }

  it('applies nothing that was not typed, was put back, or was applied before', async () => {
    show();
    await gone();
    const put = show();
    await type(put, 'Not kept');
    await escape(put);
    await gone();
    expect(commits).toEqual([]);
    const left = show();
    await type(left, 'Braking is always safe');
    await leave(left);
    await gone();
    expect(commits).toEqual(['Braking is always safe']);
  });

  it('applies nothing to a file opened since', async () => {
    await type(show(), 'For the file before');
    fileShown();
    await gone();
    expect(commits).toEqual([]);
  });

  const anew = (key: string, value = 'Braking is safe', whose = 'G1') =>
    act(async () => root.render(<div key={key} {...{ [FIELDS_OF]: whose }}><TextProperty what="field" label="Name" value={value} onCommit={onCommit} hint="" multiline data-testid="field" /></div>));
  const now = () => host.querySelector('[data-testid="field"]') as HTMLTextAreaElement;

  it('gives its draft to the same field drawn in its place, and applies nothing', async () => {
    await anew('wide');
    await type(now(), 'Braking is always safe');
    await anew('medium');
    expect(now().value).toBe('Braking is always safe');
    expect(commits).toEqual([]);
    await act(async () => now().focus());
    await leave(now());
    expect(commits).toEqual(['Braking is always safe']);
  });

  it('gives refused prose on too, still marked', async () => {
    await anew('wide');
    onCommit.mockImplementationOnce(async () => 'refused');
    await act(async () => now().focus());
    await type(now(), 'Refused');
    await leave(now());
    await anew('medium');
    expect(now().value).toBe('Refused');
    expect(now().getAttribute('aria-invalid')).toBe('true');
  });

  it('gives nothing to another element’s field of the same text, refused or not', async () => {
    await anew('wide', '');
    await type(now(), 'For G1');
    await anew('medium', '', 'G2');
    expect(now().value).toBe('');
    expect(commits).toEqual(['For G1']);
    onCommit.mockImplementationOnce(async () => 'refused');
    await act(async () => now().focus());
    await type(now(), 'Refused');
    await leave(now());
    await anew('wide', '', 'G3');
    expect(now().value).toBe('');
    expect(commits).toEqual(['For G1']);
  });

  it('of two fields alike, gives each its own', async () => {
    const two = (key: string) =>
      act(async () =>
        root.render(
          <div key={key} {...{ [FIELDS_OF]: 'Sn1' }}>
            {[0, 1].map((at) => (
              <TextProperty what={`location ${at}`} key={at} label="Location" value="" onCommit={onCommit} hint="" data-testid="field" />
            ))}
          </div>,
        ),
      );
    const values = () => [...host.querySelectorAll<HTMLInputElement>('[data-testid="field"]')].map((each) => each.value);
    await two('wide');
    await type(host.querySelectorAll<HTMLInputElement>('[data-testid="field"]')[1], 'second');
    await two('medium');
    expect(values()).toEqual(['', 'second']);
    expect(commits).toEqual([]);
  });

  it('applies nothing where the field shows a stored text otherwise, as a line break in a single line', async () => {
    act(() => root.render(<TextProperty what="field" label="Name" value={'Braking\nis safe'} onCommit={onCommit} hint="" data-testid="field" />));
    const field = host.querySelector('[data-testid="field"]') as HTMLInputElement;
    field.focus();
    await type(field, 'Not kept');
    await escape(field);
    await gone();
    expect(commits).toEqual([]);
  });

  // Where the panel closes, no field takes it: the next one drawn there does (#1262).
  const answering = () => {
    let answer!: (outcome: TextOutcome) => void;
    onCommit.mockImplementationOnce((text) => {
      commits.push(text);
      return new Promise((resolve) => (answer = resolve));
    });
    return (outcome: TextOutcome) => act(async () => answer(outcome));
  };
  const invalid = () => now().getAttribute('aria-invalid');

  it('shows refused prose again, still marked, when the panel is opened again, and sends it once', async () => {
    await anew('wide');
    const answer = answering();
    await act(async () => now().focus());
    await type(now(), 'Refused');
    await leave(now());
    await answer('refused');
    await gone();
    await anew('wide');
    expect([now().value, invalid()]).toEqual(['Refused', 'true']);
    // Closed and opened once more, it is there still; put back, it is not.
    await gone();
    await anew('wide');
    expect([now().value, invalid()]).toEqual(['Refused', 'true']);
    await escape(now());
    await gone();
    await anew('wide');
    expect([now().value, invalid()]).toEqual(['Braking is safe', null]);
    expect(commits).toEqual(['Refused']);
  });

  for (const reopened of ['before', 'after']) {
    it(`shows prose sent as the panel closed, and refused, when it is opened again ${reopened} the answer`, async () => {
      await anew('wide');
      const answer = answering();
      await type(now(), 'Refused');
      await gone();
      expect(commits).toEqual(['Refused']);
      if (reopened === 'after') await answer('refused');
      await anew('wide');
      expect(now().value).toBe('Refused');
      if (reopened === 'before') await answer('refused');
      expect([now().value, invalid()]).toEqual(['Refused', 'true']);
      expect(commits).toEqual(['Refused']);
    });
  }

  for (const multiline of [true, false]) {
    it(`sends refused ${multiline ? 'prose' : 'single line'} once where the field goes as the answer comes, before it is drawn`, async () => {
      for (const beforeGoing of [true, false]) {
        commits = [];
        const field = show(multiline);
        const answer = answering();
        await type(field, 'Refused');
        await press(field, 'Enter');
        await act(async () => {
          // In one go: the answer, and the field gone, in either order.
          if (beforeGoing) {
            const answered = answer('refused');
            await Promise.resolve();
            await Promise.resolve();
            flushSync(() => root.render(null));
            await answered;
          } else {
            void answer('refused');
            flushSync(() => root.render(null));
          }
        });
        expect(commits).toEqual(['Refused']);
        fileShown();
      }
    });
  }

  it('keeps what was refused where the element’s text has changed since, and drops it in another file (S11)', async () => {
    for (const since of [() => {}, fileShown]) {
      await anew('wide');
      const answer = answering();
      await type(now(), 'Refused');
      await gone();
      await answer('refused');
      since();
      const text = since === fileShown ? 'Braking is safe' : 'Changed since';
      await anew('wide', text);
      expect([now().value, invalid()]).toEqual(since === fileShown ? [text, null] : ['Refused', 'true']);
      if (since !== fileShown) await escape(now());
      expect(now().value).toBe(text);
      await gone();
    }
  });

  it('shows what is sent and not yet answered in the field drawn in its place, and typing goes on from it', async () => {
    await anew('wide');
    const answer = answering();
    await act(async () => now().focus());
    await type(now(), 'Braking is always safe');
    await leave(now());
    await anew('medium');
    expect(now().value).toBe('Braking is always safe');
    await act(async () => now().focus());
    await type(now(), 'Braking is always safe, in rain too');
    await answer('applied');
    await act(async () => root.render(<div key="medium" {...{ [FIELDS_OF]: 'G1' }}><TextProperty what="field" label="Name" value="Braking is always safe" onCommit={onCommit} hint="" multiline data-testid="field" /></div>));
    expect(now().value).toBe('Braking is always safe, in rain too');
    await leave(now());
    expect(commits).toEqual(['Braking is always safe', 'Braking is always safe, in rain too']);
  });

  it('a text sent and refused after the field was drawn anew is marked in the new one', async () => {
    await anew('wide');
    const answer = answering();
    await act(async () => now().focus());
    await type(now(), 'Refused');
    await leave(now());
    await anew('medium');
    await answer('refused');
    expect([now().value, invalid()]).toEqual(['Refused', 'true']);
    expect(commits).toEqual(['Refused']);
  });

  it('shows the element’s text once what was sent as the panel closed is applied', async () => {
    await anew('wide');
    const answer = answering();
    await type(now(), 'Braking is always safe');
    await gone();
    await answer('applied');
    // The element's text since: another edit, by Undo or another field.
    await anew('wide', 'Braking is safe');
    expect([now().value, invalid()]).toEqual(['Braking is safe', null]);
    expect(commits).toEqual(['Braking is always safe']);
  });

  it('does not send refused prose again as it is only passed through, but does on Ctrl+Enter', async () => {
    await anew('wide');
    const answer = answering();
    await act(async () => now().focus());
    await type(now(), 'Refused');
    await leave(now());
    await answer('refused');
    await act(async () => now().focus());
    await leave(now());
    expect(commits).toEqual(['Refused']);
    await act(async () => now().focus());
    await press(now(), 'Enter');
    expect(commits).toEqual(['Refused', 'Refused']);
    // Applied this time: no longer marked.
    expect(invalid()).toBeNull();
  });

  it('what is typed since the text refused was sent is not marked, and is sent', async () => {
    await anew('wide');
    const answer = answering();
    await act(async () => now().focus());
    await type(now(), 'Refused');
    await press(now(), 'Enter');
    await type(now(), 'Refused, then changed');
    await answer('refused');
    expect([now().value, invalid()]).toEqual(['Refused, then changed', null]);
    await leave(now());
    expect(commits).toEqual(['Refused', 'Refused, then changed']);
  });

  for (const multiline of [false, true]) {
    it(`keeps what is sent where React runs each effect twice, in ${multiline ? 'prose' : 'a single line'}`, async () => {
      const strict = (key: string) =>
        act(async () =>
          root.render(
            <StrictMode>
              <div key={key} {...{ [FIELDS_OF]: 'G1' }}>
                <TextProperty what="field" label="Name" value="Braking is safe" onCommit={onCommit} hint="" multiline={multiline} data-testid="field" />
              </div>
            </StrictMode>,
          ),
        );
      await strict('wide');
      const answer = answering();
      await act(async () => now().focus());
      await type(now(), 'Braking is always safe');
      await leave(now());
      await strict('medium');
      expect(now().value).toBe('Braking is always safe');
      await act(async () => now().focus());
      await leave(now());
      expect(commits).toEqual(['Braking is always safe']);
      await answer('refused');
      expect(now().value).toBe('Braking is always safe');
    });
  }

  it('gives nothing to a field of another text, and applies it', async () => {
    await anew('wide');
    await type(now(), 'Braking is always safe');
    await anew('medium', 'Another element');
    expect(now().value).toBe('Another element');
    expect(commits).toEqual(['Braking is always safe']);
  });

  it('sends refused prose once', async () => {
    const field = show(true);
    onCommit.mockImplementationOnce(async (text) => {
      commits.push(text);
      return 'refused';
    });
    await type(field, 'Refused');
    await leave(field);
    await gone();
    expect(commits).toEqual(['Refused']);
  });
});

describe('a text changed or emptied by another edit as its field goes or is left (#1778)', () => {
  /** Draws the field over `value`; once the text is `until`, what is round it takes it away, or takes the focus, before the frame is drawn, as Move to German does. */
  function Around({ value, until, then, multiline }: { value: string; until: string; then: 'goes' | 'loses the focus'; multiline: boolean }) {
    const [gone, setGone] = useState(false);
    const other = useRef<HTMLButtonElement>(null);
    useLayoutEffect(() => {
      if (value !== until) return;
      if (then === 'goes') setGone(true);
      else other.current?.focus();
    }, [value, until, then]);
    return (
      <div {...{ [FIELDS_OF]: 'element G1' }}>
        <button ref={other} type="button" />
        {!gone && <TextProperty what="field" label="Description" value={value} onCommit={onCommit} hint="" multiline={multiline} data-testid="field" />}
      </div>
    );
  }

  /** Before the field in the page, so what it does as the text comes is done before the field knows of it. */
  function Before({ value, until }: { value: string; until: string }) {
    const own = useRef<HTMLButtonElement>(null);
    useLayoutEffect(() => {
      if (value === until) own.current?.focus();
    }, [value, until]);
    return <button ref={own} type="button" />;
  }
  for (const multiline of [true, false]) {
    it(`sends nothing where what comes before it takes the focus, in ${multiline ? 'prose' : 'a single line'} (#1784)`, async () => {
      const draw = (value: string, until: string) =>
        act(async () =>
          root.render(
            <div>
              <Before value={value} until={until} />
              <TextProperty what="field" label="Description" value={value} onCommit={onCommit} hint="" multiline={multiline} data-testid="field" />
            </div>,
          ),
        );
      const field = () => host.querySelector('[data-testid="field"]') as HTMLInputElement | HTMLTextAreaElement;
      await draw('Before', 'none');
      field().focus();
      await type(field(), 'Applied');
      await press(field(), 'Enter');
      await draw('Applied', 'none');
      await draw('Undone', 'Undone');
      expect(document.activeElement).toBe(host.querySelector('button'));
      expect(field().value).toBe('Undone');
      expect(commits).toEqual(['Applied']);
    });
  }

  for (const multiline of [true, false]) {
    for (const then of ['goes', 'loses the focus'] as const) {
      const kind = `${multiline ? 'prose' : 'a single line'} that ${then}`;
      const draw = (value: string, until: string) => act(async () => root.render(<Around value={value} until={until} then={then} multiline={multiline} />));
      const field = () => host.querySelector('[data-testid="field"]') as HTMLInputElement | HTMLTextAreaElement;

      it(`sends the text applied before once, in ${kind}`, async () => {
        await draw('', 'none');
        field().focus();
        await type(field(), 'Der Anhalteweg wird eingehalten.');
        await press(field(), 'Enter');
        await draw('Der Anhalteweg wird eingehalten.', 'none');
        expect(commits).toEqual(['Der Anhalteweg wird eingehalten.']);
        expect(document.activeElement).toBe(field());
        await draw('', '');
        if (then === 'goes') expect(field()).toBeNull();
        else {
          // It follows, also drawn once more, and left again it sends nothing.
          expect(document.activeElement).toBe(host.querySelector('button'));
          expect(field().value).toBe('');
          await draw('', 'none');
          expect(field().value).toBe('');
          await act(async () => field().focus());
          await leave(field());
        }
        expect(commits).toEqual(['Der Anhalteweg wird eingehalten.']);
      });

      it(`still sends what is typed and not sent, in ${kind}`, async () => {
        await draw('Before', 'none');
        field().focus();
        await type(field(), 'Typed');
        await draw('', '');
        expect(commits).toEqual(['Typed']);
      });

      it(`never sends a text it only followed, one on its way, in ${kind}`, async () => {
        // Left for a button round it, or gone with its panel: another edit's text is not typed (#1778).
        onCommit.mockImplementationOnce((text) => {
          commits.push(text);
          return new Promise(() => {});
        });
        await draw('Before', 'none');
        field().focus();
        await type(field(), 'On its way');
        await press(field(), 'Enter');
        await draw('Undone', 'Undone');
        if (then !== 'goes') {
          expect(field().value).toBe('Undone');
          await act(async () => field().focus());
          await press(field(), 'Enter');
          // Nothing to put back either: Escape is the panel's.
          panelKeys = [];
          await escape(field());
          expect([field().value, panelKeys]).toEqual(['Undone', ['Escape']]);
          await leave(field());
        }
        expect(commits).toEqual(['On its way']);
      });

      it(`keeps the text before, typed back over one on its way, as another edit comes, in ${kind}`, async () => {
        onCommit.mockImplementationOnce((text) => {
          commits.push(text);
          return new Promise(() => {});
        });
        await draw('Before', 'none');
        field().focus();
        await type(field(), 'On its way');
        await press(field(), 'Enter');
        await type(field(), 'Before');
        await draw('Undone', 'Undone');
        expect(commits).toEqual(['On its way', 'Before']);
      });
    }
  }
});

// #1286: a single line keeps the texts on its way in the order sent, as a
// name does (#1271): the second refused while the first is on its way shows
// the first, not the text before both.
describe('a single line with two texts on their way', () => {
  /** The field, keyed `key`, of `value`, with each text sent held until it is answered. */
  const line = (key: string, value = 'Braking is safe') =>
    act(async () => root.render(<div key={key} {...{ [FIELDS_OF]: 'G1' }}><TextProperty what="field" label="Name" value={value} onCommit={onCommit} hint="" data-testid="field" /></div>));
  const now = () => host.querySelector('[data-testid="field"]') as HTMLInputElement;
  const answers: ((outcome: TextOutcome) => void)[] = [];
  beforeEach(() => {
    answers.length = 0;
    onCommit.mockImplementation((text) => {
      commits.push(text);
      return new Promise((resolve) => answers.push(resolve));
    });
  });
  afterEach(() => {
    onCommit.mockImplementation(async (text) => {
      commits.push(text);
      return 'applied';
    });
  });
  const send = async (text: string) => {
    await act(async () => now().focus());
    await type(now(), text);
    await press(now(), 'Enter');
  };
  const answer = (at: number, outcome: TextOutcome) => act(async () => answers[at](outcome));

  it('the second refused first: it stays, Escape shows the first, and the text before both, typed back, is sent', async () => {
    await line('wide');
    await send('Brakes');
    await send('Refused');
    await answer(1, 'refused');
    expect(now().value).toBe('Refused');
    await escape(now());
    expect(now().value).toBe('Brakes');
    // The text before both is not the text as it will stand: typed back, it is sent.
    await send('Braking is safe');
    expect(commits).toEqual(['Brakes', 'Refused', 'Braking is safe']);
    await answer(0, 'applied');
    await answer(2, 'applied');
    expect(now().value).toBe('Braking is safe');
  });

  it('the second refused first, then the first applied: the second stays, and Escape shows the first', async () => {
    await line('wide');
    await send('Brakes');
    await send('Refused');
    await answer(1, 'refused');
    await answer(0, 'applied');
    expect(now().value).toBe('Refused');
    await line('wide', 'Brakes');
    expect(now().value).toBe('Refused');
    await escape(now());
    expect(now().value).toBe('Brakes');
    expect(commits).toEqual(['Brakes', 'Refused']);
  });

  it('drawn anew with both on their way, the second refused: it stays, and nothing is sent again', async () => {
    await line('wide');
    await send('Brakes');
    await send('Refused');
    await line('medium');
    expect(now().value).toBe('Refused');
    await answer(1, 'refused');
    expect(now().value).toBe('Refused');
    await answer(0, 'applied');
    expect(now().value).toBe('Refused');
    expect(commits).toEqual(['Brakes', 'Refused']);
  });

  it('drawn anew after the second is refused: it is shown, marked, and Escape shows the first, still on its way', async () => {
    await line('wide');
    await send('Brakes');
    await send('Refused');
    await act(async () => root.render(null));
    await answer(1, 'refused');
    await line('wide');
    expect([now().value, now().getAttribute('aria-invalid')]).toEqual(['Refused', 'true']);
    await escape(now());
    expect(now().value).toBe('Brakes');
    await answer(0, 'applied');
    expect(now().value).toBe('Brakes');
    expect(commits).toEqual(['Brakes', 'Refused']);
  });

  it('another text the element is given while one is on its way, as by an Undo, is followed', async () => {
    await line('wide');
    await send('Brakes');
    await line('wide', 'Undone');
    expect(now().value).toBe('Undone');
    await answer(0, 'applied');
    expect(now().value).toBe('Undone');
  });

  it('of two on their way, the last is shown, also when the first is applied', async () => {
    await line('wide');
    await send('Brakes');
    await send('Brakes work');
    await answer(0, 'applied');
    await line('wide', 'Brakes');
    expect(now().value).toBe('Brakes work');
    await answer(1, 'applied');
    await line('wide', 'Brakes work');
    expect(now().value).toBe('Brakes work');
  });
});

// #1784: an answer is of the text it was sent for, not of one that reads the same.
describe('a text sent twice, with another between', () => {
  const answers: ((answer: TextAnswer) => void)[] = [];
  const asked: (() => boolean)[] = [];
  const draw = (multiline: boolean, value = 'Before', readOnly = false) =>
    act(async () =>
      root.render(
        <TextProperty what="field"
          label="Description"
          value={value}
          errorLabel="Error"
          readOnly={readOnly}
          onCommit={(text, takes) => {
            commits.push(text);
            asked.push(takes);
            return new Promise((resolve) => answers.push(resolve));
          }}
          hint=""
          multiline={multiline}
          data-testid="field"
        />,
      ),
    );
  const field = () => host.querySelector('[data-testid="field"]') as HTMLInputElement | HTMLTextAreaElement;
  const send = async (text: string) => {
    field().focus();
    await type(field(), text);
    await press(field(), 'Enter');
  };
  const answer = (at: number, said: TextAnswer) => act(async () => answers[at]!(said));
  beforeEach(() => {
    answers.length = 0;
    asked.length = 0;
  });

  for (const multiline of [true, false]) {
    const kind = multiline ? 'prose' : 'a single line';
    it(`typed again, is not marked nor replaced by the refusal of the first, and is sent, in ${kind}`, async () => {
      await draw(multiline);
      await send('A');
      await send('B');
      await type(field(), 'A');
      await answer(0, 'refused');
      expect(field().value).toBe('A');
      expect(field().hasAttribute('aria-invalid')).toBe(false);
      await leave(field());
      expect(commits).toEqual(['A', 'B', 'A']);
    });

    it(`sent again, waits for its own answer, in ${kind}`, async () => {
      await draw(multiline);
      await send('A');
      await send('B');
      await send('A');
      await answer(0, multiline ? 'refused' : { outcome: 'refused', reason: 'No.' });
      expect(field().value).toBe('A');
      expect(field().hasAttribute('aria-invalid')).toBe(false);
      await answer(1, 'applied');
      await answer(2, multiline ? 'refused' : { outcome: 'refused', reason: 'No.' });
      expect(field().value).toBe('A');
      expect(field().getAttribute('aria-invalid')).toBe('true');
    });

    it(`seen, and then taken back before its answer comes, is sent again, in ${kind}`, async () => {
      await draw(multiline);
      await send('B');
      await draw(multiline, 'B');
      await draw(multiline, 'C');
      expect(field().value).toBe('C');
      await answer(0, 'applied');
      expect(field().value).toBe('C');
      await send('B');
      expect(commits).toEqual(['B', 'B']);
    });

    it(`seen, and then taken back, is sent again also before its answer comes, and Escape puts back what stands, in ${kind}`, async () => {
      await draw(multiline);
      await send('B');
      await draw(multiline, 'B');
      await draw(multiline, 'C');
      await type(field(), 'X');
      await press(field(), 'Escape');
      expect(field().value).toBe('C');
      await send('B');
      expect(commits).toEqual(['B', 'B']);
      await answer(0, 'applied');
      expect(field().value).toBe('B');
    });

    it(`undone back to the text sent before it, both seen and not answered, follows, in ${kind}`, async () => {
      await draw(multiline);
      await send('A');
      await send('B');
      await draw(multiline, 'A');
      await draw(multiline, 'B');
      await draw(multiline, 'A');
      expect(field().value).toBe('A');
      await answer(0, 'applied');
      await answer(1, 'applied');
      await leave(field());
      expect(field().value).toBe('A');
      expect(commits).toEqual(['A', 'B']);
    });

    it(`applied late, after a text sent since was seen and undone, is sent when typed again, in ${kind}`, async () => {
      await draw(multiline);
      await send('A');
      await send('B');
      await draw(multiline, 'B');
      await draw(multiline, 'C');
      await answer(0, 'applied');
      await answer(1, 'applied');
      await send('A');
      expect(commits).toEqual(['A', 'B', 'A']);
    });

    it(`refused when it is the element's text already, is not marked, in ${kind}`, async () => {
      await draw(multiline);
      await send('A');
      await draw(multiline, 'A');
      expect(asked[0]!()).toBe(false);
      await answer(0, multiline ? 'refused' : { outcome: 'refused', reason: 'No.' });
      expect(field().value).toBe('A');
      expect(field().hasAttribute('aria-invalid')).toBe(false);
    });

    for (const back of ['typed back', 'put back by Escape']) {
      it(`on its way, typed over and ${back}, still takes its refusal, in ${kind}`, async () => {
        await draw(multiline);
        await send('A');
        await type(field(), 'Ax');
        if (back === 'typed back') await type(field(), 'A');
        else await press(field(), 'Escape');
        expect(field().value).toBe('A');
        await leave(field());
        expect(commits).toEqual(['A']);
        await answer(0, multiline ? 'refused' : { outcome: 'refused', reason: 'No.' });
        expect(field().value).toBe('A');
        expect(field().getAttribute('aria-invalid')).toBe('true');
        // Only passed through, it is not sent again.
        field().focus();
        await leave(field());
        expect(commits).toEqual(['A']);
      });
    }
  }

  it('takes no refusal it would not show: made read only while the text is on its way', async () => {
    await draw(false);
    await send('A');
    expect(asked[0]!()).toBe(true);
    await draw(false, 'Before', true);
    expect(asked[0]!()).toBe(false);
  });
});

// An error in sending is no refusal: what was typed is kept, not marked (#1784, #1812), and sent again by an edit or Enter alone (S11).
describe.each([false, true])('a text whose sending fails (#1784), prose %s', (multiline) => {
  let fails: boolean;
  const failing = vi.fn(async (text: string): Promise<TextOutcome> => {
    commits.push(text);
    if (fails) throw new Error('no answer');
    return 'applied';
  });
  const draw = (key: string, open = true) =>
    act(async () =>
      root.render(
        <div key={key} {...{ [FIELDS_OF]: 'G1' }}>
          {open && <TextProperty what="field" label="Name" value="Braking is safe" onCommit={failing} hint="" multiline={multiline} data-testid="field" />}
        </div>,
      ),
    );
  const field = () => host.querySelector('[data-testid="field"]') as HTMLInputElement | HTMLTextAreaElement;

  beforeEach(() => {
    fails = true;
  });

  it('stays as typed, marked, and is sent again on Enter, or once edited, not as the field is left (S11)', async () => {
    await draw('wide');
    field().focus();
    await type(field(), 'Braking is quick');
    await press(field(), 'Enter');
    expect(field().value).toBe('Braking is quick');
    expect(field().getAttribute('aria-invalid')).toBe('true');
    await leave(field());
    field().focus();
    await leave(field());
    expect(commits).toEqual(['Braking is quick']);
    await press(field(), 'Enter');
    expect(commits).toEqual(['Braking is quick', 'Braking is quick']);
    fails = false;
    field().focus();
    await type(field(), 'Braking is quicker');
    await leave(field());
    expect(commits).toEqual(['Braking is quick', 'Braking is quick', 'Braking is quicker']);
  });

  it('is marked, with why, also over another text of the element than it was typed over (S11)', async () => {
    const words = { reason: () => '', error: 'Error', notApplied: 'Not applied.', notAnswered: 'Not answered.' };
    const over = (value: string, open = true) =>
      act(async () =>
        root.render(
          <RefusalWordsContext.Provider value={words}>
            <div {...{ [FIELDS_OF]: 'G1' }}>{open && <TextProperty what="field" label="Name" value={value} onCommit={failing} hint="" multiline={multiline} data-testid="field" />}</div>
          </RefusalWordsContext.Provider>,
        ),
      );
    const marked = () => [field().value, field().getAttribute('aria-invalid'), host.querySelector('.af-text-error')?.textContent];
    await over('Braking is safe');
    field().focus();
    await type(field(), 'Braking is quick');
    await press(field(), 'Enter');
    expect(marked()).toEqual(['Braking is quick', 'true', 'Error: Not answered.']);
    // Changed under it.
    await over('Braking is slow');
    expect(marked()).toEqual(['Braking is quick', 'true', 'Error: Not answered.']);
    await escape(field());
    expect(marked()).toEqual(['Braking is slow', null, undefined]);
    // Changed while its field was away.
    await type(field(), 'Braking is quick');
    await press(field(), 'Enter');
    await over('Braking is slow', false);
    await over('Braking is safe');
    expect(marked()).toEqual(['Braking is quick', 'true', 'Error: Not answered.']);
    await leave(field());
    expect(commits).toEqual(['Braking is quick', 'Braking is quick']);
  });

  it('goes back on Escape', async () => {
    await draw('wide');
    field().focus();
    await type(field(), 'Braking is quick');
    await press(field(), 'Enter');
    await escape(field());
    expect(field().value).toBe('Braking is safe');
    await leave(field());
    expect(commits).toEqual(['Braking is quick']);
  });

  it('sent as the panel closed, is shown when it is opened again', async () => {
    await draw('wide');
    field().focus();
    await type(field(), 'Braking is quick');
    await draw('wide', false);
    expect(commits).toEqual(['Braking is quick']);
    await draw('wide');
    expect(field().value).toBe('Braking is quick');
    expect(field().getAttribute('aria-invalid')).toBe('true');
    fails = false;
    field().focus();
    await leave(field());
    expect(commits).toEqual(['Braking is quick']);
  });

  it('stays where the panel is drawn anew after it', async () => {
    await draw('wide');
    field().focus();
    await type(field(), 'Braking is quick');
    await press(field(), 'Enter');
    await draw('medium');
    expect(field().value).toBe('Braking is quick');
    expect(field().getAttribute('aria-invalid')).toBe('true');
  });

  it('on its way as the panel is drawn anew, stays in the new field', async () => {
    let fail!: () => void;
    failing.mockImplementationOnce((text) => {
      commits.push(text);
      return new Promise((_, reject) => (fail = () => reject(new Error('no answer'))));
    });
    await draw('wide');
    field().focus();
    await type(field(), 'Braking is quick');
    await press(field(), 'Enter');
    await draw('medium');
    await act(async () => fail());
    expect(field().value).toBe('Braking is quick');
    expect(field().getAttribute('aria-invalid')).toBe('true');
  });
});

describe('a single line refused with a reason (#1300)', () => {
  let answers: TextAnswer[];
  // As Element Properties answers: a reason only when the field takes it.
  const refusing = vi.fn(async (text: string, takes: () => boolean): Promise<TextAnswer> => {
    commits.push(text);
    const answer = answers.shift() ?? 'applied';
    return typeof answer === 'string' || takes() ? answer : answer.outcome;
  });

  function showRefusing(value = 'G1') {
    act(() => root.render(<TextProperty what="field" label="ID" value={value} onCommit={refusing} errorLabel="Error" hint="" data-testid="field" />));
    const field = host.querySelector('[data-testid="field"]') as HTMLInputElement;
    field.focus();
    return field;
  }
  const description = (field: HTMLElement) =>
    (field.getAttribute('aria-describedby') ?? '')
      .split(' ')
      .map((id) => document.getElementById(id)?.textContent ?? '')
      .join(' ');
  const announced = () => host.querySelector('[role="status"]')?.textContent ?? '';

  beforeEach(() => {
    answers = [{ outcome: 'refused', reason: 'Another element of this module has that ID.' }];
  });

  it('keeps what was typed, marked invalid, with the reason beside it and said once', async () => {
    const field = showRefusing();
    await type(field, 'G2');
    await press(field, 'Enter');
    expect(field.value).toBe('G2');
    expect(field.getAttribute('aria-invalid')).toBe('true');
    expect(description(field)).toContain('Error: Another element of this module has that ID.');
    expect(announced()).toBe('Error: Another element of this module has that ID.');
    // Left, it is not sent again.
    await leave(field);
    expect(commits).toEqual(['G2']);
  });

  it('Escape puts the text back and clears the error', async () => {
    const field = showRefusing();
    await type(field, 'G2');
    await press(field, 'Enter');
    await escape(field);
    expect(field.value).toBe('G1');
    expect(field.hasAttribute('aria-invalid')).toBe(false);
    expect(description(field)).not.toContain('Another element');
    expect(announced()).toBe('');
  });

  it('refused, it stays marked with its reason where the panel is drawn anew, and is not sent again', async () => {
    const draw = (key: string) =>
      act(async () => root.render(<div key={key} {...{ [FIELDS_OF]: 'G1' }}><TextProperty what="field" label="ID" value="G1" onCommit={refusing} errorLabel="Error" hint="" data-testid="field" /></div>));
    const field = () => host.querySelector('[data-testid="field"]') as HTMLInputElement;
    await draw('wide');
    field().focus();
    await type(field(), 'G2');
    await press(field(), 'Enter');
    const before = field();
    await draw('medium');
    expect(field()).not.toBe(before);
    expect(field().value).toBe('G2');
    expect(field().getAttribute('aria-invalid')).toBe('true');
    expect(description(field())).toContain('Another element of this module has that ID.');
    field().focus();
    await leave(field());
    expect(commits).toEqual(['G2']);
  });

  it('sent again before the answer of the one before it, it is marked, and leaving the field does not take that one back', async () => {
    const waits: ((answer: TextAnswer) => void)[] = [];
    const later = vi.fn((text: string): Promise<TextAnswer> => (commits.push(text), new Promise((resolve) => waits.push(resolve))));
    const draw = (value: string, of: number) =>
      act(async () => root.render(<div {...{ [FIELDS_OF]: 'G1' }}><TextProperty what="field" label="ID" value={value} of={of} onCommit={later} errorLabel="Error" hint="" data-testid="field" /></div>));
    const field = () => host.querySelector('[data-testid="field"]') as HTMLInputElement;
    await draw('A', 1);
    field().focus();
    for (const text of ['B', 'A']) {
      await type(field(), text);
      await press(field(), 'Enter');
    }
    await act(async () => waits[1]({ outcome: 'refused', reason: 'No.' }));
    expect(field().value).toBe('A');
    expect(field().getAttribute('aria-invalid')).toBe('true');
    // Another edit is shown meanwhile.
    await draw('A', 2);
    await leave(field());
    expect(commits).toEqual(['B', 'A']);
    expect(field().getAttribute('aria-invalid')).toBe('true');
    expect(unappliedTexts()).toHaveLength(1);
    field().focus();
    await escape(field());
    expect(field().value).toBe('B');
    // Typed and refused again; and then the one before it is refused too: it is the element's text after all.
    await type(field(), 'A');
    await press(field(), 'Enter');
    await act(async () => waits[2]({ outcome: 'refused', reason: 'No.' }));
    expect(field().getAttribute('aria-invalid')).toBe('true');
    await act(async () => waits[0]('refused'));
    expect(field().hasAttribute('aria-invalid')).toBe(false);
    expect(unappliedTexts()).toEqual([]);
  });

  it('refused after its field was drawn again over another text, it is there, marked, and counted', async () => {
    let refuse!: () => void;
    const later = (): Promise<TextAnswer> => new Promise((resolve) => (refuse = () => resolve({ outcome: 'refused', reason: 'No.' })));
    const draw = (value: string, open = true) =>
      act(async () => root.render(<div {...{ [FIELDS_OF]: 'G1' }}>{open && <TextProperty what="field" label="ID" value={value} onCommit={later} errorLabel="Error" hint="" data-testid="field" />}</div>));
    const field = () => host.querySelector('[data-testid="field"]') as HTMLInputElement;
    await draw('A');
    field().focus();
    await type(field(), 'B');
    await press(field(), 'Enter');
    await draw('A', false);
    await draw('C');
    await act(async () => refuse());
    expect(field().value).toBe('B');
    expect(field().getAttribute('aria-invalid')).toBe('true');
    expect(unappliedTexts()).toHaveLength(1);
  });

  it.each(['refused', 'not answered'])('one %s is kept where its field is read only by then, and goes', async (how) => {
    const fails = async (): Promise<TextAnswer> => {
      if (how === 'not answered') throw new Error('no answer');
      return { outcome: 'refused', reason: 'No.' };
    };
    const draw = (readOnly: boolean, open = true) =>
      act(async () => root.render(<div {...{ [FIELDS_OF]: 'G1' }}>{open && <TextProperty what="field" label="ID" value="A" readOnly={readOnly} onCommit={fails} errorLabel="Error" hint="" data-testid="field" />}</div>));
    const field = () => host.querySelector('[data-testid="field"]') as HTMLInputElement;
    await draw(false);
    field().focus();
    await type(field(), 'B');
    await press(field(), 'Enter');
    await draw(true);
    expect(unappliedTexts()).toHaveLength(1);
    await draw(true, false);
    expect(unappliedTexts()).toHaveLength(1);
    await draw(false);
    expect(field().value).toBe('B');
  });

  it('it is told of while its field keeps it, on the page or not, and not once put back or in the next file (S11)', async () => {
    const draw = (whose: string) =>
      act(async () => root.render(<div key={whose} {...{ [FIELDS_OF]: whose }}><TextProperty what="field" label="ID" value={whose} onCommit={refusing} errorLabel="Error" hint="" data-testid="field" /></div>));
    const field = () => host.querySelector('[data-testid="field"]') as HTMLInputElement;
    await draw('G1');
    field().focus();
    await type(field(), 'G2');
    expect(unappliedTexts()).toEqual([]);
    await press(field(), 'Enter');
    const place = { whose: 'G1', what: 'field', writes: '', language: undefined, id: 'field' };
    expect(unappliedTexts()).toEqual([{ field: field(), place }]);
    // Another element is shown: it is kept for G1's.
    await draw('G7');
    expect(unappliedTexts()).toMatchObject([{ field: null, place }]);
    await draw('G1');
    expect(unappliedTexts()).toEqual([{ field: field(), place }]);
    field().focus();
    await escape(field());
    expect(unappliedTexts()).toEqual([]);
    answers = [{ outcome: 'refused', reason: 'Another element of this module has that ID.' }];
    await type(field(), 'G3');
    await press(field(), 'Enter');
    expect(unappliedTexts()).toHaveLength(1);
    fileShown();
    expect(unappliedTexts()).toEqual([]);
  });

  it('a text changed is no longer marked, and is applied', async () => {
    const field = showRefusing();
    await type(field, 'G2');
    await press(field, 'Enter');
    await type(field, 'G9');
    expect(field.hasAttribute('aria-invalid')).toBe(false);
    expect(description(field)).not.toContain('Another element');
    await press(field, 'Enter');
    expect(commits).toEqual(['G2', 'G9']);
    expect(field.value).toBe('G9');
    expect(field.hasAttribute('aria-invalid')).toBe(false);
  });

  it('the same text sent again and applied, or answered unchanged, is no longer marked', async () => {
    for (const then of ['applied', 'unchanged'] as const) {
      answers = [{ outcome: 'refused', reason: 'Another element of this module has that ID.' }, then];
      const field = showRefusing();
      await type(field, 'G2');
      await press(field, 'Enter');
      expect(field.getAttribute('aria-invalid')).toBe('true');
      // The other element renamed meanwhile: the same text, sent again, is taken.
      await press(field, 'Enter');
      expect(field.value).toBe('G2');
      expect(field.hasAttribute('aria-invalid')).toBe(false);
      expect(description(field)).not.toContain('Another element');
      act(() => root.unmount());
      root = createRoot(host);
    }
  });

  it('a text refused that has since become the element’s is no longer marked, and is followed as its text; another change leaves the mark (#1394)', async () => {
    const field = showRefusing();
    await type(field, 'G2');
    await press(field, 'Enter');
    // Changed elsewhere to another text: what was typed is still not applied.
    showRefusing('G3');
    expect(field.value).toBe('G2');
    expect(field.getAttribute('aria-invalid')).toBe('true');
    // A Redo, or an agent's proposal taken, gives the element the very text refused.
    showRefusing('G2');
    expect(field.value).toBe('G2');
    expect(field.hasAttribute('aria-invalid')).toBe(false);
    expect(description(field)).not.toContain('Another element');
    showRefusing('G4');
    expect(field.value).toBe('G4');
    await leave(field);
    expect(commits).toEqual(['G2']);
  });

  it('the same text sent again and refused with nothing said stays marked, without the reason before', async () => {
    answers = [{ outcome: 'refused', reason: 'Another element of this module has that ID.' }, 'refused'];
    const field = showRefusing();
    await type(field, 'G2');
    await press(field, 'Enter');
    await press(field, 'Enter');
    expect(field.value).toBe('G2');
    expect(field.getAttribute('aria-invalid')).toBe('true');
    expect(description(field)).not.toContain('Another element');
  });

  it('takes no refusal once it has gone, nor one of a text typed over since', async () => {
    const asked: boolean[] = [];
    let release!: () => void;
    const held = (text: string, takes: () => boolean) =>
      new Promise<TextAnswer>((resolve) => {
        commits.push(text);
        release = () => {
          asked.push(takes());
          resolve('refused');
        };
      });
    act(() => root.render(<TextProperty what="field" label="ID" value="G1" onCommit={held} errorLabel="Error" hint="" data-testid="field" />));
    let field = host.querySelector('[data-testid="field"]') as HTMLInputElement;
    field.focus();
    await type(field, 'G2');
    await press(field, 'Enter');
    await type(field, 'G3');
    await act(async () => release());
    act(() => root.render(<TextProperty what="field" label="ID" value="G1" onCommit={held} errorLabel="Error" hint="" data-testid="field" />));
    field = host.querySelector('[data-testid="field"]') as HTMLInputElement;
    await press(field, 'Enter');
    act(() => root.render(<></>));
    await act(async () => release());
    expect(commits).toEqual(['G2', 'G3']);
    expect(asked).toEqual([false, false]);
  });

  it('draws no live region where it cannot be refused: read only', async () => {
    act(() => root.render(<TextProperty what="field" label="ID" value="G1" onCommit={refusing} errorLabel="Error" hint="" readOnly data-testid="field" />));
    expect(host.querySelector('[role="status"]')).toBeNull();
    act(() => root.render(<TextProperty what="field" label="ID" value="G1" onCommit={refusing} errorLabel="Error" hint="" data-testid="field" />));
    expect(host.querySelector('[role="status"]')).not.toBeNull();
  });

  it('refused without a reason, a single line keeps what was typed too, marked (S11)', async () => {
    answers = ['refused'];
    const field = showRefusing();
    await type(field, 'G2');
    await press(field, 'Enter');
    expect(field.value).toBe('G2');
    expect(field.getAttribute('aria-invalid')).toBe('true');
    expect(unappliedTexts()).toHaveLength(1);
  });

  it('of a text not told from others, it is shown in no other field, and still counted until no field is found for it (S11)', async () => {
    const draw = (open: boolean) =>
      act(async () => root.render(<div {...{ [FIELDS_OF]: 'G1' }}>{open && <TextProperty what={null} label="ID" value="G1" onCommit={refusing} errorLabel="Error" hint="" data-testid="field" />}</div>));
    const field = () => host.querySelector('[data-testid="field"]') as HTMLInputElement;
    await draw(true);
    field().focus();
    await type(field(), 'G2');
    await press(field(), 'Enter');
    await draw(false);
    await draw(true);
    expect(field().value).toBe('G1');
    const [text] = unappliedTexts();
    expect(text).toMatchObject({ field: null, place: null });
    text.pass!();
    expect(unappliedTexts()).toEqual([]);
  });

  it('refused by the core with no reason answered, it shows the core’s, said by the status line alone', async () => {
    const heard = async (): Promise<TextOutcome> => {
      refusalHeardBy()?.('AF-EDIT-013', 'goal');
      return 'refused';
    };
    const words = { reason: (code: string, about: string | null) => `${code} of a ${about}`, error: 'Error', notApplied: 'Not applied', notAnswered: 'Not answered' };
    act(() => root.render(<RefusalWordsContext.Provider value={words}><TextProperty what="field" label="Source" value="A" onCommit={heard} hint="" data-testid="field" /></RefusalWordsContext.Provider>));
    const field = host.querySelector('[data-testid="field"]') as HTMLInputElement;
    field.focus();
    await type(field, 'B');
    await press(field, 'Enter');
    expect(description(field)).toContain('Error: AF-EDIT-013 of a goal');
    expect(announced()).toBe('');
  });

  for (const [how, kept] of [['taken', 0], ['refused', 1]] as const) {
    it(`sent again and ${how} once its field has gone, it is ${kept ? 'still' : 'no longer'} kept (S11)`, async () => {
      let answer: (how: TextAnswer) => void = () => {};
      let first = true;
      const onCommit = () => {
        if (first) {
          first = false;
          return Promise.resolve<TextAnswer>({ outcome: 'refused', reason: 'Not now.' });
        }
        return new Promise<TextAnswer>((resolve) => (answer = resolve));
      };
      const draw = (shown: boolean) => act(async () => root.render(<div {...{ [FIELDS_OF]: 'G1' }}>{shown && <TextProperty what="field" label="ID" value="G1" onCommit={onCommit} errorLabel="Error" hint="" data-testid="field" />}</div>));
      await draw(true);
      const field = host.querySelector('[data-testid="field"]') as HTMLInputElement;
      field.focus();
      await type(field, 'G2');
      await press(field, 'Enter');
      expect(unappliedTexts()).toHaveLength(1);
      await press(field, 'Enter');
      await draw(false);
      await act(async () => answer(how === 'taken' ? 'applied' : { outcome: 'refused', reason: 'Still not.', said: false }));
      expect(unappliedTexts()).toHaveLength(kept);
      await draw(true);
      if (!kept) return;
      const again = host.querySelector('[data-testid="field"]') as HTMLInputElement;
      expect([again.value, description(again)]).toEqual(['G2', expect.stringContaining('Error: Still not.')]);
    });
  }

  it('one refused is kept where its field is read only by now, and drawn anew', async () => {
    const draw = (shown: boolean, readOnly: boolean, value = 'G1') =>
      act(async () => root.render(<div {...{ [FIELDS_OF]: 'G1' }}>{shown && <TextProperty what="field" label="ID" value={value} onCommit={refusing} errorLabel="Error" hint="" readOnly={readOnly} data-testid="field" />}</div>));
    const field = () => host.querySelector('[data-testid="field"]') as HTMLInputElement;
    await draw(true, false);
    field().focus();
    await type(field(), 'G2');
    await press(field(), 'Enter');
    await draw(true, true, 'G5');
    expect(field().value).toBe('G2');
    await draw(false, true, 'G5');
    expect(unappliedTexts()).toHaveLength(1);
    await draw(true, false);
    expect([field().value, field().getAttribute('aria-invalid')]).toEqual(['G2', 'true']);
  });
});

describe('a text taken back before it was shown (#1769)', () => {
  /** Sends "New" at revision 1, which makes revision 2, and shows revision `at` with the old text before its answer. */
  async function answered(at: number, multiline: boolean, typed?: string) {
    let answer: (outcome: TextOutcome) => void = () => {};
    const sent: string[] = [];
    const draw = (of: number, value = 'Old') =>
      act(async () =>
        root.render(
          <TextProperty what="field"
            label="Statement"
            value={value}
            of={of}
            onCommit={(text, _takes, onMade) => {
              sent.push(text);
              if (sent.length === 1) onMade(2);
              return new Promise((resolve) => (answer = resolve));
            }}
            hint=""
            multiline={multiline}
            data-testid="field"
          />,
        ),
      );
    await draw(1);
    const field = host.querySelector('[data-testid="field"]') as HTMLInputElement | HTMLTextAreaElement;
    act(() => field.focus());
    await type(field, 'New');
    await leave(field);
    act(() => field.focus());
    if (at !== 1) await draw(at);
    if (typed !== undefined) await type(field, typed);
    await act(async () => answer('applied'));
    return { field, sent, draw };
  }

  for (const multiline of [true, false]) {
    it(`is not left in the field, ${multiline ? 'prose' : 'a single line'}`, async () => {
      const { field, sent } = await answered(3, multiline);
      expect(field.value).toBe('Old');
      // Typed once more, it is sent.
      act(() => field.focus());
      await type(field, 'New');
      await leave(field);
      expect(sent).toEqual(['New', 'New']);
    });

    it(`stays while what is shown is older than it, ${multiline ? 'prose' : 'a single line'}`, async () => {
      const { field, sent, draw } = await answered(1, multiline);
      expect(field.value).toBe('New');
      await leave(field);
      expect(sent).toEqual(['New']);
      await draw(2, 'New');
      expect(field.value).toBe('New');
    });

    it(`leaves what is typed since, ${multiline ? 'prose' : 'a single line'}`, async () => {
      const { field, sent } = await answered(3, multiline, 'Newer');
      expect(field.value).toBe('Newer');
      await leave(field);
      expect(sent).toEqual(['New', 'Newer']);
    });

    it(`goes from the field as it is undone, and typed again before its answer is sent (#1812), ${multiline ? 'prose' : 'a single line'}`, async () => {
      const { field, sent, draw, answer } = await sending(multiline);
      await draw(3);
      expect(field.value).toBe('Old');
      await type(field, 'New');
      await leave(field);
      expect(sent).toEqual(['New', 'New']);
      // The first's answer, late, takes nothing from the second.
      await answer('applied');
      expect(field.value).toBe('New');
      await answer('applied');
      expect(field.value).toBe('New');
      act(() => field.focus());
      await type(field, 'x');
      await escape(field);
      expect(field.value).toBe('New');
      await leave(field);
      expect(sent).toEqual(['New', 'New']);
    });

    it(`undone and typed again, the last answered first, stays (#1812), ${multiline ? 'prose' : 'a single line'}`, async () => {
      const { field, draw, answer } = await sending(multiline);
      await draw(3);
      await type(field, 'New');
      await leave(field);
      await answer('applied', 1);
      await answer('applied', 0);
      expect(field.value).toBe('New');
    });

    it(`undone as its panel is closed, does not come back with it (#1812), ${multiline ? 'prose' : 'a single line'}`, async () => {
      const { sent, draw, answer } = await sending(multiline);
      await draw(3);
      await act(async () => root.render(<div />));
      await draw(3);
      const field = host.querySelector('[data-testid="field"]') as HTMLInputElement;
      expect(field.value).toBe('Old');
      act(() => field.focus());
      await leave(field);
      await answer('applied');
      expect(field.value).toBe('Old');
      expect(sent).toEqual(['New']);
    });

    it(`undone, does not come back as the text sent after it is refused with its panel closed (#1812), ${multiline ? 'prose' : 'a single line'}`, async () => {
      for (const reopened of ['after', 'before'] as const) {
        await act(async () => root.render(<div />));
        fileShown();
        const { field, sent, draw, answer } = await sending(multiline);
        await draw(3);
        await type(field, 'C');
        await press(field, 'Enter');
        await act(async () => root.render(<div />));
        if (reopened === 'after') await answer('refused', 1);
        await draw(3);
        if (reopened === 'before') await answer('refused', 1);
        const again = host.querySelector('[data-testid="field"]') as HTMLInputElement;
        // What was refused is kept, marked.
        expect(again.value, reopened).toBe('C');
        act(() => again.focus());
        await leave(again);
        expect(sent, reopened).toEqual(['New', 'C']);
      }
    });

    it(`is not taken for an earlier text that reads the same (#1812), ${multiline ? 'prose' : 'a single line'}`, async () => {
      const { field, sent, draw, answer } = await sending(multiline, 5);
      await draw(3, 'New');
      await draw(4);
      expect(field.value).toBe('New');
      await answer('applied');
      act(() => field.focus());
      await type(field, 'x');
      await escape(field);
      expect(field.value).toBe('New');
      await leave(field);
      expect(sent).toEqual(['New']);
    });

    it(`with another sent after it, is not taken for an earlier text that reads the same (#1812), ${multiline ? 'prose' : 'a single line'}`, async () => {
      const { field, draw, answer } = await sending(multiline, 5, false);
      await type(field, 'Newer');
      await press(field, 'Enter');
      await draw(3, 'New');
      expect(field.value).toBe('Newer');
      await draw(4);
      await answer('applied');
      await answer('refused');
      act(() => field.focus());
      await type(field, 'x');
      await escape(field);
      expect(field.value).toBe('New');
    });

    it(`stays, applied, as an older answer is shown after it (#1812), ${multiline ? 'prose' : 'a single line'}`, async () => {
      const { field, sent, draw, answer } = await sending(multiline, 5);
      await answer('applied');
      await draw(4);
      expect(field.value).toBe('New');
      await type(field, 'Newer');
      await escape(field);
      expect(field.value).toBe('New');
      await leave(field);
      expect(sent).toEqual(['New']);
      // Shown, and then taken back, it is followed.
      await draw(5, 'New');
      await draw(6);
      expect(field.value).toBe('Old');
      // Older with another text too.
      act(() => field.focus());
      await type(field, 'New');
      await leave(field);
      await draw(8, 'Third');
      expect(field.value).toBe('New');
      await answer('applied');
      await draw(9, 'Third');
      expect(field.value).toBe('New');
      act(() => field.focus());
      await type(field, 'x');
      await escape(field);
      expect(field.value).toBe('New');
      await leave(field);
      expect(sent).toEqual(['New', 'New']);
    });

    it(`and drawn anew over the older answer, is there still (#1812), ${multiline ? 'prose' : 'a single line'}`, async () => {
      const { draw, answer } = await sending(multiline, 5);
      await answer('applied');
      await draw(4, 'Old', 'again');
      expect((host.querySelector('[data-testid="field"]') as HTMLInputElement).value).toBe('New');
    });
  }

  /** Sends "New" at revision 1, whose edit makes `made`, and leaves its answer to the test. */
  async function sending(multiline: boolean, made = 2, laterTold = true) {
    // One for each text sent; without `at`, the first not answered is.
    const answers: ((outcome: TextOutcome) => void)[] = [];
    let next = 0;
    const sent: string[] = [];
    const draw = (of: number, value = 'Old', key = 'one') =>
      act(async () =>
        root.render(
          <div {...{ [FIELDS_OF]: 'G1' }}>
            <TextProperty what="field"
              key={key}
              label="Statement"
              value={value}
              of={of}
              onCommit={(text, _takes, onMade) => {
                sent.push(text);
                if (sent.length === 1) onMade(made);
                else if (laterTold) onMade(made + 5);
                return new Promise((resolve) => void answers.push(resolve));
              }}
              hint=""
              multiline={multiline}
              data-testid="field"
            />
          </div>,
        ),
      );
    await draw(1);
    const field = host.querySelector('[data-testid="field"]') as HTMLInputElement | HTMLTextAreaElement;
    act(() => field.focus());
    await type(field, 'New');
    await press(field, 'Enter');
    return { field, sent, draw, answer: (outcome: TextOutcome, at = next++) => act(async () => answers[at]!(outcome)) };
  }
});

describe('a field seen, for a refusal said beside it (#1300)', () => {
  /** An input two levels inside a box with `name`=`value`, on the page. */
  function inside(name: string | null, value = '') {
    const box = document.createElement('div');
    if (name) box.setAttribute(name, value);
    const middle = document.createElement('div');
    const input = document.createElement('input');
    middle.append(input);
    box.append(middle);
    host.append(box);
    return input;
  }

  it('is not seen in a closed section, an inert or aria-hidden part, or off the page', () => {
    for (const [name, value] of [['hidden', 'until-found'], ['hidden', ''], ['inert', ''], ['aria-hidden', 'true']]) {
      expect(shown(inside(name, value)), `${name}="${value}"`).toBe(false);
    }
    expect(shown(inside(null))).toBe(true);
    expect(shown(document.createElement('input'))).toBe(false);
    expect(shown(null)).toBe(false);
    host.replaceChildren();
  });
});
