import { describe, expect, it } from 'vitest';
import { inOrder } from './inOrder';

const later = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));

describe('inOrder', () => {
  it('runs each work after the one before has ended, a slow one first included', async () => {
    const run = inOrder();
    const done: string[] = [];
    // As two replacements of the case: the first waits longer before it
    // changes the core, and must still change it first.
    const first = run(async () => {
      await later(20);
      done.push('first');
      return 1;
    });
    const second = run(async () => {
      done.push('second');
      return 2;
    });
    expect(await Promise.all([first, second])).toEqual([1, 2]);
    expect(done).toEqual(['first', 'second']);
  });

  it('runs the next work when one fails, and gives the failure to its caller', async () => {
    const run = inOrder();
    const failed = run(async () => {
      throw new Error('no');
    });
    await expect(failed).rejects.toThrow('no');
    expect(await run(async () => 'after')).toBe('after');
  });
});
