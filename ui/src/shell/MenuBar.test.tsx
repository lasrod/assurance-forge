import { describe, expect, it } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { MESSAGES, type MessageKey } from '../i18n/messages';
import { Build } from './MenuBar';

const t = (key: MessageKey) => MESSAGES.en[key];
/** What the button says, its markup aside but for what is only heard. */
const label = (channel: '' | 'daily' | 'release') => {
  const html = renderToStaticMarkup(<Build t={t} build={{ version: '0.4.0', channel, commit: 'ec8f18f6a1b2c3d4e5f60718293a4b5c6d7e8f90', date: '2026-12-20' }} onWhatsNew={() => {}} />);
  expect(html).toMatch(/<button [^>]*title="What’s new"/);
  return [...html.matchAll(/(af-visually-hidden)?"?>([^<]+)/g)].map(([, heard, text]) => (heard ? `[${text}]` : text)).join('');
};

describe("the build in the window's corner (#1266)", () => {
  it('is its parts, one line, on a button that says what is new (#1577)', () => {
    expect(label('daily')).toBe('Daily build · ec8f18f');
    expect(label('')).toBe('Development build · 0.4.0 · ec8f18f');
  });

  it("says to a screen reader that a release's number is its version", () => {
    expect(label('release')).toBe('[Version ]0.4.0');
  });
});
