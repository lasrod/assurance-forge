// Which build the site has now (#1382), asked after a start failed: a page
// opened before a deploy asks for files that went with the build before it.

/** What the site is now, as its version.json says: read after a failure, null where it could not be. */
export interface SiteBuild {
  version: string;
  commit: string;
  date: string;
}

/** How long the site is asked what it is now. */
export const SITE_BUILD_MS = 5000;

/** The site's build, or null: no answer in time, or one that is no build's. */
export async function siteBuild(get: typeof fetch = fetch): Promise<SiteBuild | null> {
  const late = new AbortController();
  const timer = setTimeout(() => late.abort(), SITE_BUILD_MS);
  try {
    const answer = await get('/version.json', { cache: 'no-store', signal: late.signal });
    if (!answer.ok) return null;
    const { version, commit, date } = (await answer.json()) as Partial<Record<keyof SiteBuild, unknown>>;
    const text = (value: unknown, shape: RegExp) => (typeof value === 'string' && shape.test(value) ? value : null);
    const read = { version: text(version, /^[0-9A-Za-z.+-]{1,60}$/), commit: text(commit, /^[0-9a-f]{40}$/), date: text(date, /^\d{4}-\d{2}-\d{2}$/) };
    return read.version !== null && read.commit !== null ? { version: read.version, commit: read.commit, date: read.date ?? '' } : null;
  } catch {
    return null;
  } finally {
    clearTimeout(timer);
  }
}

/** Whether the site is known to have another build than this page's. */
export const updated = (site: SiteBuild | null, page: { commit: string }): boolean => site !== null && page.commit !== '' && site.commit !== page.commit;
