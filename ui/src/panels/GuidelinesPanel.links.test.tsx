// @vitest-environment happy-dom
//
// The Guidelines tab's licence link leaves the application only as the
// shell lets it (#1081, CS12): on the desktop the click is the shell's
// `openProductAddress`, the webview's own navigation prevented; in the
// browser it is an ordinary link to a new tab, `noopener noreferrer`.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { Guidelines } from '../core/Core';
import { GuidelinesPanel } from './GuidelinesPanel';
import { translate, type MessageKey } from '../i18n/messages';
import { addressOpener } from '../shared/openAddress';
import type { DocumentState } from '../document/documentState';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const LICENCE = 'https://creativecommons.org/licenses/by/4.0/';

const catalogue: Guidelines = {
  sccgVersion: '0.11.0',
  schemaVersion: '3.1.0',
  title: 'Safety Case Core Guidelines',
  copyright: '© 2026',
  licence: { id: 'CC-BY-4.0', name: 'CC BY 4.0', url: LICENCE },
  categories: [],
  guidelines: [],
  retired: [],
  profiles: [],
  prechecks: [], packages: [],
};

const t = (key: MessageKey, values?: Record<string, string | number>) => translate('en', key, values);
const labels = { browser: t('opensInBrowser'), tab: t('opensInTab') };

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
  vi.restoreAllMocks();
});

function licenceLink(shell: ((href: string) => Promise<void>) | null, say: (state: DocumentState) => void = () => undefined): HTMLAnchorElement {
  act(() => root.render(<GuidelinesPanel guidelines={catalogue} language="en" t={t} order="category" onOrder={() => undefined} opener={addressOpener(shell, say, labels)} />));
  const link = host.querySelector<HTMLAnchorElement>('[data-testid="guidelines-credit"] a');
  if (!link) throw new Error('no licence link');
  return link;
}

describe('the licence link (#1081)', () => {
  it('on the desktop, opens through the shell and never navigates the webview', () => {
    const shell = vi.fn((href: string) => {
      void href;
      return Promise.resolve();
    });
    const said: DocumentState[] = [];
    const opened = vi.spyOn(window, 'open').mockImplementation(() => null);
    const link = licenceLink(shell, (state) => said.push(state));
    expect(link.getAttribute('href')).toBe(LICENCE);
    expect(link.textContent).toContain('Licensed under CC BY 4.0.');
    const click = new MouseEvent('click', { bubbles: true, cancelable: true, button: 0 });
    act(() => {
      link.dispatchEvent(click);
    });
    expect(click.defaultPrevented).toBe(true);
    expect(shell).toHaveBeenCalledTimes(1);
    expect(shell).toHaveBeenCalledWith(LICENCE);
    expect(opened).not.toHaveBeenCalled();
    expect(said).toEqual([{ kind: 'addressOpening', address: LICENCE, inBrowser: true }]);
    expect(link.textContent).toContain(t('opensInBrowser'));
  });

  it('in the browser, is a link to a new tab that hands the site no handle', () => {
    const link = licenceLink(null);
    expect(link.getAttribute('href')).toBe(LICENCE);
    expect(link.getAttribute('target')).toBe('_blank');
    expect((link.getAttribute('rel') ?? '').split(/\s+/).sort()).toEqual(['noopener', 'noreferrer']);
    expect(link.textContent).toContain(t('opensInTab'));
  });
});
