// What the build is (#562): the version, the date of its commit, the commit,
// and whether it is the daily build of main. ui/vite.config.ts puts it in
// as `__AF_BUILD__` and writes the same as `/version.json` beside the page;
// the welcome page shows it, so a person can say which build they are on.

import type { MessageKey } from './i18n/messages';

export interface BuildInfo {
  version: string;
  /** `daily` for the daily build of main, `release` for a release, empty for any other build. */
  channel: '' | 'daily' | 'release';
  /** The commit, 40 hexadecimal digits, or empty where the build had no git. */
  commit: string;
  /** The commit's date, YYYY-MM-DD (UTC), or empty. */
  date: string;
}

declare const __AF_BUILD__: BuildInfo;

export const BUILD: BuildInfo = __AF_BUILD__;

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** The build as one line: "Daily build · 0.4.0-dev · 2026-12-12 · ec8f18f", what it lacks left out. */
export function buildLine(t: T, build: BuildInfo = BUILD): string {
  return [build.channel === 'daily' ? t('buildDaily') : '', build.version, build.date, build.commit.slice(0, 7)].filter((part) => part !== '').join(' · ');
}
