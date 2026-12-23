// The changelog of the build (#1577): `/changelog.json`, made by the build
// (scripts/changelog.mjs) and read once a session. It is asked for when the
// page is idle after the start, as there is no service worker: Help ▸ What's
// New… then shows it with no connection too.

/** A part of an entry, drawn as text: never as HTML. */
export type Part = { type: 'text' | 'code'; text: string } | { type: 'strong' | 'emphasis'; parts: Part[] } | { type: 'link'; text: string; href: string };

/** The groups of a release, in the order a release writes them. */
export const GROUPS = ['Upgrading', 'Added', 'Changed', 'Deprecated', 'Removed', 'Fixed', 'Security'] as const;
export type Group = (typeof GROUPS)[number];

/** One release: its version and date, both empty for what is not yet released, what it says first, and its groups. */
export interface Release {
  version: string;
  date: string;
  about: Part[][];
  groups: { name: Group; entries: Part[][] }[];
}

export interface Changelog {
  releases: Release[];
}

const object = (value: unknown): value is Record<string, unknown> => typeof value === 'object' && value !== null;
const list = <V>(value: unknown, is: (each: unknown) => each is V): value is V[] => Array.isArray(value) && value.every(is);

function isPart(value: unknown): value is Part {
  if (!object(value)) return false;
  if (value.type === 'strong' || value.type === 'emphasis') return list(value.parts, isPart);
  return typeof value.text === 'string' && (value.type === 'text' || value.type === 'code' || (value.type === 'link' && typeof value.href === 'string'));
}
const isParts = (value: unknown): value is Part[] => list(value, isPart);
const isGroup = (value: unknown): value is Release['groups'][number] => object(value) && GROUPS.some((name) => name === value.name) && list(value.entries, isParts);
const isRelease = (value: unknown): value is Release =>
  object(value) && typeof value.version === 'string' && typeof value.date === 'string' && list(value.about, isParts) && list(value.groups, isGroup);

/** Whether `value` is what `/changelog.json` holds, in its shape. */
export const isChangelog = (value: unknown): value is Changelog => object(value) && list(value.releases, isRelease) && value.releases.length > 0;

/** How long the build has to answer: one that never does is said not to have, and asked again. */
export const CHANGELOG_MS = 10_000;

let asked: Promise<Changelog> | null = null;

/** The changelog, asked for once; one that did not come is asked for again. */
export function changelog(): Promise<Changelog> {
  asked ??= fetch(new URL('changelog.json', document.baseURI), { signal: AbortSignal.timeout(CHANGELOG_MS) })
    .then((response) => (response.ok ? response.json() : Promise.reject(new Error(String(response.status)))))
    .then((value: unknown) => (isChangelog(value) ? value : Promise.reject(new Error('not a changelog'))))
    .catch((error: unknown) => {
      asked = null;
      throw error;
    });
  return asked;
}

/** Asks for the changelog when the page is next idle, so it is here with no connection later. Answers how to take it back. */
export function changelogWhenIdle(): () => void {
  const ask = () => void changelog().catch(() => undefined);
  // WebKit has no requestIdleCallback.
  if (typeof requestIdleCallback === 'function') {
    const idle = requestIdleCallback(ask, { timeout: 10_000 });
    return () => cancelIdleCallback(idle);
  }
  const later = setTimeout(ask, 2000);
  return () => clearTimeout(later);
}
