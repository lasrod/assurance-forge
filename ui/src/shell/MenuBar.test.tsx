import { describe, expect, it } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { MESSAGES, type MessageKey } from '../i18n/messages';
import { Build } from './MenuBar';

const t = (key: MessageKey) => MESSAGES.en[key];
const html = (channel: '' | 'daily' | 'release') =>
  renderToStaticMarkup(<Build t={t} build={{ version: '0.4.0', channel, commit: 'ec8f18f6a1b2c3d4e5f60718293a4b5c6d7e8f90', date: '2026-12-20' }} />);
const line = (inner: string) => `<p class="datum-meta af-build" data-testid="build">${inner}</p>`;
const part = (text: string) => `<span class="af-build-part">${text}</span>`;

describe("the build in the window's corner (#1266)", () => {
  it('is its parts, one line', () => {
    expect(html('daily')).toBe(line(`${part('Daily build')} · ${part('ec8f18f')}`));
    expect(html('')).toBe(line(`${part('Development build')} · ${part('0.4.0')} · ${part('ec8f18f')}`));
  });

  it("says to a screen reader that a release's number is its version", () => {
    expect(html('release')).toBe(line(`<span class="af-visually-hidden">Version </span>${part('0.4.0')}`));
  });
});
