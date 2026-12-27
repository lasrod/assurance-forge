// @vitest-environment happy-dom
//
// The question of the reviews the browser keeps from Save: one, or a list to
// open one of or discard any (#1821).

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { translate } from '../i18n/messages';
import { ReportWaitingDialog } from './ReportWaitingDialog';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let root: Root;
let place: HTMLElement;
const onOpen = vi.fn<(id: string) => void>();
const onDiscard = vi.fn<(id: string) => void>();

beforeEach(() => {
  place = document.body.appendChild(document.createElement('div'));
  root = createRoot(place);
  vi.clearAllMocks();
});
afterEach(async () => {
  await act(async () => root.unmount());
  place.remove();
});

const all = ['c', 'b', 'a'].map((id, n) => ({ id, time: `12:0${3 - n}` }));
const show = (kept: typeof all, language: 'en' | 'ja' = 'en') =>
  act(async () =>
    root.render(
      <ReportWaitingDialog
        name={kept.length > 0 ? 'case.sacm' : null}
        kept={kept}
        t={(key, values) => translate(language, key, values)}
        onOpen={onOpen}
        onDiscard={onDiscard}
      />,
    ),
  );
const by = (id: string) => document.querySelector<HTMLElement>(`[data-testid="${id}"]`);
const radios = () => [...document.querySelectorAll<HTMLInputElement>('input[type="radio"]')];
const chosen = () => radios().findIndex((each) => each.checked);
const press = (id: string) => act(async () => by(id)!.click());

describe('the question of the reviews kept from Save', () => {
  it('asks of one as before, with no list', async () => {
    await show(all.slice(0, 1));
    expect(by('report-waiting')?.textContent).toBe('The review saved 12:03 may not have been downloaded.');
    expect(radios()).toEqual([]);
    await press('report-waiting-open');
    expect(onOpen.mock.calls).toEqual([['c']]);
  });

  it('lists several by their times, the newest chosen, and opens the one chosen', async () => {
    await show(all);
    expect(by('report-waiting-list')?.textContent).toBe('The reviews saved at these times may not have been downloaded:12:0312:0212:01');
    expect(chosen()).toBe(0);
    await act(async () => radios()[2]!.click());
    expect(chosen()).toBe(2);
    await press('report-waiting-open');
    expect(onOpen.mock.calls).toEqual([['a']]);
    expect(onDiscard).not.toHaveBeenCalled();
  });

  it('discards the one chosen, then has the next chosen and focused, down to the last', async () => {
    await show(all);
    await act(async () => radios()[1]!.click());
    await press('report-waiting-discard');
    expect(onDiscard.mock.calls).toEqual([['b']]);
    await show([all[0]!, all[2]!]);
    expect(chosen()).toBe(1);
    expect(document.activeElement).toBe(radios()[1]);
    await press('report-waiting-discard');
    await show([all[0]!]);
    expect(radios()).toHaveLength(1);
    expect(document.activeElement).toBe(radios()[0]);
    await press('report-waiting-discard');
    expect(onDiscard.mock.calls.map(([id]) => id)).toEqual(['b', 'a', 'c']);
    await show([]);
    // The next opening's one is asked of as one.
    await show(all.slice(2));
    expect(radios()).toEqual([]);
  });

  it('asks in Japanese', async () => {
    await show(all, 'ja');
    expect(by('report-waiting-list')?.textContent).toContain('ダウンロードされていない可能性があります');
    expect(document.querySelector('[role="alertdialog"]')?.textContent).toContain('case.sacm のレビューのどれかを開きますか？');
  });
});
