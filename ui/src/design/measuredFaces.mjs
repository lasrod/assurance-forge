// The measured faces' files on disk, for the build (#1110): vite.config.ts
// records their sizes, which the startup splash counts their bytes against,
// and makes the Japanese faces' WOFF2 files from theirs (#1124).
// Here, beside index.ts, which imports the same files for the page: the
// interface reaches DATUM through this folder only.
import { statSync } from 'node:fs';
import { createRequire } from 'node:module';

const require = createRequire(import.meta.url);

/** The size of each measured face a start always downloads, by the name index.ts's `measuredFontUrls` gives it; 0 for one not there. */
export function measuredFaceSizes() {
  /** @param {string} file */
  const size = (file) => {
    try {
      return statSync(require.resolve(`@assurance-forge/datum-fonts/measured/${file}`)).size;
    } catch {
      return 0;
    }
  };
  return {
    sansRegular: size('IBMPlexSans-Regular.ttf'),
    sansSemiBold: size('IBMPlexSans-SemiBold.ttf'),
    monoRegular: size('IBMPlexMono-Regular.ttf'),
  };
}

/**
 * The two Japanese measured faces' TrueType files on disk (#1124), from
 * which the build makes the WOFF2 files the page fetches only once a text
 * needs them (vite.config.ts, `japaneseFaces`).
 */
export function japaneseFacePaths() {
  return {
    japaneseRegular: require.resolve('@assurance-forge/datum-fonts/measured/IBMPlexSansJP-Regular.ttf'),
    japaneseSemiBold: require.resolve('@assurance-forge/datum-fonts/measured/IBMPlexSansJP-SemiBold.ttf'),
  };
}
