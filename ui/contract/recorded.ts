// A core whose every call is written down: what was asked and what came
// back, as the page gets it (docs/testing/contract.md).

import type { Core } from '../src/core/Core';

/** A call and its answer. */
export interface Said {
  /** The part of the run it belongs to. */
  part: string;
  call: string;
  asked: unknown[];
  answer: unknown;
}

/** What one runtime said, start to end. */
export interface Transcript {
  runtime: string;
  /** Each member of the core: how it is served there. */
  members: Record<string, string>;
  said: Said[];
  /** What each save left where the user keeps files, by its name. */
  files: Record<string, string>;
}

/** `value` as it crossed: undefined told apart from null, bytes by their length. */
export function plain(value: unknown): unknown {
  if (value === undefined) return '(undefined)';
  if (value instanceof Uint8Array) return `(${value.length} bytes)`;
  if (value instanceof Map) return ['(map)', ...[...value.entries()].map(plain)];
  if (typeof value === 'bigint') return `(bigint ${value})`;
  if (Array.isArray(value)) return value.map(plain);
  if (value !== null && typeof value === 'object') {
    const entries = Object.entries(value).sort(([a], [b]) => (a < b ? -1 : 1));
    return Object.fromEntries(entries.map(([key, each]) => [key, plain(each)]));
  }
  return value;
}

const kindOf = (value: unknown) => (value === null ? 'null' : typeof value);

/** How `core` serves each member of the interface, the parts of an object by its name and theirs. */
export function membersOf(core: Core): Record<string, string> {
  const members: Record<string, string> = {};
  for (const [name, value] of Object.entries(core)) {
    members[name] = kindOf(value);
    if (value === null || typeof value !== 'object') continue;
    for (const [part, inner] of Object.entries(value)) members[`${name}.${part}`] = kindOf(inner);
  }
  return Object.fromEntries(Object.entries(members).sort(([a], [b]) => (a < b ? -1 : 1)));
}

/** `core`, writing each call into `said` under the part `named` last. */
export function recorded(core: Core, said: Said[]): { core: Core; part(name: string): void } {
  let part = '';
  const wrap = <T extends object>(target: T, prefix: string): T =>
    new Proxy(target, {
      get(inner, key) {
        const value = Reflect.get(inner, key) as unknown;
        if (typeof key !== 'string') return value;
        if (value !== null && typeof value === 'object') return wrap(value, `${prefix}${key}.`);
        if (typeof value !== 'function') return value;
        return (...args: unknown[]) => {
          const entry: Said = { part, call: `${prefix}${key}`, asked: args.map(plain), answer: '(no answer)' };
          said.push(entry);
          const answered = (Reflect.apply(value, inner, args) as unknown);
          if (!(answered instanceof Promise)) return answered;
          return answered.then(
            (answer) => {
              // A call that gives nothing gives undefined from the worker and
              // null from Tauri: either is nothing.
              entry.answer = plain(answer ?? null);
              return answer as unknown;
            },
            (error: unknown) => {
              entry.answer = `(rejected) ${String(error)}`;
              return null;
            },
          );
        };
      },
    });
  return { core: wrap(core, ''), part: (name) => (part = name) };
}
