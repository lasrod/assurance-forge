// @vitest-environment happy-dom
// The overview as a part of the workspace: not shown, it asks the core
// nothing at any revision; and what was made of a change file is not kept
// for the next one opened.
import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import type { Core } from '../core/Core';
import { OverviewCentre } from './OverviewCentre';
import type { OverviewViewProps } from './OverviewView';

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
  host = document.body.appendChild(document.createElement('div'));
  root = createRoot(host);
  drawn.props = null;
});
afterEach(() => {
  act(() => root.unmount());
  host.remove();
});

const impact = { reports: [], noReport: [], elsewhere: [] };
const asked = { overview: vi.fn(async () => ({ revision: 1 })), changeImpact: vi.fn(async () => impact) };
const core = asked as unknown as Core;

async function show(props: { shown: boolean; version: string; changeAt: number }) {
  const nothing = async () => null;
  await act(async () =>
    root.render(
      <OverviewCentre
        core={core}
        outline={[]}
        descriptions={[]}
        packages={[]}
        title="Case"
        t={(key) => key}
        onShow={() => {}}
        onModule={() => {}}
        onProblems={() => {}}
        onAsk={null}
        unopened={null}
        onCloseChange={() => {}}
        suggestions={undefined}
        decide={nothing}
        undecide={nothing}
        accept={nothing}
        dismiss={nothing}
        client={(name) => name}
        recordedAs={null}
        time={String}
        {...props}
      />,
    ),
  );
}

test('not shown, it draws nothing and asks the core nothing, at any revision', async () => {
  asked.overview.mockClear();
  asked.changeImpact.mockClear();
  await show({ shown: false, version: '1', changeAt: 1 });
  await show({ shown: false, version: '2', changeAt: 1 });
  expect(host.textContent).toBe('');
  expect(asked.overview).not.toHaveBeenCalled();
  expect(asked.changeImpact).not.toHaveBeenCalled();
});

test('what was made of a change file is kept while the diagram is shown, and not for the next one', async () => {
  await show({ shown: true, version: '1', changeAt: 1 });
  act(() => {
    change()!.onOpen('report');
    change()!.deciding.onDraft('question', 'a reason');
    change()!.onShown('review');
  });
  await show({ shown: false, version: '1', changeAt: 1 });
  await show({ shown: true, version: '1', changeAt: 1 });
  expect([...change()!.opened]).toEqual(['report']);
  expect(change()!.deciding.drafts.get('question')).toBe('a reason');
  expect(change()!.shown).toBe('review');
  // Closed, and one opened again: counted from 1 as the first was.
  await show({ shown: true, version: '1', changeAt: 0 });
  expect(change()).toBeNull();
  await show({ shown: true, version: '1', changeAt: 1 });
  expect(change()!.opened.size).toBe(0);
  expect(change()!.deciding.drafts.size).toBe(0);
  expect(change()!.shown).toBe('change');
});
