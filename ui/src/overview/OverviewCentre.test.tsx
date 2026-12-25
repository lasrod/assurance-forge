// @vitest-environment happy-dom
// The overview as a part of the workspace: not shown, it asks the core
// nothing at any revision; and what was made of a change file is not kept
// for the next one opened.
import { act, createRef } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import type { Core } from '../core/Core';
import type { CentreViewActions } from '../shared/centreView';
import { OverviewCentre } from './OverviewCentre';
import type { OverviewViewProps } from './OverviewView';
import { overview } from './view';

const drawn = vi.hoisted(() => ({ props: null as unknown }));
vi.mock('./OverviewView', () => ({
  OverviewView: (props: unknown) => {
    drawn.props = props;
    return <p>overview</p>;
  },
}));
const change = () => (drawn.props as OverviewViewProps).change;

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
let root: Root;
let host: HTMLElement;
beforeEach(() => {
  vi.clearAllMocks();
  held.answer = true;
  host = document.body.appendChild(document.createElement('div'));
  root = createRoot(host);
  drawn.props = null;
});
afterEach(() => {
  act(() => root.unmount());
  host.remove();
});

const impact = { reports: [], noReport: [], elsewhere: [] };
const asked = { overview: vi.fn(async () => ({ revision: 1 })), changeImpact: vi.fn(async () => impact), openChangesDialog: vi.fn(async () => ({ result: 'opened' })) };
const core = asked as unknown as Core;
const actions = createRef<CentreViewActions>();
const showItself = vi.fn();
/** Whether the core holds what was chosen, and what was read of it. */
const held = { answer: true };
const open = vi.fn(async (read: (on: Core) => Promise<unknown>) => {
  await read(core);
  return held.answer;
});
const close = vi.fn(async () => {});

async function show(props: { shown: boolean; version: string }) {
  const nothing = async () => null;
  await act(async () =>
    root.render(
      <OverviewCentre
        core={core}
        actions={actions}
        show={showItself}
        language="en"
        selected={null}
        title="Case"
        outline={[]}
        descriptions={[]}
        packages={[]}
        select={() => {}}
        holds={() => {}}
        showElement={() => {}}
        showModule={() => {}}
        openPanel={() => {}}
        review={{ suggestions: undefined, decide: nothing, undecide: nothing, accept: nothing, dismiss: nothing, recordedAs: null, recordedName: null, ask: null, unopened: null }}
        changeFile={{ open, close }}
        {...props}
      />,
    ),
  );
}
/** Review ▸ Open Change File…, as App calls what an entry's action names. */
const openChanges = () => act(async () => actions.current![overview.entries![0].action]());

test('not shown, it draws nothing and asks the core nothing, at any revision', async () => {
  await show({ shown: false, version: '1' });
  await openChanges();
  await show({ shown: false, version: '2' });
  expect(host.textContent).toBe('');
  expect(asked.overview).not.toHaveBeenCalled();
  expect(asked.changeImpact).not.toHaveBeenCalled();
});

test('its entry shows it once a change file is held, and not when none was chosen or it was refused', async () => {
  await show({ shown: false, version: '1' });
  held.answer = false;
  await openChanges();
  expect(asked.openChangesDialog).toHaveBeenCalledOnce();
  expect(showItself).not.toHaveBeenCalled();
  held.answer = true;
  await openChanges();
  expect(showItself).toHaveBeenCalledOnce();
});

test('in a browser its entry presses the file chooser at once, while it is hidden too', async () => {
  await show({ shown: false, version: '1' });
  const pressed = vi.spyOn(host.querySelector('input')!, 'click').mockImplementation(() => {});
  const dialog = asked.openChangesDialog;
  Object.assign(asked, { openChangesDialog: null });
  // Within the press itself: a browser opens no file dialog later.
  actions.current![overview.entries![0].action]();
  Object.assign(asked, { openChangesDialog: dialog });
  expect(pressed).toHaveBeenCalledOnce();
  // The same chooser once shown: a dialog open meanwhile still answers.
  const chooser = host.querySelector('input');
  await show({ shown: true, version: '1' });
  expect(host.querySelector('input')).toBe(chooser);
});

test('what was made of a change file is kept while the diagram is shown, and not for the next one', async () => {
  await show({ shown: true, version: '1' });
  expect(change()).toBeNull();
  await openChanges();
  const lookAt = () =>
    act(() => {
      change()!.onOpen('report');
      change()!.deciding.onDraft('question', 'a reason');
      change()!.onShown('review');
    });
  const startsAnew = () => {
    expect(change()!.opened.size).toBe(0);
    expect(change()!.deciding.drafts.size).toBe(0);
    expect(change()!.shown).toBe('change');
  };
  lookAt();
  await show({ shown: false, version: '1' });
  await show({ shown: true, version: '1' });
  expect([...change()!.opened]).toEqual(['report']);
  expect(change()!.deciding.drafts.get('question')).toBe('a reason');
  expect(change()!.shown).toBe('review');
  // Another in its place.
  await openChanges();
  startsAnew();
  lookAt();
  // Closed, and one opened again: counted from 1 as the first was.
  await act(async () => change()!.onClose());
  expect(close).toHaveBeenCalledOnce();
  expect(change()).toBeNull();
  await openChanges();
  startsAnew();
});
