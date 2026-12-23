// The desktop application's core, through Tauri: src/core/tauriCore.ts.
import { createTauriCore } from '../src/core/tauriCore';
import { page } from './page';

// The case it was started with is a copy of the run's own.
void page(
  'desktop',
  (fonts) => createTauriCore(fonts, 'en'),
  (core) => core.initialFile(),
);
