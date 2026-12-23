import { describe, expect, it, vi } from 'vitest';
import { SITE_BUILD_MS, siteBuild, updated } from '../core/siteBuild';
import { answerCause, errorOf, fileOf, startCause } from '../core/startCause';
import { createStartProgress } from '../core/startProgress';
import { advice, startDetails } from './startDetails';

const A = 'a'.repeat(40);
const B = 'b'.repeat(40);
const page = { version: '0.6.0', channel: 'release', commit: A, date: '2026-12-23' } as const;

describe('what is kept of a failure', () => {
  it('is a file’s own name, with no host, query or fragment', () => {
    expect(fileOf('https://user:pw@app.example/x/core-1a.wasm?token=secret#me')).toBe('core-1a.wasm');
    expect(fileOf('/assets/face.ttf')).toBe('face.ttf');
    expect(fileOf('https://app.example/')).toBeNull();
  });

  it('is an error’s name, never its message', () => {
    expect(errorOf(new TypeError('at C:/Users/me/case.sacm'))).toBe('TypeError');
    expect(errorOf('text')).toBeNull();
    expect(errorOf(Object.assign(new Error('x'), { name: 'a b' }))).toBeNull();
  });

  it('takes a file for a file, and a page for none', () => {
    expect(answerCause('/a.wasm', new Response('x', { headers: { 'content-type': 'application/wasm' } }))).toBeNull();
    expect(answerCause('/a.wasm', new Response('x', { headers: { 'content-type': 'Text/HTML' } }))?.code).toBe('AF-START-004');
  });
});

describe('what to do', () => {
  const next = (code: Parameters<typeof startCause>[0], status: number | null = null, siteUpdated = false) => advice(startCause(code, { status }), siteUpdated).next;
  it('names an update only where one was seen, and only for files that could have gone with it', () => {
    expect(next('AF-START-001', 404)).toBe('startupNextReload');
    expect(next('AF-START-001', 404, true)).toBe('startupNextUpdated');
    expect(next('AF-START-005', null, true)).toBe('startupNextUpdated');
    expect(next('AF-START-001', 403, true)).toBe('startupNextNetwork');
    expect(next('AF-START-001', 503)).toBe('startupNextWait');
    expect(next('AF-START-004')).toBe('startupNextNetwork');
    expect(next('AF-START-006')).toBe('startupNextBrowser');
  });
});

describe('the site’s build', () => {
  const says = (value: unknown, status = 200) => siteBuild((async () => new Response(JSON.stringify(value), { status })) as typeof fetch);
  it('is read as a build’s, or not at all', async () => {
    const now = await says({ version: '0.6.1', commit: B, date: '2027-01-02', product: 'x' });
    expect(now).toEqual({ version: '0.6.1', commit: B, date: '2027-01-02' });
    expect(updated(now, page)).toBe(true);
    expect(updated(await says({ version: '0.6.0', commit: A, date: '2026-12-23' }), page)).toBe(false);
    expect(await says({ version: '<b>', commit: B })).toBeNull();
    expect(await says({ version: '1', commit: B }, 503)).toBeNull();
    expect(await says(null)).toBeNull();
    expect(updated(null, page)).toBe(false);
  });

  it('is waited for only so long', async () => {
    vi.useFakeTimers();
    try {
      const waiting = siteBuild(((_url: string, { signal }: RequestInit) => new Promise((_, reject) => signal!.addEventListener('abort', () => reject(new Error('late'))))) as typeof fetch);
      await vi.advanceTimersByTimeAsync(SITE_BUILD_MS);
      expect(await waiting).toBeNull();
    } finally {
      vi.useRealTimers();
    }
  });
});

describe('the details to copy', () => {
  it('hold what was seen, and nothing else', () => {
    const progress = createStartProgress({ core: 100, font: 50 }, () => 0);
    progress.read('core', 40);
    progress.done('font');
    const where = { origin: 'https://app.example', browser: 'Browser/1', at: new Date('2027-02-03T04:05:06Z') };
    const cause = startCause('AF-START-001', { status: 404, file: 'core.wasm' });
    expect(startDetails(cause, progress.snapshot(), page, { version: '0.6.1', commit: B, date: '2027-01-02' }, where)).toBe(
      [
        'Assurance Forge did not start',
        'Code: AF-START-001',
        'HTTP status: 404',
        'File: core.wasm',
        'Downloaded: 40 of 150 bytes, 1 of 2 files',
        'Site: https://app.example',
        'This page: 0.6.0 · 2026-12-23 · aaaaaaa',
        'The site now: 0.6.1 · 2027-01-02 · bbbbbbb',
        'Browser: Browser/1',
        'Time: 2027-02-03T04:05:06.000Z',
        'About the codes: https://lasrod.github.io/assurance-forge/user-guide/did-not-start/',
      ].join('\n'),
    );
    expect(startDetails(cause, progress.snapshot(), page, null, { ...where, browser: 'x'.repeat(5000) }).length).toBeLessThan(800);
  });
});
