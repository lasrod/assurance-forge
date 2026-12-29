import { describe, expect, it } from 'vitest';
import type { FoundRecovery } from '../core/Core';
import { translate } from '../i18n/messages';
import { asksToDiscard, keepSaid, nextOffer, recoveryReason, unreadableSaid } from './recoveryOffers';
import { statusWords } from './statusWords';

const found = (writtenAt: number): FoundRecovery => ({
  result: 'found',
  name: 'brakes.sacm',
  writtenAt,
  baseMatches: true,
  findings: 1,
  proposals: 0,
  marks: 0,
  requests: 0,
  decisions: 0,
  suggestions: 0,
  reviewOfOtherFile: false,
});

/** A shell that answers `next` from `answers`, in order, then null. */
function shell(answers: FoundRecovery[]) {
  const asked: number[] = [];
  return {
    asked,
    recovery: {
      next: async () => {
        asked.push(asked.length);
        return answers.shift() ?? null;
      },
    },
  };
}

describe('the copies set aside beside the file, offered after its own (#1088)', () => {
  it('offers none where the shell keeps none (the browser)', async () => {
    expect(await nextOffer({})).toEqual({ offered: null, refused: null, unreadable: [] });
  });

  it('offers the next, as set aside by an earlier session, one at a time', async () => {
    const { recovery, asked } = shell([found(200), found(100)]);
    const first = await nextOffer(recovery);
    expect(first.offered).toMatchObject({ name: 'brakes.sacm', writtenAt: 200, findings: 1, earlier: true });
    expect(first.unreadable).toEqual([]);
    expect(asked).toHaveLength(1);
    expect((await nextOffer(recovery)).offered?.writtenAt).toBe(100);
    expect(await nextOffer(recovery)).toEqual({ offered: null, refused: null, unreadable: [] });
  });

  it('stops at each that this version cannot read, to be asked about, and passes one not read now, said (#1783)', async () => {
    const { recovery } = shell([
      { result: 'unreadable', code: 'AF-RECOVER-007' },
      { result: 'unreadable', code: 'AF-RECOVER-002' },
      { result: 'unreadable', code: 'AF-RECOVER-005' },
      { result: 'unreadable', code: 'AF-RECOVER-008' },
      found(100),
    ]);
    expect(await nextOffer(recovery)).toEqual({ offered: null, refused: 'AF-RECOVER-002', unreadable: ['AF-RECOVER-007'] });
    expect(await nextOffer(recovery)).toEqual({ offered: null, refused: 'AF-RECOVER-005', unreadable: [] });
    const next = await nextOffer(recovery);
    expect(next).toMatchObject({ refused: null, unreadable: ['AF-RECOVER-008'] });
    expect(next.offered?.writtenAt).toBe(100);
  });
});

describe('what the status says of a keep', () => {
  it('says another copy is beside the file (#1088, #1828)', () => {
    expect(keepSaid({ result: 'setAside' }, false)).toEqual({ kind: 'recoveryEarlierSetAside' });
    expect(keepSaid({ result: 'setAside' }, true)).toEqual({ kind: 'recoveryEarlierSetAside' });
    expect(translate('en', 'recoveryEarlierSetAside')).toBe('Another copy of unsaved changes is kept beside this file. It is offered when the file is opened and no other window is using it.');
    expect(translate('ja', 'recoveryEarlierSetAside')).toBe('保存されていない変更の別のコピーが、このファイルの隣にあります。ほかのウィンドウが使っていないときにファイルを開くと提示します。');
  });

  it('says another copy though the request has moved on, as the shell says it once; not a copy not kept', () => {
    expect(keepSaid({ result: 'setAside' }, false, false)).toEqual({ kind: 'recoveryEarlierSetAside' });
    expect(keepSaid({ result: 'refused', code: 'AF-RECOVER-004' }, false, false)).toBeNull();
  });

  it('says a copy that could not be deleted, by its file, whatever request came since (#1795)', () => {
    const said = keepSaid({ result: 'notRemoved', name: 'case.sacm' }, true, false);
    expect(said).toEqual({ kind: 'recoveryNotRemoved', name: 'case.sacm' });
    expect(said && statusWords(said, (key, values) => translate('en', key, values), 'en')).toEqual({
      text: 'A copy of changes to case.sacm that is no longer needed could not be removed. It may be offered when the file is next opened.',
      tone: 'error',
    });
    expect(translate('ja', 'recoveryNotRemoved', { name: 'case.sacm' })).toContain('case.sacm');
  });

  it('says a copy not kept once, and nothing of a copy kept, removed or skipped (R8)', () => {
    expect(keepSaid({ result: 'refused', code: 'AF-RECOVER-004' }, false)).toEqual({ kind: 'recoveryNotKept', code: 'AF-RECOVER-004' });
    expect(keepSaid({ result: 'refused', code: 'AF-RECOVER-004' }, true)).toBeNull();
    expect(keepSaid({ result: 'kept' }, false)).toBeNull();
    expect(keepSaid({ result: 'removed' }, false)).toBeNull();
    expect(keepSaid({ result: 'skipped' }, false)).toBeNull();
  });
});

