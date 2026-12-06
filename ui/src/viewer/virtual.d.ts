// The viewer built on its own (vite.config.ts, `viewer()`): its script and its style.
declare module 'virtual:af-viewer' {
  export const script: string;
  export const style: string;
}
