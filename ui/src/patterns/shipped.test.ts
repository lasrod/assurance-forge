import { describe, expect, it } from 'vitest';
import { shippedPatterns } from './shipped';

const OWN = 'argument-over-each-item.sacm';

describe('the shipped patterns', () => {
  it('has the further ones after its own, with ids of their own', async () => {
    const all = await shippedPatterns(async () => [
      { name: 'z.sacm', text: 'z' },
      { name: OWN, text: 'another' },
    ]);
    expect(all.map(({ name }) => name)).toEqual([OWN, 'z.sacm', OWN]);
    expect(new Set(all.map(({ id }) => id)).size).toBe(3);
    expect(all[2]!.text).toBe('another');
  });

  it('keeps its own where the further ones cannot be loaded, and asks again', async () => {
    let asked = 0;
    const further = async () => {
      asked += 1;
      if (asked === 1) throw new Error('offline');
      return [{ name: 'z.sacm', text: 'z' }];
    };
    expect((await shippedPatterns(further)).map(({ name }) => name)).toEqual([OWN]);
    expect((await shippedPatterns(further)).map(({ name }) => name)).toEqual([OWN, 'z.sacm']);
  });
});
