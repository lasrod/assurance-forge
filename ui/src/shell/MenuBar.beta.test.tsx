// @vitest-environment happy-dom
//
// The web application's beta stamp: a word in the bar that says, on hover,
// that it is being tested, and opens, on a click, where to report a problem.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { translate, type Language, type MessageKey } from '../i18n/messages';
import { Beta, REPORT_PROBLEM } from './MenuBar';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let host: HTMLDivElement;
let root: Root;

beforeEach(() => {
  host = document.createElement('div');
  document.body.append(host);
  root = createRoot(host);
});

afterEach(() => {
  act(() => root.unmount());
  host.remove();
});

function shown(language: Language = 'en') {
  const t = (key: MessageKey) => translate(language, key);
  act(() => root.render(<Beta t={t} report={{}} />));
  return host.querySelector<HTMLButtonElement>('[data-testid="beta"]')!;
}

describe('the beta stamp', () => {
  it('says BETA, and on hover that it is being tested', () => {
    const stamp = shown();
    expect(stamp.textContent).toBe('BETA');
    expect(stamp.title).toBe('Assurance Forge is in beta, still being tested. Click to report a problem on GitHub.');
  });

  it('opens, on a click, what the beta means and where to report a problem', () => {
    const stamp = shown();
    expect(document.querySelector('[data-testid="beta-report"]')).toBeNull();
    act(() => stamp.click());
    expect(document.body.textContent).toContain('please report it on GitHub');
    const report = document.querySelector<HTMLAnchorElement>('[data-testid="beta-report"]')!;
    expect(report.getAttribute('href')).toBe(REPORT_PROBLEM);
    expect(report.textContent).toContain('Report a problem on GitHub');
  });

  it('is in Japanese too', () => {
    const stamp = shown('ja');
    expect(stamp.textContent).toBe('ベータ版');
    act(() => stamp.click());
    expect(document.body.textContent).toContain('GitHub で報告してください');
  });
});
