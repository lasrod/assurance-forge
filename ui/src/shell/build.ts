// What the build is (#562): the version, the date of its commit, the commit,
// and whether it is the daily build of main. ui/vite.config.ts puts it in
// as `__AF_BUILD__` and writes the same as `/version.json` beside the page;
// the menu bar always shows which build it is (#1266) and the welcome page
// its date too, so a person, or a screenshot, says which build it is.

import type { MessageKey } from '../i18n/messages';

export interface BuildInfo {
  version: string;
  /** `daily` for the daily build of main, `release` for a release (the web application's and the desktop packages'), empty for any other build. */
  channel: '' | 'daily' | 'release';
  /** The commit, 40 hexadecimal digits, or empty where the build had no git. */
  commit: string;
  /** The commit's date, YYYY-MM-DD (UTC), or empty. */
  date: string;
  /** The release whose af-mcp the browser offers (#1465): a release's own, for the daily build the latest that has it, empty for any other. */
  agents: string;
}

/** What a build names itself by. */
export type BuildName = Omit<BuildInfo, 'agents'>;

declare const __AF_BUILD__: BuildInfo;

export const BUILD: BuildInfo = __AF_BUILD__;

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** The build as one line: "Daily build · 0.4.0-dev · 2026-12-12 · ec8f18f", what it lacks left out. */
export function buildLine(t: T, build: BuildName = BUILD): string {
  return [build.channel === 'daily' ? t('buildDaily') : '', build.version, build.date, build.commit.slice(0, 7)].filter((part) => part !== '').join(' · ');
}

/**
 * The build in the window's corner, short enough to be always there (#1266):
 * a release is its version ("0.4.0"), the daily build its commit ("Daily
 * build · ec8f18f"), and any other build says that it is neither
 * ("Development build · 0.4.0-dev · ec8f18f"). In its parts, each of which
 * stays whole where the line breaks.
 */
export function buildLabel(t: T, build: BuildName = BUILD): string[] {
  const commit = build.commit.slice(0, 7);
  if (build.channel === 'release') return [build.version];
  // A daily build made without git has no commit to name: its version instead.
  const parts = build.channel === 'daily' ? [t('buildDaily'), commit || build.version] : [t('buildDevelopment'), build.version, commit];
  return parts.filter((part) => part !== '');
}
