import { describe, expect, it } from 'vitest';
import type { DocumentState } from '../document/documentState';
import { translate, type MessageKey } from '../i18n/messages';
import { messageKey, statusWords } from './statusWords';

const t = (key: MessageKey, values?: Record<string, string | number>) => translate('en', key, values);

describe('the status line', () => {
  it('quotes a name of the case in its language, apart from the words around it', () => {
    const words = statusWords({ kind: 'termAdded', name: '制動', language: 'ja', newGlossary: false } as DocumentState, t, 'en');
    expect(words.quoted).toEqual([{ text: '制動', language: 'ja' }]);
    expect(words.text).not.toContain('制動');
  });

  it('says a refusal as an error, in words rather than its code', () => {
    const words = statusWords({ kind: 'reviewSaveRefused', code: 'AF-REVIEW-001' } as DocumentState, t, 'en');
    expect(words.tone).toBe('error');
    expect(words.text).not.toContain('AF-REVIEW-001');
  });

  it('says why the file chosen for a report or an export is not written over, wherever it was chosen (#1823)', () => {
    for (const kind of ['reviewSaveRefused', 'findingsExportRefused', 'cseExportRefused', 'svgExportRefused']) {
      const words = statusWords({ kind, code: 'AF-REPORT-018' } as DocumentState, t, 'en');
      expect(words.text, kind).toContain('That is the open file, or a case file it links to');
      const changed = statusWords({ kind, code: 'AF-SAVE-006' } as DocumentState, t, 'en');
      expect(changed.text, kind).toContain('The case changed meanwhile. Try again.');
    }
  });

  it('takes the same words said twice as two messages', () => {
    const first: DocumentState = { kind: 'undone' } as DocumentState;
    const second: DocumentState = { kind: 'undone' } as DocumentState;
    expect(messageKey(first)).toBe(messageKey(first));
    expect(messageKey(second)).not.toBe(messageKey(first));
  });
});