describe('what the status says of a storage that did not answer (#1747)', () => {
  it('says that a copy, if there is one, is kept and offered at the next open', () => {
    expect(unreadableSaid(['AF-RECOVER-010'], (key, values) => translate('en', key, values))).toBe(
      'Any copy of changes to this file could not be read just now. It is kept, and offered when the file is next opened.',
    );
    expect(unreadableSaid(['AF-RECOVER-010'], (key, values) => translate('ja', key, values))).toContain('コピーは残し');
  });

  it('says the same of the reviews it keeps, after the copies (#1821)', () => {
    const review = 'Whether this file has a review kept from Save could not be read just now. It is looked for again at the next opening.';
    expect(unreadableSaid(['AF-REPORT-019'], (key, values) => translate('en', key, values))).toBe(review);
    expect(unreadableSaid(['AF-REPORT-019', 'AF-RECOVER-010'], (key, values) => translate('en', key, values))).toBe(
      `Any copy of changes to this file could not be read just now. It is kept, and offered when the file is next opened. ${review}`,
    );
  });

  it('says what is beside the file and not used, each in words of its own, after the copies', () => {
    const said = (codes: string[]) => unreadableSaid(codes, (key, values) => translate('en', key, values));
    const copies = 'Recovery copies beside this file are behind a link to another computer, which is not followed. They are not used.';
    const report = 'The review report beside this file is behind a link to another computer, which is not followed. It is not used.';
    expect(said(['AF-RECOVER-013'])).toBe(copies);
    expect(said(['AF-REPORT-020'])).toBe(report);
    expect(said(['AF-REPORT-020', 'AF-RECOVER-013'])).toBe(`${copies} ${report}`);
    expect(said(['AF-RECOVER-013', 'AF-RECOVER-005'])).toBe(
      `A copy of changes to this file was found but cannot be read, and was set aside. It is larger than Assurance Forge reads. ${copies}`,
    );
    const ja = unreadableSaid(['AF-RECOVER-013', 'AF-REPORT-020'], (key, values) => translate('ja', key, values));
    expect(ja).toContain('復旧用コピーは別のコンピューター');
    expect(ja).toContain('レビューのレポートは別のコンピューター');
    expect(ja).not.toContain('AF-');
    // Nothing is there to keep or to discard.
    expect(asksToDiscard('AF-RECOVER-013')).toBe(false);
    expect(asksToDiscard('AF-REPORT-020')).toBe(false);
  });

  it('says why no copy is kept where its folder is such a link', () => {
    for (const language of ['en', 'ja'] as const) {
      const said = keepSaid({ result: 'refused', code: 'AF-RECOVER-013' }, false);
      expect(said).toEqual({ kind: 'recoveryNotKept', code: 'AF-RECOVER-013' });
      const words = said && statusWords(said, (key, values) => translate(language, key, values), language);
      expect(words?.text).toContain(translate(language, 'AF-RECOVER-013'));
    }
  });

  it('says it with one set aside, when the others could not be listed (#1747)', () => {
    expect(unreadableSaid(['AF-RECOVER-005', 'AF-RECOVER-010'], (key, values) => translate('en', key, values))).toBe(
      'A copy of changes to this file was found but cannot be read, and was set aside. It is larger than Assurance Forge reads. ' +
        'Any copy of changes to this file could not be read just now. It is kept, and offered when the file is next opened.',
    );
  });
});

