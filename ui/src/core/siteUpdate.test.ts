import { describe, expect, it, vi } from 'vitest';
import { ASK_AGAIN_MS, RETRY_MS, createSiteUpdate } from './siteUpdate';

const OURS = 'a'.repeat(40);
const site = (commit: string) => ({ version: '1.0.0', commit, date: '2027-02-01' });

describe('whether the site has another build (#1568)', () => {
  it('is known once the site names another commit, told once, and not asked again', async () => {
    const read = vi.fn(async () => site('b'.repeat(40)));
    const update = createSiteUpdate(OURS, read);
    const told = vi.fn();
    update.subscribe(told);
    expect(update.known()).toBe(false);
    expect(await Promise.all([update.ask(), update.ask()])).toEqual([true, true]);
    expect(await update.ask()).toBe(true);
    expect(update.known()).toBe(true);
    expect(read).toHaveBeenCalledTimes(1);
    expect(told).toHaveBeenCalledTimes(1);
  });

  it('is not said of the same build, nor of a site that did not answer', async () => {
    expect(await createSiteUpdate(OURS, async () => site(OURS)).ask()).toBe(false);
    expect(await createSiteUpdate(OURS, async () => null).ask()).toBe(false);
  });

  it('never asks where the page’s build names no commit', async () => {
    const read = vi.fn(async () => site('b'.repeat(40)));
    let time = 0;
    const update = createSiteUpdate('', read, () => time);
    time += ASK_AGAIN_MS;
    update.returned();
    expect(await update.ask()).toBe(false);
    expect(read).not.toHaveBeenCalled();
  });

  it('asks again soon where the site could not be asked, as when the network is not back yet', async () => {
    let time = 0;
    const answers = [null, site('b'.repeat(40))];
    const update = createSiteUpdate(OURS, async () => answers.shift() ?? null, () => time);
    time = ASK_AGAIN_MS;
    update.returned();
    expect(await update.ask()).toBe(false);
    time += RETRY_MS - 1;
    update.returned();
    expect(answers).toHaveLength(1);
    time += 1;
    update.returned();
    expect(await update.ask()).toBe(true);
  });

  it('asks on a return only a while after it last asked', async () => {
    let time = 0;
    const read = vi.fn(async () => site(OURS));
    const update = createSiteUpdate(OURS, read, () => time);
    time = ASK_AGAIN_MS - 1;
    update.returned();
    expect(read).not.toHaveBeenCalled();
    time += 1;
    update.returned();
    expect(read).toHaveBeenCalledTimes(1);
    await update.ask();
    time += 1000;
    update.returned();
    expect(read).toHaveBeenCalledTimes(1);
  });
});
