// The measured faces' files on disk, for the build (#1110): vite.config.ts
// records their sizes, which the startup splash counts their bytes against.
// Here, beside index.ts, which imports the same files for the page: the
// interface reaches DATUM through this folder only.
import { statSync } from 'node:fs';
import { createRequire } from 'node:module';

const require = createRequire(import.meta.url);

/** The size of each measured face, by the name index.ts's `measuredFontUrls` gives it; 0 for one not there. */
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
    japaneseRegular: size('IBMPlexSansJP-Regular.ttf'),
    japaneseSemiBold: size('IBMPlexSansJP-SemiBold.ttf'),
    monoRegular: size('IBMPlexMono-Regular.ttf'),
  };
}