describe('what the status says of copies that cannot be read (R7, #1106)', () => {
  const en = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate('en', key, values);
  const ja = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate('ja', key, values);

  it('a copy that another window used or changed since the question was asked is said in words', () => {
    expect(recoveryReason('AF-RECOVER-012', (key, values) => translate('en', key, values))).toContain('used or changed the copy');
    expect(recoveryReason('AF-RECOVER-012', (key, values) => translate('ja', key, values))).toContain('ファイルを開き直す');
  });

  it('says one set aside with its reason', () => {
    expect(unreadableSaid(['AF-RECOVER-011'], en)).toBe('Another window has changes to this file that are not saved.');
    expect(unreadableSaid(['AF-OPEN-007', 'AF-RECOVER-011'], en)).toBe(
      'Another window has changes to this file that are not saved. This file was opened through a link into another folder, so its references to other files may lead to the wrong ones. Open the file itself.',
    );
    expect(unreadableSaid(['AF-OPEN-007'], ja)).toContain('リンク先のファイルを直接開いてください。');
    expect(unreadableSaid(['AF-RECOVER-011'], ja)).toBe('別のウィンドウに、このファイルへの保存されていない変更があります。');
    expect(unreadableSaid(['AF-RECOVER-011', 'AF-RECOVER-007'], en)).toBe(
      'A copy of changes to this file could not be read just now. It is kept, and offered again when the file is next opened. Another window has changes to this file that are not saved.',
    );
    expect(unreadableSaid(['AF-RECOVER-005'], en)).toBe('A copy of changes to this file was found but cannot be read, and was set aside. It is larger than Assurance Forge reads.');
  });

  it('says one not read just now as kept, to be offered again, not set aside', () => {
    expect(unreadableSaid(['AF-RECOVER-007'], en)).toBe('A copy of changes to this file could not be read just now. It is kept, and offered again when the file is next opened.');
    expect(unreadableSaid(['AF-RECOVER-007'], ja)).toBe('このファイルへの変更のコピーを今は読み取れませんでした。コピーは残し、次にファイルを開いたときにもう一度提示します。');
  });

  it('says how many were set aside, with the first one’s reason, not the last one’s alone', () => {
    expect(unreadableSaid(['AF-RECOVER-002', 'AF-RECOVER-005'], en)).toBe(
      '2 copies of changes to this file were found but cannot be read, and were set aside. The first: It is not a copy this version of Assurance Forge reads; a later version may.',
    );
    expect(unreadableSaid(['AF-RECOVER-002', 'AF-RECOVER-005'], ja)).toBe(
      'このファイルへの変更のコピーが 2 件見つかりましたが読み取れないため、別に保管しました。最初のコピー：このバージョンの Assurance Forge が読めるコピーではありません。新しいバージョンなら読める可能性があります。',
    );
  });

  it('says both, when some were set aside and others only not read', () => {
    expect(unreadableSaid(['AF-RECOVER-007', 'AF-RECOVER-005', 'AF-RECOVER-007'], en)).toBe(
      'A copy of changes to this file was found but cannot be read, and was set aside. It is larger than Assurance Forge reads. ' +
        '2 copies of changes to this file could not be read just now. They are kept, and offered again when the file is next opened.',
    );
    expect(unreadableSaid(['AF-RECOVER-007', 'AF-RECOVER-005'], ja)).toBe(
      'このファイルへの変更のコピーが見つかりましたが読み取れないため、別に保管しました。Assurance Forge が読める大きさを超えています。' +
        'このファイルへの変更のコピーを今は読み取れませんでした。コピーは残し、次にファイルを開いたときにもう一度提示します。',
    );
  });

  it('says one never to be read as set aside, with words that promise no later read', () => {
    expect(unreadableSaid(['AF-RECOVER-008'], en)).toBe('A copy of changes to this file was found but cannot be read, and was set aside. It is not a file that can be read.');
    expect(unreadableSaid(['AF-RECOVER-008'], ja)).toBe('このファイルへの変更のコピーが見つかりましたが読み取れないため、別に保管しました。読み取れるファイルではありません。');
  });

  it('says nothing of none', () => {
    expect(unreadableSaid([], en)).toBeNull();
  });
});
