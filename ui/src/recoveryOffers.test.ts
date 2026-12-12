import { describe, expect, it } from 'vitest';
import type { FoundRecovery } from './core/Core';
import { translate } from './i18n/messages';
import { keepSaid, nextOffer } from './recoveryOffers';

const found = (writtenAt: number): FoundRecovery => ({
  result: 'found',
  name: 'brakes.sacm',
  writtenAt,
  baseMatches: true,
  findings: 1,
  proposals: 0,
  marks: 0,
  requests: 0,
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
    expect(await nextOffer({})).toEqual({ offered: null, unreadable: [] });
  });

  it('offers the next, as set aside by an earlier session, one at a time', async () => {
    const { recovery, asked } = shell([found(200), found(100)]);
    const first = await nextOffer(recovery);
    expect(first.offered).toMatchObject({ name: 'brakes.sacm', writtenAt: 200, findings: 1, earlier: true });
    expect(first.unreadable).toEqual([]);
    expect(asked).toHaveLength(1);
    expect((await nextOffer(recovery)).offered?.writtenAt).toBe(100);
    expect(await nextOffer(recovery)).toEqual({ offered: null, unreadable: [] });
  });

  it('passes one that cannot be read, said, to the next', async () => {
    const { recovery } = shell([
      { result: 'unreadable', code: 'AF-RECOVER-002' },
      { result: 'unreadable', code: 'AF-RECOVER-005' },
      found(100),
    ]);
    const next = await nextOffer(recovery);
    expect(next.unreadable).toEqual(['AF-RECOVER-002', 'AF-RECOVER-005']);
    expect(next.offered?.writtenAt).toBe(100);
  });
});

describe('what the status says of a keep', () => {
  it('says an earlier session’s copy was set aside beside the file (#1088)', () => {
    expect(keepSaid({ result: 'setAside' }, false)).toEqual({ kind: 'recoveryEarlierSetAside' });
    // Said each time: each is another copy set aside.
    expect(keepSaid({ result: 'setAside' }, true)).toEqual({ kind: 'recoveryEarlierSetAside' });
    expect(translate('en', 'recoveryEarlierSetAside')).toBe('An unsaved copy from an earlier session was set aside beside the file.');
    expect(translate('ja', 'recoveryEarlierSetAside')).toBe('以前のセッションの保存されていないコピーを、ファイルの隣に別に保管しました。');
  });

  it('says a setting aside though the request has moved on, as the shell says it once; not a copy not kept', () => {
    expect(keepSaid({ result: 'setAside' }, false, false)).toEqual({ kind: 'recoveryEarlierSetAside' });
    expect(keepSaid({ result: 'refused', code: 'AF-RECOVER-004' }, false, false)).toBeNull();
  });

  it('says a copy not kept once, and nothing of a copy kept, removed or skipped (R8)', () => {
    expect(keepSaid({ result: 'refused', code: 'AF-RECOVER-004' }, false)).toEqual({ kind: 'recoveryNotKept', code: 'AF-RECOVER-004' });
    expect(keepSaid({ result: 'refused', code: 'AF-RECOVER-004' }, true)).toBeNull();
    expect(keepSaid({ result: 'kept' }, false)).toBeNull();
    expect(keepSaid({ result: 'removed' }, false)).toBeNull();
    expect(keepSaid({ result: 'skipped' }, false)).toBeNull();
  });
});
