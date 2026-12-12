import { describe, expect, it } from 'vitest';
import { BUILD, buildLine } from './build';
import { MESSAGES, type MessageKey } from './i18n/messages';

const t = (key: MessageKey) => MESSAGES.en[key];
const ja = (key: MessageKey) => MESSAGES.ja[key];
const COMMIT = 'ec8f18f6a1b2c3d4e5f60718293a4b5c6d7e8f90';

describe('the build names itself (#562)', () => {
  it('says a daily build is one, with its version, date and commit', () => {
    expect(buildLine(t, { version: '0.4.0-dev', channel: 'daily', commit: COMMIT, date: '2026-12-12' })).toBe('Daily build · 0.4.0-dev · 2026-12-12 · ec8f18f');
    expect(buildLine(ja, { version: '0.4.0-dev', channel: 'daily', commit: COMMIT, date: '2026-12-12' })).toBe('デイリービルド · 0.4.0-dev · 2026-12-12 · ec8f18f');
  });

  it('gives a release and any other build no word for its channel', () => {
    expect(buildLine(t, { version: '0.4.0', channel: 'release', commit: COMMIT, date: '2026-12-20' })).toBe('0.4.0 · 2026-12-20 · ec8f18f');
    expect(buildLine(t, { version: '0.4.0-dev', channel: '', commit: COMMIT, date: '2026-12-12' })).toBe('0.4.0-dev · 2026-12-12 · ec8f18f');
  });

  it('leaves out what a build made without git does not know', () => {
    expect(buildLine(t, { version: '0.4.0-dev', channel: '', commit: '', date: '' })).toBe('0.4.0-dev');
  });

  it('is put in by the build: the workspace version, and a commit and date as git gives them', () => {
    expect(BUILD.version).toMatch(/^\d+\.\d+\.\d+/);
    expect(BUILD.commit).toMatch(/^([0-9a-f]{40})?$/);
    expect(BUILD.date).toMatch(/^(\d{4}-\d{2}-\d{2})?$/);
  });
});
