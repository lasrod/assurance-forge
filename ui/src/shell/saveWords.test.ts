import { describe, expect, it } from 'vitest';
import { acceptedSavedWords, isReportCode, reviewModifiedTip, saveNeedsSaying, saveReason, savedWords } from './saveWords';
import { MESSAGES, isMessageKey, translate, type Language, type MessageKey } from '../i18n/messages';

const words = (language: Language) => (key: MessageKey, values?: Record<string, string | number>) => translate(language, key, values);
const reason = (code: string) => (code === 'AF-SAVE-005' ? 'The system refused to write the file.' : code);

describe('what the status line says of File ▸ Save (SG5 of the agent save plan)', () => {
  const t = words('en');

  it('names the case alone when the review had nothing to save', () => {
    expect(savedWords({ name: 'safety.sacm', downloaded: false }, t, reason)).toEqual({ text: 'Saved safety.sacm.' });
    expect(savedWords({ name: 'safety.sacm', downloaded: true }, t, reason)).toEqual({ text: 'Downloaded safety.sacm.' });
  });

  it('names the case and then the review’s report, saved or downloaded', () => {
    const review = { result: 'saved', revision: 4, name: 'safety.review.json' } as const;
    expect(savedWords({ name: 'safety.sacm', downloaded: false, review }, t, reason)).toEqual({
      text: 'Saved safety.sacm. Review saved to safety.review.json.',
    });
    expect(savedWords({ name: 'safety.sacm', downloaded: true, review }, t, reason)).toEqual({
      text: 'Downloaded safety.sacm. Downloaded safety.review.json.',
    });
  });

  it('says the case was saved and the review was not, with the reason, as an error', () => {
    const review = { result: 'refused', code: 'AF-SAVE-005' } as const;
    expect(savedWords({ name: 'safety.sacm', downloaded: false, review }, t, reason)).toEqual({
      text: 'Saved safety.sacm. The review was not saved. The system refused to write the file.',
      tone: 'error',
    });
    // Its dialog cancelled: no reason to give.
    expect(savedWords({ name: 'safety.sacm', downloaded: false, review: { result: 'cancelled' } }, t, reason)).toEqual({
      text: 'Saved safety.sacm. The review was not saved.',
      tone: 'error',
    });
  });

  it('keeps the references a save elsewhere rewrote before the review', () => {
    const saved = { name: 'safety.sacm', downloaded: false, relinked: [{ from: 'a.sacm', to: '../a.sacm' }], review: { result: 'cancelled' } } as const;
    expect(savedWords({ ...saved, relinked: [...saved.relinked] }, t, reason).text).toBe(
      'Saved safety.sacm, with its references to other files rewritten to name the same files from its new folder: a.sacm → ../a.sacm. The review was not saved.',
    );
  });

  it('is worded in Japanese', () => {
    const ja = words('ja');
    expect(savedWords({ name: 'safety.sacm', downloaded: false, review: { result: 'saved', revision: 4, name: 'safety.review.json' } }, ja, reason).text).toBe(
      'safety.sacm を保存しました。レビューを safety.review.json に保存しました。',
    );
    expect(savedWords({ name: 'safety.sacm', downloaded: false, review: { result: 'cancelled' } }, ja, reason).text).toBe(
      'safety.sacm を保存しました。レビューは保存されませんでした。',
    );
  });
});

describe('the "Review not saved" item’s tip', () => {
  it('names File ▸ Save where it keeps the review, and Save Review where it cannot', () => {
    expect(translate('en', reviewModifiedTip(false, true))).toBe('File ▸ Save keeps it.');
    // Read-only (#1027); a new case or a browser that keeps nothing: Save only downloads its report.
    expect(translate('en', reviewModifiedTip(true, true))).toBe('Review ▸ Save Review keeps it.');
    expect(translate('en', reviewModifiedTip(false, false))).toBe('Review ▸ Save Review keeps it.');
  });
});

