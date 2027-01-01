import { defineConfig, devices } from '@playwright/test';
import { reviewerSet } from './e2e/reviewer';

// Its own port, which the nightly run sets (docs/testing/nightly.md).
const port = Number(process.env.AF_CAPTURE_PORT) || 4175;
// IPv4 loopback, not the name localhost, as playwright.config.ts says (#912).
const HOST = '127.0.0.1';

// Screenshots for review (e2e/capture), run by `pnpm verify`: one browser,
// one worker, the pixel ratio fixed at 1, so two runs compare image to image.
// Like the browser tests, it drives the production build made with `--mode e2e`.
export default defineConfig({
  testDir: 'e2e/capture',
  workers: 1,
  reporter: 'list',
  timeout: 120_000,
  outputDir: 'test-results/capture',
  // Every timed case written as not measured, once per run, before the
  // timings replace them (e2e/capture/timing-setup.ts).
  globalSetup: './e2e/capture/timing-setup.ts',
  // With a reviewer's name set, as playwright.config.ts has it (#1925).
  use: { baseURL: `http://${HOST}:${port}`, deviceScaleFactor: 1, trace: 'retain-on-failure', storageState: reviewerSet(`http://${HOST}:${port}`) },
  projects: [{ name: 'chromium', use: { ...devices['Desktop Chrome'], deviceScaleFactor: 1 } }],
  // --bypass-lock: the browser tests' previews may run beside this one (playwright.config.ts).
  webServer: {
    command: `pnpm exec vite preview --outDir dist-e2e --host ${HOST} --port ${port} --strictPort --bypass-lock`,
    url: `http://${HOST}:${port}/`,
    reuseExistingServer: false,
  },
});
