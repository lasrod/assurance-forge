// @vitest-environment happy-dom
import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { translate, type MessageKey } from '../i18n/messages';
import { WhatsNewDialog } from './WhatsNewDialog';
import { isChangelog, type Changelog, type Release } from './whatsNew';

let host: HTMLElement;
let root: Root;
beforeEach(() => {
  host = document.createElement('div');
  document.body.append(host);
  root = createRoot(host);
});
afterEach(() => {
  act(() => root.unmount());
  host.remove();
  vi.unstubAllGlobals();
});

const text = (value: string) => ({ type: 'text' as const, text: value });
const NEXT: Release = { version: '', date: '', about: [], groups: [{ name: 'Added', entries: [[text('A next thing.')]] }] };
const NEWEST: Release = {
  version: '0.6.0',
  date: '2026-12-23',
  about: [[text('What it is.')]],
  groups: [{ name: 'Fixed', entries: [[{ type: 'strong', parts: [text('A lead')] }, text(' that goes on <img src=x onerror=alert(1)> ('), { type: 'link', text: '#12', href: 'https://github.com/lasrod/assurance-forge/issues/12' }, text(').')]] }],
};
const OLDER: Release = { version: '0.5.0', date: '2026-12-22', about: [], groups: [] };

/** Draws the dialog over a build that answers `answers`, one after another, null for none. */
async function shown(answers: (Changelog | null)[], language: 'en' | 'ja' = 'en') {
  // Whether the site has another build cannot be asked either.
  vi.stubGlobal('fetch', () => Promise.reject(new Error('offline')));
  const ask = vi.fn(() => {
    const answer = answers.shift() ?? null;
    return answer ? Promise.resolve(answer) : Promise.reject(new Error('offline'));
  });
  const draw = (open: boolean) =>
    act(async () => {
      root.render(<WhatsNewDialog open={open} t={(key: MessageKey, values) => translate(language, key, values)} link={() => ({})} ask={ask} onClose={() => {}} />);
      await new Promise((resolve) => setTimeout(resolve, 20));
    });
  await draw(true);
  return { draw, ask };
}
const headers = () => [...document.querySelectorAll<HTMLElement>('[data-testid="whats-new"] [aria-expanded]')].map((button) => [document.getElementById(button.getAttribute('aria-labelledby') ?? '')?.textContent ?? button.textContent, button.getAttribute('aria-expanded')]);

describe('What’s New (#1577)', () => {
  it('opens the first release and closes those before, and draws an entry as text', async () => {
    await shown([{ releases: [NEWEST, OLDER] }]);
    expect(headers()).toEqual([['0.6.0 · 2026-12-23', 'true'], ['0.5.0 · 2026-12-22', 'false']]);
    const entry = document.querySelector('[data-testid="whats-new"] li')!;
    expect(entry.textContent).toContain('A lead that goes on <img src=x onerror=alert(1)> (#12');
    expect(entry.querySelector('img')).toBeNull();
    expect(entry.querySelector('strong')!.textContent).toBe('A lead');
    expect(entry.querySelector('a')!.getAttribute('href')).toBe('https://github.com/lasrod/assurance-forge/issues/12');
  });

  it('puts what is not yet released first, its own words translated and the changelog’s marked English', async () => {
    await shown([{ releases: [NEXT, NEWEST] }], 'ja');
    expect(headers()).toEqual([['未リリース', 'true'], ['0.6.0 · 2026-12-23', 'false']]);
    expect(document.querySelector('[data-testid="whats-new"] h4')!.textContent).toBe('追加 · 1');
    expect(document.querySelector('[data-testid="whats-new"] li [lang="en"]')!.textContent).toBe('A next thing.');
  });

  it('says that it could not be read, asks again when opened again, and then no more', async () => {
    const { draw, ask } = await shown([null, { releases: [NEWEST] }]);
    expect(document.querySelector('[data-testid="whats-new"] [role="status"]')!.textContent).toBe('The changelog could not be read.');
    await draw(false);
    await draw(true);
    expect(headers()).toHaveLength(1);
    await draw(false);
    await draw(true);
    expect(ask).toHaveBeenCalledTimes(2);
  });

  it('is fetched once a session, and again only where it did not come', async () => {
    vi.resetModules();
    const { changelog } = await import('./whatsNew');
    const answers = [() => Promise.reject(new Error('offline')), () => Promise.resolve(new Response('{}')), () => Promise.resolve(new Response(JSON.stringify({ releases: [NEWEST] })))];
    const fetched = vi.fn<(url: URL, init?: RequestInit) => Promise<Response>>(() => answers.shift()!());
    vi.stubGlobal('fetch', fetched);
    await expect(changelog()).rejects.toThrow('offline');
    await expect(changelog()).rejects.toThrow('not a changelog');
    expect(await changelog()).toEqual({ releases: [NEWEST] });
    expect(await changelog()).toEqual({ releases: [NEWEST] });
    expect(fetched).toHaveBeenCalledTimes(3);
    // Each with a time limit: a connection that never answers is a failure too.
    expect(fetched.mock.calls.every(([, init]) => init?.signal instanceof AbortSignal)).toBe(true);
    expect(String(fetched.mock.calls[0]![0])).toMatch(/\/changelog\.json$/);
  });

  it('takes no other shape for a changelog', () => {
    expect(isChangelog({ releases: [NEXT, NEWEST, OLDER] })).toBe(true);
    for (const other of [null, {}, { releases: [] }, { releases: [{ ...NEWEST, groups: [{ name: 'Odd', entries: [] }] }] }, { releases: [{ ...NEWEST, about: [[{ type: 'html', text: '<b>' }]] }] }]) expect(isChangelog(other)).toBe(false);
  });
});