describe('a review report’s refusal in words', () => {
  const t = words('en');
  it('offers Save Review As… where the report changed on disk, the case saved (#1746)', () => {
    const said = savedWords({ name: 'safety.sacm', downloaded: false, review: { result: 'refused', code: 'AF-REPORT-016' } }, t, (code) => (isReportCode(code) ? t(code) : code));
    expect(said).toEqual({
      text: 'Saved safety.sacm. The review was not saved. Changed on disk since opened or saved, its report was not overwritten. Use Review ▸ Save Review As… for another name, or to replace it.',
      tone: 'error',
    });
  });

  it('says a file or a report not read to tell whether it changed, and the way out (#1746)', () => {
    expect(saveReason('AF-SAVE-015', null, t)).toContain('Save As…');
    expect(saveReason('AF-SAVE-016', 'part.sacm', t)).toContain('part.sacm');
    // A link to another computer has words of its own, with what to do (#1823).
    for (const language of ['en', 'ja'] as const) {
      const said = saveReason('AF-SAVE-017', 'modules/part.sacm', words(language));
      expect(said).toContain('modules/part.sacm');
      expect(said).toContain(language === 'en' ? 'a link to another computer' : '別のコンピューターへのリンク');
      expect(said).toContain(language === 'en' ? 'Replace the link with a copy' : 'コピーに置き換え');
    }
    expect(isReportCode('AF-REPORT-017') && t('AF-REPORT-017')).toContain('Save Review As…');
  });

  it('words every AF-REPORT code the interface has a message for, and no other', () => {
    // A pattern file's form (`InPattern`) is asked for through `translate`, not by name.
    const codes = Object.keys(MESSAGES.en).filter((key) => key.startsWith('AF-REPORT-') && isMessageKey(key));
    expect(codes).toContain('AF-REPORT-013');
    expect(codes).toContain('AF-REPORT-014');
    for (const code of codes) expect(isReportCode(code), code).toBe(true);
    expect(isReportCode('AF-REPORT-999')).toBe(false);
    expect(isReportCode('AF-REVIEW-001')).toBe(false);
  });
});

describe('what the status line says of an accept saved (SG9 of the agent save plan)', () => {
  const t = words('en');
  const accepted = 'Proposal P1 accepted.';
  const report = (code: string) => (isReportCode(code) ? t(code) : code);

  it('says the accept, then the case and its review saved', () => {
    const saved = { result: 'saved', revision: 5, name: 'safety.sacm', review: { result: 'saved', revision: 5, name: 'safety.review.json' } } as const;
    expect(acceptedSavedWords(accepted, saved, t, report)).toEqual({ text: 'Proposal P1 accepted. Saved safety.sacm. Review saved to safety.review.json.' });
  });

  it('says the accept was made and the case not saved, with the reason, as an error', () => {
    expect(acceptedSavedWords(accepted, { result: 'refused', code: 'AF-SAVE-014' }, t, report)).toEqual({
      text: 'Proposal P1 accepted. Not saved. The case has no file yet. File ▸ Save As… saves it.',
      tone: 'error',
    });
    expect(acceptedSavedWords(accepted, { result: 'refused', code: 'AF-SAVE-004' }, t, report).text).toMatch(/^Proposal P1 accepted\. Not saved\. Changed on disk/);
  });

  it('says the case saved and the review not, where Save would have asked where it goes', () => {
    const saved = { result: 'saved', revision: 5, name: 'safety.sacm', review: { result: 'refused', code: 'AF-REPORT-015' } } as const;
    expect(acceptedSavedWords(accepted, saved, t, report)).toEqual({
      text: 'Proposal P1 accepted. Saved safety.sacm. The review was not saved. Another file beside the case has its report’s name. File ▸ Save asks where to save it.',
      tone: 'error',
    });
  });

  it('says it in Japanese', () => {
    const ja = words('ja');
    expect(acceptedSavedWords('提案 P1 を承認しました。', { result: 'refused', code: 'AF-SAVE-014' }, ja, report).text).toContain('ケースにはまだファイルがありません');
  });

  it('words the save codes it knows, and leaves another as it is', () => {
    expect(saveReason('AF-SAVE-014', null, t)).toBe('The case has no file yet. File ▸ Save As… saves it.');
    expect(saveReason('AF-SAVE-099', null, t)).toBe('AF-SAVE-099');
  });
});

describe('a save on accept that wrote less than asked is always said (SG9)', () => {
  const accepted = { kind: 'proposalAccepted', ids: ['P1'] } as const;
  it('is said when the case or the review was not saved', () => {
    expect(saveNeedsSaying({ ...accepted, saved: { result: 'refused', code: 'AF-SAVE-004' } })).toBe(true);
    expect(saveNeedsSaying({ ...accepted, saved: { result: 'saved', revision: 3, name: 'a.sacm', review: { result: 'refused', code: 'AF-REPORT-015' } } })).toBe(true);
  });
  it('is left to the accept’s own status when everything was saved, or nothing was asked', () => {
    expect(saveNeedsSaying({ ...accepted, saved: { result: 'saved', revision: 3, name: 'a.sacm' } })).toBe(false);
    expect(saveNeedsSaying({ ...accepted, saved: { result: 'saved', revision: 3, name: 'a.sacm', review: { result: 'saved', revision: 3, name: 'a.review.json' } } })).toBe(false);
    expect(saveNeedsSaying(accepted)).toBe(false);
    expect(saveNeedsSaying(undefined)).toBe(false);
    expect(saveNeedsSaying({ kind: 'saved', saved: { result: 'refused', code: 'AF-SAVE-004' } })).toBe(false);
  });
});
