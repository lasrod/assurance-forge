import { describe, expect, it, vi } from 'vitest';
import { CASE_BYTES_MAX, PATTERN_BYTES_MAX, REPORT_BYTES_MAX, caseTooLarge, readCapped, reportTooLarge } from './fileCaps';
import { wordRefusal } from '../i18n/refusals';
import { translate } from '../i18n/messages';

/** A file of `size` bytes that says whether it was read. */
function file(size: number, bytes = new Uint8Array(Math.min(size, 16))) {
  const arrayBuffer = vi.fn(() => Promise.resolve(bytes.buffer));
  return { size, arrayBuffer };
}

describe('readCapped (#910, SD14)', () => {
  it('reads a file at its cap', async () => {
    const at = file(16, new Uint8Array(16).fill(7));
    const read = await readCapped(at, 16);
    expect(read).toEqual({ kind: 'bytes', bytes: new Uint8Array(16).fill(7) });
    expect(at.arrayBuffer).toHaveBeenCalledOnce();
  });

  it('refuses a file one byte over its cap by its size, without reading it', async () => {
    const over = file(CASE_BYTES_MAX + 1);
    expect(await readCapped(over, CASE_BYTES_MAX)).toEqual({ kind: 'tooLarge', size: CASE_BYTES_MAX + 1 });
    expect(over.arrayBuffer).not.toHaveBeenCalled();
  });

  it('refuses a file of several gigabytes without reading it', async () => {
    const huge = file(6 * 1024 * 1024 * 1024);
    expect((await readCapped(huge, REPORT_BYTES_MAX)).kind).toBe('tooLarge');
    expect(huge.arrayBuffer).not.toHaveBeenCalled();
  });

  it('refuses what it read past the cap, as a file that grew', async () => {
    const grew = file(4, new Uint8Array(8));
    expect(await readCapped(grew, 4)).toEqual({ kind: 'tooLarge', size: 8 });
  });

  it('rejects as the read does when the file cannot be read', async () => {
    const gone = { size: 1, arrayBuffer: () => Promise.reject(new Error('NotReadableError')) };
    await expect(readCapped(gone, PATTERN_BYTES_MAX)).rejects.toThrow('NotReadableError');
  });
});

describe('the refusals of a file over its cap', () => {
  it('refuses a case with libSACM’s code, its size and the cap, worded in English and Japanese', () => {
    const refused = caseTooLarge(CASE_BYTES_MAX + 1);
    expect(refused).toEqual({
      result: 'refused',
      code: 'SACM-SEC-003',
      template: 'SACM-SEC-003/input-bytes',
      arguments: [
        { name: 'size', value: { type: 'count', value: 33554433 } },
        { name: 'max', value: { type: 'count', value: 33554432 } },
      ],
      line: null,
      column: null,
    });
    if (refused.result !== 'refused') throw new Error('refused');
    expect(wordRefusal(refused, 'en')).toBe(
      'The file passes a limit of what this version reads: its size, depth, elements, namespaces, attributes, or what reading it reports. (size: 33554433, max: 33554432) [SACM-SEC-003]',
    );
    expect(wordRefusal(refused, 'ja')).toMatch(/^ファイルがこのバージョンで読める上限.*\(size: 33554433, max: 33554432\) \[SACM-SEC-003\]$/);
  });

  it('refuses a report with AF-REPORT-012, its size and the cap', () => {
    const refused = reportTooLarge(REPORT_BYTES_MAX + 1);
    expect(refused).toEqual({ result: 'refused', code: 'AF-REPORT-012', arguments: ['67108865', '67108864'] });
    expect(translate('en', 'AF-REPORT-012', { 0: '67108865', 1: '67108864' })).toContain('67108865');
  });
});
