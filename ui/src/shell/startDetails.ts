// What a start that failed in the browser says (#1382): what was seen and
// what to do, by its cause's code, and the details a person may copy for
// whoever helps them. The details are made here and sent nowhere, and hold
// only what is listed: nothing of a case, no address beyond the site's own,
// no error's message.

import type { StartCause } from '../core/startCause';
import type { StartSnapshot } from '../core/startProgress';
import type { SiteBuild } from '../core/siteBuild';
import type { MessageKey } from '../i18n/messages';
import type { BuildName } from './build';

/** What was seen and what to do of it, as messages. */
export function advice(cause: StartCause, siteUpdated: boolean): { seen: MessageKey; next: MessageKey } {
  // Another build is there: the files this page asks for went with the last one.
  const next = (key: MessageKey): MessageKey => (siteUpdated ? 'startupNextUpdated' : key);
  switch (cause.code) {
    case 'AF-START-001': {
      const { status } = cause;
      if (status === 404 || status === 410) return { seen: 'startupMissing', next: next('startupNextReload') };
      if (status === 401 || status === 403 || status === 407 || status === 451) return { seen: 'startupRefused', next: 'startupNextNetwork' };
      return { seen: 'startupServer', next: 'startupNextWait' };
    }
    case 'AF-START-002':
      return { seen: 'startupNoAnswer', next: 'startupNextNetwork' };
    case 'AF-START-003':
      return { seen: 'startupInterrupted', next: 'startupNextNetwork' };
    case 'AF-START-004':
      return { seen: 'startupPageInstead', next: 'startupNextNetwork' };
    case 'AF-START-005':
      return { seen: 'startupScript', next: next('startupNextNetwork') };
    case 'AF-START-006':
      return { seen: 'startupBrowser', next: 'startupNextBrowser' };
    case 'AF-START-007':
      return { seen: 'startupCore', next: 'startupNextReload' };
    case 'AF-START-008':
      return { seen: 'startupFont', next: 'startupNextReload' };
  }
}

/** Whether what to do is, in the end, to report it: the page then links where. */
export const toReport = (next: MessageKey): boolean => next === 'startupNextReload' || next === 'startupNextBrowser';

/** The guide's page of the codes, in the details for whoever is given them. */
export const DID_NOT_START_GUIDE = 'https://lasrod.github.io/assurance-forge/user-guide/did-not-start/';

const build = ({ version, commit, date }: SiteBuild) => [version, date, commit.slice(0, 7)].filter((part) => part !== '').join(' · ');

/** The details as text, in English for whoever helps, whatever the page's language. */
export function startDetails(cause: StartCause, snapshot: StartSnapshot, page: BuildName, site: SiteBuild | null, where: { origin: string; browser: string; at: Date }): string {
  const files = Object.values(snapshot.files);
  const loaded = files.reduce((sum, file) => sum + file.loaded, 0);
  const total = files.reduce((sum, file) => sum + file.total, 0);
  const lines: Array<[string, string | number | null]> = [
    ['Code', cause.code],
    ['HTTP status', cause.status],
    ['File', cause.file],
    ['Error', cause.error],
    ['Downloaded', `${loaded} of ${total} bytes, ${files.filter((file) => file.done).length} of ${files.length} files`],
    ['Site', where.origin],
    ['This page', build(page)],
    ['The site now', site ? build(site) : 'not known'],
    ['Browser', where.browser.slice(0, 300)],
    ['Time', where.at.toISOString()],
    ['About the codes', DID_NOT_START_GUIDE],
  ];
  return ['Assurance Forge did not start', ...lines.filter(([, value]) => value !== null).map(([name, value]) => `${name}: ${value}`)].join('\n');
}
