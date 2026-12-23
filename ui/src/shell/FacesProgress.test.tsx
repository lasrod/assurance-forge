// @vitest-environment happy-dom
//
// The Japanese faces on their way after the start (#1124): shown after
// 300 ms, with their bytes, and gone once they are in.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { FacesProgress, facesFetching, useFacesShown } from './FacesProgress';
import { createStartProgress } from '../core/startProgress';
import { translate, type MessageKey } from '../i18n/messages';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const t = (key: MessageKey, values?: Record<string, string | number>) => translate('en', key, values, false);

describe('the Japanese faces on their way (#1124)', () => {
  let host: HTMLDivElement;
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

  it('is a fetch only once one has begun, until it is done or failed', () => {
    const progress = createStartProgress({ japaneseRegular: 10, japaneseSemiBold: 10 });
    const first = progress.snapshot();
    expect(facesFetching(first, first)).toBe(false);
    progress.restart();
    expect(facesFetching(progress.snapshot(), first)).toBe(true);
    progress.done('japaneseRegular');
    progress.done('japaneseSemiBold');
    expect(facesFetching(progress.snapshot(), first)).toBe(false);
    progress.restart();
    progress.fail();
    expect(facesFetching(progress.snapshot(), first)).toBe(false);
  });

  it('is shown after 300 ms on its way, with the bytes, and goes once they are in', () => {
    const progress = createStartProgress({ japaneseRegular: 100, japaneseSemiBold: 100 });
    function Shown() {
      const { shown, value } = useFacesShown(progress);
      return shown ? <FacesProgress value={value} t={t} /> : null;
    }
    act(() => root.render(<Shown />));
    const shown = () => host.querySelector('[data-testid="faces-progress"]');
    expect(shown()).toBeNull();
    act(() => {
      progress.restart();
      progress.read('japaneseRegular', 50);
    });
    expect(shown()).toBeNull();
    act(() => vi.advanceTimersByTime(300));
    expect(shown()?.textContent).toContain('Loading the Japanese fonts…');
    expect(host.querySelector('[role="progressbar"]')?.getAttribute('aria-valuenow')).toBe('25');
    act(() => {
      progress.done('japaneseRegular');
      progress.done('japaneseSemiBold');
    });
    expect(shown()).toBeNull();
  });
});
