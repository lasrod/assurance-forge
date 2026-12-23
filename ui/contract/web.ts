// The browser's core, WebAssembly in its worker: src/core/wasmCore.ts.
import { createWasmCore } from '../src/core/wasmCore';
import { page } from './page';

void page('web', (fonts) => createWasmCore(fonts, 'en'), async (core) => {
  const response = await fetch('/samples/sacm/prechecks.sacm.xmi');
  const opened = await core.open(new Uint8Array(await response.arrayBuffer()), 'prechecks.sacm.xmi');
  return { name: 'prechecks.sacm.xmi', result: opened };
});
