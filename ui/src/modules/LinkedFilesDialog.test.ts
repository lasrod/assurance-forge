import { describe, expect, it } from 'vitest';
import type { LinkedFile } from '../core/Core';
import { linkedAskable, linkedFileName, linkedIsOwnFile, linkedReason, linkedState } from './LinkedFilesDialog';
import { translate } from '../i18n/messages';

const en = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate('en', key, values);
const ja = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate('ja', key, values);

const file = (state: LinkedFile['state'], code: string | null = null, cause: string | null = null): LinkedFile => ({
  document: 'modules/steering%20v2.sacm',
  citations: 2,
  state,
  code,
  cause,
  path: null,
  changed: false,
});

describe('a linked file (SF2 of docs/roadmap/modular-files.md)', () => {
  it('is picked by the name its reference ends in, its escapes decoded', () => {
    expect(linkedFileName('modules/steering%20v2.sacm')).toBe('steering v2.sacm');
    expect(linkedFileName('steering.sacm.xmi')).toBe('steering.sacm.xmi');
    expect(linkedFileName('..\\shared\\x.sacm')).toBe('x.sacm');
    // An escape that is not UTF-8 is kept as written.
    expect(linkedFileName('%FF.sacm')).toBe('%FF.sacm');
    // The query is no part of the name; an escaped ? is.
    expect(linkedFileName('steering.sacm?v=2')).toBe('steering.sacm');
    expect(linkedFileName('a%3Fb.sacm')).toBe('a?b.sacm');
  });

  it('says whether it is read, and why not, in both languages', () => {
    expect(linkedState(file('unread'), en)).toBe('Not read');
    expect(linkedState(file('read'), en)).toBe('Read');
    // Read with bytes other than the review or the recovery copy recorded (SF6).
    expect(linkedState({ ...file('read'), changed: true }, en)).toBe('Read, changed since the review or recovery copy recorded it');
    expect(linkedState({ ...file('read'), changed: true }, ja)).toBe('読み込み済み (レビューまたは復旧用コピーの記録時から変更あり)');
    expect(linkedState(file('failed', 'AF-LINKED-001'), en)).toBe('Not read: no file is there');
    expect(linkedState(file('failed', 'AF-LINKED-007', 'SACM-XMI-001'), en)).toBe(
      'Not read: it is not SACM 2.3 that Assurance Forge reads (SACM-XMI-001)',
    );
    expect(linkedState(file('failed', 'AF-LINKED-001'), ja)).toBe('未読: そこにファイルがありません');
    // Every code the shells and the core send is worded.
    for (let n = 1; n <= 7; n += 1) {
      const code = `AF-LINKED-00${n}`;
      expect(linkedReason({ code, cause: 'X' }, en)).not.toBe(code);
      expect(linkedReason({ code, cause: 'X' }, ja)).not.toBe(code);
    }
  });

  it('may be asked for again unless read, or never read (an absolute reference)', () => {
    expect(linkedAskable(file('unread'))).toBe(true);
    expect(linkedAskable(file('failed', 'AF-LINKED-001'))).toBe(true);
    expect(linkedAskable(file('read'))).toBe(false);
    expect(linkedAskable(file('failed', 'AF-LINKED-004'))).toBe(false);
  });
});

describe('the case’s own file (#970)', () => {
  it('is a single segment of the open file’s name, its escapes decoded', () => {
    expect(linkedIsOwnFile('case.sacm.xmi', 'case.sacm.xmi')).toBe(true);
    expect(linkedIsOwnFile('./my%20case.sacm', 'my case.sacm')).toBe(true);
    expect(linkedIsOwnFile('steering.sacm.xmi', 'case.sacm.xmi')).toBe(false);
    // Another folder's file of the same name: the browser cannot tell, and reads it.
    expect(linkedIsOwnFile('modules/case.sacm.xmi', 'case.sacm.xmi')).toBe(false);
    expect(linkedIsOwnFile('case.sacm.xmi', null)).toBe(false);
  });
});
