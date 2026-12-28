import { describe, expect, it } from 'vitest';
import type { RemovalCiter } from '../core/Core';
import { citerNames } from '../diagram/addMenu';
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

  it('says why the file chosen for a case, report or export is not written over, wherever it was chosen (#1823)', () => {
    for (const kind of ['saveRefused', 'reviewSaveRefused', 'findingsExportRefused', 'cseExportRefused', 'svgExportRefused']) {
      const refused = { kind, code: 'AF-REPORT-018' } as DocumentState;
      const words = statusWords(refused, t, 'en');
      expect(words.text, kind).toContain('the open file, its review report or a file it links to');
      const japanese = statusWords(refused, (key, values) => translate('ja', key, values), 'ja');
      expect(japanese.text, kind).toContain('レビューレポート、またはリンク先のファイルは上書きできません');
      const changed = statusWords({ kind, code: 'AF-SAVE-006' } as DocumentState, t, 'en');
      expect(changed.text, kind).toContain('The case changed meanwhile. Try again.');
    }
  });

  it('says which proposal was not rejected with the one it is built on, and why (#1799)', () => {
    const rejected: DocumentState = { kind: 'proposalRejected', ids: ['P1', 'P3'], refused: [{ id: 'P2', code: 'AF-REVIEW-015' }] };
    const words = statusWords(rejected, t, 'en');
    expect(words.text).toBe(`Proposal P1, P3 rejected. P2 was not rejected: ${t('reviewRefusedDecided')}`);
    expect(words.tone).toBe('error');
    const alone = statusWords({ kind: 'proposalRejected', ids: ['P1'] }, t, 'en');
    expect([alone.text, alone.tone]).toEqual(['Proposal P1 rejected.', undefined]);
  });

  it('says that what modules share could not be compared after an accept (#1799)', () => {
    const accepted: DocumentState = { kind: 'proposalAccepted', ids: ['P1'], sharingUnread: true };
    expect(statusWords(accepted, t, 'en').text).toBe(`Proposal P1 accepted. ${t('proposalSharingUnread')}`);
    expect(statusWords({ kind: 'proposalAccepted', ids: ['P1'] }, t, 'en').text).toBe('Proposal P1 accepted.');
  });

  it('says what was answered of a copy, and what could not be read as the file opened after it (#1783)', () => {
    const kept = statusWords({ kind: 'unreadCopyKept' }, t, 'en');
    expect([kept.text, kept.tone]).toEqual(['The copy that cannot be read was kept.', undefined]);
    const also = statusWords({ kind: 'recoveryDiscarded', unread: ['AF-REPORT-019'] }, t, 'en');
    expect([also.text, also.tone]).toEqual([`The copy of the changes was discarded. ${t('reviewNotKnown')}`, 'error']);
  });

  it('names the module references that stand for a goal its assurance claim point kept (#1827)', () => {
    const references: RemovalCiter[] = [{ id: 'r', kind: 'moduleReference', identifier: 'System', module: 'Vehicle' }];
    const named = `Module references whose goals changed: ${citerNames(references, t)}.`;
    const said = (state: DocumentState) => statusWords(state, t, 'en').text;
    for (const state of [
      { kind: 'acpRemoved', label: 'ACP1', withArgument: false },
      { kind: 'acpLinked', label: 'ACP1' },
      { kind: 'lineRemoved', from: 'G1', to: 'G2', acps: ['ACP1'], ball: null },
      { kind: 'removed', removed: 'goal', identifier: 'G2', more: 0, acps: ['ACP1'], publications: [], sharedAgain: [], described: [] },
    ] satisfies DocumentState[]) {
      expect(said({ ...state, references })).toBe(`${said(state)} ${named}`);
      expect(said({ ...state, references: [] })).toBe(said(state));
    }
  });

  it('takes the same words said twice as two messages', () => {
    const first: DocumentState = { kind: 'undone' } as DocumentState;
    const second: DocumentState = { kind: 'undone' } as DocumentState;
    expect(messageKey(first)).toBe(messageKey(first));
    expect(messageKey(second)).not.toBe(messageKey(first));
  });
});
