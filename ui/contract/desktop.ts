// The desktop application's core, through Tauri: src/core/tauriCore.ts.
import { createTauriCore } from '../src/core/tauriCore';
import { page } from './page';

// The case it was started with, a copy of the run's own.
// It is gone by the end: asked for, it goes off the user's recent files.
void page(
  'desktop',
  (fonts) => createTauriCore(fonts, 'en'),
  (core) => core.initialFile(),
  async (core) => {
    for (const file of await core.recent.list()) if (/af-contract-/.test(file.location ?? '')) await core.recent.open(file.id, () => false);
  },
);
