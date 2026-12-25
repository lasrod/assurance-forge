// The Web Worker of the browser's core: which compiled core it is. How a core
// is served to the page is serveCore.ts's.

import init, { WasmCore } from '../wasm/af_wasm';
// The export module's few lines of glue come with the worker; its
// WebAssembly is fetched only when its `default()` is first called.
import * as packer from '../wasm-export/af_export_wasm';
import { serveCore } from './serveCore';

// The file af-wasm's glue names, so the build has it once.
serveCore({ url: new URL('../wasm/af_wasm_bg.wasm', import.meta.url), init, Core: WasmCore, packer });
