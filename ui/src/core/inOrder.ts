// Work that must run one at a time, in the order it was asked for: each
// starts once the one before it has ended, however that ended.

/** A runner whose works run in the order they were handed to it. */
export function inOrder(): <T>(work: () => Promise<T>) => Promise<T> {
  let last: Promise<unknown> = Promise.resolve();
  return <T>(work: () => Promise<T>): Promise<T> => {
    const next = last.then(work, work);
    last = next.catch(() => undefined);
    return next;
  };
}
