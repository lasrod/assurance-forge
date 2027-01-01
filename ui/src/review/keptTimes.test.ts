import { describe, expect, it } from 'vitest';
import { keptTimes } from './keptTimes';

describe('the times of the reviews kept (#1821)', () => {
  const noon = new Date(2026, 11, 27, 12, 0, 0).getTime();

  it('are to the second where that tells them apart', () => {
    const times = [noon, noon + 1000];
    expect(keptTimes(times, 'en')).toEqual(times.map((at) => new Date(at).toLocaleString('en')));
  });

  for (const language of ['en', 'ja']) {
    it(`differ for those of one second, and of one millisecond, and only for those (${language})`, () => {
      const said = keptTimes([noon + 2000, noon + 900, noon + 100, noon + 100], language);
      expect(new Set(said).size).toBe(4);
      expect(said[0]).toBe(new Date(noon + 2000).toLocaleString(language));
      expect(said[1]).toContain('.900');
      expect(said[2]).toMatch(/\.100.* \(1\)$/);
      expect(said[3]).toMatch(/\.100.* \(2\)$/);
    });
  }
});
