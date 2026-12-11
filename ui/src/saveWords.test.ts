import { describe, expect, it } from 'vitest';
import { isReportCode, reviewModifiedTip, savedWords } from './saveWords';
import { MESSAGES, translate, type Language, type MessageKey } from './i18n/messages';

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
    expect(translate('en', reviewModifiedTip(true, true))).toBe('File ▸ Save Review keeps it.');
    expect(translate('en', reviewModifiedTip(false, false))).toBe('File ▸ Save Review keeps it.');
  });
});

describe('a review report’s refusal in words', () => {
  it('words every AF-REPORT code the interface has a message for, and no other', () => {
    const codes = Object.keys(MESSAGES.en).filter((key) => key.startsWith('AF-REPORT-'));
    expect(codes).toContain('AF-REPORT-013');
    expect(codes).toContain('AF-REPORT-014');
    for (const code of codes) expect(isReportCode(code), code).toBe(true);
    expect(isReportCode('AF-REPORT-999')).toBe(false);
    expect(isReportCode('AF-REVIEW-001')).toBe(false);
  });
});
