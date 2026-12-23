// @vitest-environment happy-dom
//
// The startup splash (#1110): what it says in each state, and that it takes
// over from the splash index.html draws without a visible change: the same
// elements with the same classes, and the same words as public/splash.js
// gives that one before the messages arrive.

import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { SPLASH_FADE_FALLBACK_MS, StartupSplash, splashView, type StartFailure } from './StartupSplash';
import { startCause } from '../core/startCause';
import { STALL_LOADING_MS, createStartProgress, type StartProgress } from '../core/startProgress';
import { translate, type Language, type MessageKey } from '../i18n/messages';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const ui = resolve(__dirname, '../..');
const tOf = (language: Language) => (key: MessageKey, values?: Record<string, string | number>) => translate(language, key, values, false);
const t = tOf('en');

/** Each element shown, as its tag and classes, in document order; hidden ones and visually hidden ones left out. */
function shape(element: Element): string[] {
  if (element.hasAttribute('hidden') || element.classList.contains('af-visually-hidden')) return [];
  const classes = [...element.classList].sort().join('.');
  const own = `${element.tagName.toLowerCase()}${classes ? `.${classes}` : ''}`;
  return [own, ...[...element.children].flatMap(shape)];
}

/** The splash index.html draws, put in the document as the page has it. */
function staticSplash(): HTMLElement {
  // The body's splash alone, as the page has it: not the head, whose stylesheet the test cannot load.
  const html = readFileSync(resolve(ui, 'index.html'), 'utf8');
  const from = html.indexOf('<div id="af-splash"');
  const to = html.indexOf('<div id="root"');
  expect(from).toBeGreaterThan(0);
  expect(to).toBeGreaterThan(from);
  const parsed = new DOMParser().parseFromString(html.slice(from, to), 'text/html');
  document.body.replaceChildren(document.importNode(parsed.getElementById('af-splash')!, true));
  const root = document.createElement('div');
  root.id = 'root';
  root.inert = true;
  root.setAttribute('aria-busy', 'true');
  document.body.append(root);
  return document.getElementById('af-splash')!;
}

describe('what the splash says', () => {
  const two = () => createStartProgress({ core: 100, font: 300 }, () => 0);

  it('loads with a percentage, then starts with none', () => {
    const progress = two();
    progress.read('core', 100);
    expect(splashView(progress.snapshot(), null, false, t)).toEqual({ phase: 'loading', label: 'Loading', value: 25, detail: null, next: null, reload: false });
    progress.done('core');
    progress.done('font');
    expect(splashView(progress.snapshot(), null, false, t)).toEqual({ phase: 'starting', label: 'Starting…', value: null, detail: null, next: null, reload: false });
  });

  it('says nothing moves and offers a reload once stalled', () => {
    expect(splashView(two().snapshot(), null, true, t)).toMatchObject({ phase: 'loading', detail: 'No progress.', reload: true });
  });

  it('says why the desktop application’s start failed, and offers a reload', () => {
    const failed = (failure: StartFailure) => splashView(two().snapshot(), failure, false, t);
    expect(failed({ code: 'core', detail: '' })).toMatchObject({ phase: 'failed', label: 'Assurance Forge did not start', next: null, reload: true });
    expect(failed({ code: 'font-missing', detail: '/assets/a.ttf' }).detail).toBe('Error: a font file could not be loaded.');
    expect(failed({ code: 'font-unreadable', detail: 'JapaneseRegular' }).detail).toBe('Error: a font file could not be read (JapaneseRegular).');
    expect(failed({ code: 'core', detail: '' }).detail).toBe('Error: the core did not start.');
  });

  it('says what was seen in the browser and what to do, the download before the start that failed for want of it (#1382)', () => {
    const progress = two();
    progress.fail(startCause('AF-START-001', { status: 404 }));
    const failure = { code: 'core', detail: '', cause: startCause('AF-START-007') };
    const missing = 'The server does not have a file the application needs.';
    expect(splashView(progress.snapshot(), failure, false, t)).toMatchObject({ detail: missing, next: expect.stringMatching(/^Reload the page\. If that/) });
    // That the site was updated is said only when it was seen.
    expect(splashView(progress.snapshot(), failure, false, t, true)).toMatchObject({ detail: missing, next: expect.stringContaining('has been updated') });
    expect(splashView(two().snapshot(), failure, false, t).detail).toBe('The application was loaded but did not start.');
  });

  it('says it in Japanese', () => {
    expect(splashView(two().snapshot(), null, true, tOf('ja'))).toMatchObject({ label: '読み込み中', detail: '進んでいません。' });
  });
});

describe('the words before the messages arrive', () => {
  it('are the messages’ own, in English and in Japanese', () => {
    const script = readFileSync(resolve(ui, 'public/splash.js'), 'utf8');
    for (const language of ['en', 'ja'] as const) {
      const line = new RegExp(`${language}: \\{ loading: '([^']*)', stalled: '([^']*)', reload: '([^']*)', failed: '([^']*)', script: '([^']*)', next: '([^']*)' \\}`).exec(script);
      expect(line, language).not.toBeNull();
      const say = tOf(language);
      expect(line!.slice(1)).toEqual([say('startupLoading'), say('startupStalled'), say('startupReload'), say('startupFailed'), say('startupScript'), say('startupNextCode')]);
    }
  });
});

