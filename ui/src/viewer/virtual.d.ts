// The viewer built on its own (vite.config.ts, `viewer()`): its script and its style.
declare module 'virtual:af-viewer' {
  export const script: string;
  export const style: string;
}
// The website kit's (X5): the viewer as an ES module defining <af-diagram>, and its style.
declare module 'virtual:af-viewer-kit' {
  export const script: string;
  export const style: string;
}
