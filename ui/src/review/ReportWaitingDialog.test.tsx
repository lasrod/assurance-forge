// @vitest-environment happy-dom
//
// The question of the reviews the browser keeps from Save: one, or a list to
// open one of or discard any (#1821).

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { translate } from '../i18n/messages';
import { SETTLES } from '../shell/discardOnce';
import { ReportWaitingDialog } from './ReportWaitingDialog';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let root: Root;
let place: HTMLElement;
const onOpen = vi.fn<(id: string) => void>();
const onDiscard = vi.fn<(id: string) => void>();
const onLater = vi.fn<() => void>();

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
const show = (kept: typeof all, language: 'en' | 'ja' = 'en', failed = 0) =>
  act(async () =>
    root.render(
      <ReportWaitingDialog
        name={kept.length > 0 ? 'case.sacm' : null}
        kept={kept}
        failed={failed}
        t={(key, values) => translate(language, key, values)}
        onOpen={onOpen}
        onDiscard={onDiscard}
        onLater={onLater}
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
    expect(by('report-waiting-list')?.textContent).toBe('Reviews keptSaved12:0312:0212:01');
    // Described by its sentence, not by the whole list; the list has a name of its own.
    const asked = document.querySelector('[role="alertdialog"]')!;
    expect(document.getElementById(asked.getAttribute('aria-describedby')!)?.textContent).toBe('These reviews may not have been downloaded.');
    const list = document.querySelector('[role="radiogroup"]')!;
    expect(document.getElementById(list.getAttribute('aria-labelledby')!)?.textContent).toBe('Reviews kept');
    expect(by('report-waiting-discard')?.textContent).toBe('Discard chosen');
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
    // The words are of the one left.
    expect(document.querySelector('[role="alertdialog"]')?.textContent).toContain('Open the review of case.sacm?');
    expect(by('report-waiting')?.textContent).toBe('The review saved 12:03 may not have been downloaded.');
    expect(by('report-waiting-discard')?.textContent).toBe('Discard');
    expect(radios()).toHaveLength(1);
    expect(document.activeElement).toBe(radios()[0]);
    await press('report-waiting-discard');
    expect(onDiscard.mock.calls.map(([id]) => id)).toEqual(['b', 'a', 'c']);
    await show([]);
    // The next opening's one is asked of as one.
    await show(all.slice(2));
    expect(radios()).toEqual([]);
  });

  it.each([
    ['one', all.slice(0, 1), 'Discard'],
    ['several', all, 'Discard chosen'],
  ])('answers Not now, by its button and by Escape, for %s', async (_, kept, discard) => {
    await show(kept);
    const buttons = [...document.querySelectorAll('[role="alertdialog"] button')].map((each) => each.textContent);
    expect(buttons).toEqual([discard, 'Not now', 'Open it']);
    await press('report-waiting-later');
    expect(onLater).toHaveBeenCalledTimes(1);
    await act(async () => void document.activeElement!.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true })));
    expect(onLater).toHaveBeenCalledTimes(2);
    expect(onOpen).not.toHaveBeenCalled();
    expect(onDiscard).not.toHaveBeenCalled();
  });

  it('keeps the one chosen until it is gone, and says beside the buttons that it could not be discarded', async () => {
    await show(all);
    await act(async () => radios()[1]!.click());
    expect(by('report-waiting-result')?.textContent).toBe('');
    await press('report-waiting-discard');
    expect(radios()).toHaveLength(3);
    expect(chosen()).toBe(1);
    await show(all, 'en', 1);
    expect(chosen()).toBe(1);
    expect(by('report-waiting-result')?.getAttribute('role')).toBe('status');
    expect(by('report-waiting-result')?.textContent).toBe('The review could not be discarded.');
  });

  it('starts at the newest again when it is asked another time', async () => {
    await show(all);
    await act(async () => radios()[2]!.click());
    await press('report-waiting-open');
    await show([]);
    await show(all);
    expect(chosen()).toBe(0);
  });

  it('takes no second press for the row that comes after one discarded', async () => {
    let now = 5_000;
    const clock = vi.spyOn(performance, 'now').mockImplementation(() => now);
    const click = (count: number) => act(async () => void by('report-waiting-discard')!.dispatchEvent(new MouseEvent('click', { bubbles: true, detail: count })));
    await show(all);
    now += SETTLES;
    await click(1);
    await show(all.slice(1));
    await click(2);
    now += SETTLES - 1;
    await click(1);
    expect(onDiscard.mock.calls).toEqual([['c']]);
    now += 1;
    await click(1);
    expect(onDiscard.mock.calls).toEqual([['c'], ['b']]);
    clock.mockRestore();
  });

  it('takes no second press of a Discard for Not now either, and waits for no other answer after it', async () => {
    let now = 50_000;
    const clock = vi.spyOn(performance, 'now').mockImplementation(() => now);
    const click = (id: string, count = 1) => act(async () => void by(id)!.dispatchEvent(new MouseEvent('click', { bubbles: true, detail: count })));
    await show(all);
    now += SETTLES;
    await click('report-waiting-discard');
    await show(all.slice(1));
    now += SETTLES - 1;
    await click('report-waiting-later');
    await click('report-waiting-later', 2);
    expect(onLater).not.toHaveBeenCalled();
    // The keyboard's press has no count, and waits for nothing.
    await press('report-waiting-later');
    now += 1;
    await click('report-waiting-later');
    expect(onLater).toHaveBeenCalledTimes(2);
    clock.mockRestore();
  });

  it('asks in Japanese', async () => {
    await show(all, 'ja');
    expect(by('report-waiting')?.textContent).toContain('ダウンロードされていない可能性があります');
    expect(by('report-waiting-discard')?.textContent).toBe('選択したものを破棄');
    expect(by('report-waiting-later')?.textContent).toBe('今はしない');
    expect(document.querySelector('[role="alertdialog"]')?.textContent).toContain('case.sacm のレビューのどれかを開きますか？');
  });
});