describe('StartupSplash', () => {
  let host: HTMLDivElement;
  let root: Root;
  let progress: StartProgress;
  beforeEach(() => {
    vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout', 'performance'] });
    progress = createStartProgress({ core: 100 });
  });
  afterEach(() => {
    act(() => root.unmount());
    host.remove();
    vi.useRealTimers();
  });

  function show(props: { ready?: boolean; failure?: StartFailure | null; language?: Language } = {}) {
    act(() =>
      root.render(
        <StartupSplash
          progress={progress}
          ready={props.ready ?? false}
          failure={props.failure ?? null}
          t={tOf(props.language ?? 'en')}
          language={props.language ?? 'en'}
          theme={undefined}
          page={document.getElementById('root')}
        />,
      ),
    );
  }

  function mount() {
    const fromHtml = staticSplash();
    host = document.createElement('div');
    document.body.append(host);
    root = createRoot(host);
    return fromHtml;
  }

  /** A progress bar's name, from what names it. */
  const nameOf = (bar: Element) =>
    bar
      .getAttribute('aria-labelledby')!
      .split(' ')
      .map((id) => document.getElementById(id)!.textContent)
      .join(' ');

  it('draws what index.html drew, and takes its place', () => {
    const fromHtml = mount();
    const drawn = shape(fromHtml);
    // Its bar named as this one names it: by the label public/splash.js fills.
    fromHtml.querySelector('.datum-progress-label')!.textContent = 'Loading';
    const named = nameOf(fromHtml.querySelector('[role=progressbar]')!);
    show();
    expect(nameOf(host.querySelector('[role=progressbar]')!)).toBe(named);
    expect(document.getElementById('af-splash')).toBeNull();
    const splash = host.querySelector('.af-splash')!;
    expect(shape(splash)).toEqual(drawn);
    expect(splash.querySelector('.datum-progress-label')!.textContent).toBe('Loading');
  });

  it('shows the bytes as they arrive', () => {
    mount();
    show();
    act(() => progress.read('core', 40));
    expect(host.querySelector('[role=progressbar]')!.getAttribute('aria-valuenow')).toBe('40');
    expect(host.querySelector('.datum-progress-value')!.textContent).toContain('40%');
  });

  it('offers a reload after a while with no progress, and moves no focus', () => {
    mount();
    show();
    expect(host.querySelector('[data-testid=startup-reload]')).toBeNull();
    act(() => void vi.advanceTimersByTime(STALL_LOADING_MS));
    expect(host.querySelector('[data-testid=startup-reload]')!.textContent).toBe('Reload page');
    expect(host.querySelector('.datum-progress-detail')!.textContent).toBe('No progress.');
    expect(host.querySelector('[data-testid=startup-said]')!.textContent).toBe('No progress.');
    expect(document.activeElement).toBe(document.body);
    // Bytes again: it moves on.
    act(() => progress.read('core', 50));
    expect(host.querySelector('[data-testid=startup-reload]')).toBeNull();
  });

  it('says a failure, and puts focus on Reload', () => {
    mount();
    show({ failure: { code: 'core', detail: '' } });
    const splash = host.querySelector('.af-splash')!;
    expect(splash.getAttribute('data-phase')).toBe('failed');
    expect(host.querySelector('[role=alert]')!.textContent).toBe('Assurance Forge did not start Error: the core did not start.');
    expect(document.activeElement).toBe(host.querySelector('[data-testid=startup-reload]'));
    // No bar: how far the download had come is not what failed.
    expect(host.querySelector('[role=progressbar]')).toBeNull();
    expect(host.querySelector('[data-testid=startup-failure]')!.textContent).toBe('Assurance Forge did not startError: the core did not start.');
    // The page under it stays inert: nothing there works without the core.
    expect(document.getElementById('root')!.inert).toBe(true);
  });

  it('stays failed once failed, ready or not', () => {
    mount();
    show({ failure: { code: 'core', detail: '' } });
    show({ ready: true });
    expect(host.querySelector('.af-splash')!.getAttribute('data-phase')).toBe('failed');
  });

  it('hands the page over as it fades, and is gone after', () => {
    mount();
    show();
    const page = document.getElementById('root')!;
    show({ ready: true });
    const splash = host.querySelector('.af-splash')!;
    expect(splash.hasAttribute('data-leaving')).toBe(true);
    expect(splash.getAttribute('aria-hidden')).toBe('true');
    expect(page.inert).toBe(false);
    expect(page.hasAttribute('aria-busy')).toBe(false);
    // Gone when its own fade ends, not when a part of it ends a transition of its own.
    act(() => void vi.advanceTimersByTime(300));
    act(() => void splash.querySelector('.datum-progress')!.dispatchEvent(new Event('transitionend', { bubbles: true })));
    expect(host.querySelector('.af-splash')).not.toBeNull();
    act(() => void splash.dispatchEvent(new Event('transitionend', { bubbles: true })));
    expect(host.querySelector('.af-splash')).toBeNull();
  });

  it('is gone after a while if its fade never says it ended', () => {
    mount();
    show();
    show({ ready: true });
    act(() => void vi.advanceTimersByTime(SPLASH_FADE_FALLBACK_MS - 1));
    expect(host.querySelector('.af-splash')).not.toBeNull();
    act(() => void vi.advanceTimersByTime(1));
    expect(host.querySelector('.af-splash')).toBeNull();
  });

  it('goes at once with reduced motion, where there is no fade to end', () => {
    vi.stubGlobal('matchMedia', (query: string) => ({ matches: query === '(prefers-reduced-motion: reduce)' }));
    try {
      mount();
      show();
      show({ ready: true });
      act(() => void vi.advanceTimersByTime(0));
      expect(host.querySelector('.af-splash')).toBeNull();
    } finally {
      vi.unstubAllGlobals();
    }
  });
});
