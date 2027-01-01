import { expect, type Page } from '@playwright/test';

/** Keep the requested call and those behind it pending until the action being tested.
 * Preserve the real worker's FIFO order and any slow read. Otherwise on
 * a busy runner it can finish before Playwright has even pressed a key. */
export async function holdWorkerQueue(page: Page, method: 'problems' | 'setText' | 'confirmTogether', count = 1) {
  const release = await page.evaluateHandle((method) => {
    const send = Worker.prototype.postMessage;
    const queue: (() => void)[] = [];
    Worker.prototype.postMessage = function (this: Worker, ...args: unknown[]) {
      const call = args[0] as { method?: string } | null;
      if (!queue.length && call?.method !== method) return Reflect.apply(send, this, args);
      queue.push(() => Reflect.apply(send, this, args));
    } as typeof send;
    return (last: boolean) => {
      if (last) Worker.prototype.postMessage = send;
      const batch = queue.splice(0);
      for (const post of batch) post();
      return batch.length;
    };
  }, method);
  return async () => {
    const last = --count === 0;
    expect(await release.evaluate((resume, last) => resume(last), last)).toBeGreaterThan(0);
    if (last) await release.dispose();
  };
}

/** Keeps the calls of `method` alone from the worker, others going past them, until released: how many wait, and their release. */
export async function holdWorkerCalls(page: Page, method: 'diagram' | 'history' | 'reviewSaved') {
  const held = await page.evaluateHandle((method) => {
    const send = Worker.prototype.postMessage;
    const waiting: (() => void)[] = [];
    Worker.prototype.postMessage = function (this: Worker, ...args: unknown[]) {
      if ((args[0] as { method?: string } | null)?.method !== method) return Reflect.apply(send, this, args);
      waiting.push(() => Reflect.apply(send, this, args));
    } as typeof send;
    return {
      waiting: () => waiting.length,
      release: () => {
        Worker.prototype.postMessage = send;
        for (const post of waiting.splice(0)) post();
      },
    };
  }, method);
  return {
    waiting: () => held.evaluate((each) => each.waiting()),
    release: async () => {
      await held.evaluate((each) => each.release());
      await held.dispose();
    },
  };
}
