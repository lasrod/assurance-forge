import { describe, expect, it } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { MESSAGES, type MessageKey } from './i18n/messages';
import { Build } from './MenuBar';

const t = (key: MessageKey) => MESSAGES.en[key];
const text = (channel: '' | 'daily' | 'release') =>
  renderToStaticMarkup(<Build t={t} build={{ version: '0.4.0', channel, commit: 'ec8f18f6a1b2c3d4e5f60718293a4b5c6d7e8f90', date: '2026-12-20' }} />).replace(/<[^>]+>/g, '');

describe('the build in the window\'s corner (#1266)', () => {
  it('reads as one line, and a release says to a screen reader that the number is its version', () => {
    expect(text('release')).toBe('Version 0.4.0');
    expect(text('daily')).toBe('Daily build · ec8f18f');
    expect(text('')).toBe('Development build · 0.4.0 · ec8f18f');
  });
});
