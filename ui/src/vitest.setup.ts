// The unit tests' setup (vite.config.ts, test.setupFiles). No unit test
// makes a worker of the browser's: the core's worker is a port the test
// gives (createWasmCore, loadingWorker). One that tried would otherwise
// fail on whatever the environment's Worker is, or is not.
globalThis.Worker = class {
  constructor() {
    throw new Error('A unit test made a real Worker: give the code a port, or what makes one.');
  }
} as unknown as typeof Worker;
