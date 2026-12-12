// The Japanese measured faces as the build makes them (vite.config.ts,
// `japaneseFaces`; #1124).
declare module 'virtual:af-japanese-faces' {
  export const japaneseFontUrls: { japaneseRegular: string; japaneseSemiBold: string };
  export const japaneseFontSizes: { japaneseRegular: number; japaneseSemiBold: number };
  /** The characters the two faces have, as the core finds them: each range as the gap before it and its length less one (`coverageOf`). */
  export const japaneseCoverage: number[];
}
