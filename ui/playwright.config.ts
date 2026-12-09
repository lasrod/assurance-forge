import { defineConfig, devices, webkit } from '@playwright/test';
import { releaseExitedBrowserPipes } from './e2e/browserPipes';

// The port and the workers can be set from outside, as the nightly run does
// (docs/testing/nightly.md): its own port, so a preview left on 4174 by
// another checkout cannot stop it, and fewer workers, so the machine stays usable.
const port = Number(process.env.AF_E2E_PORT) || 4174;

// A WebKit process left by the browser on Windows can hold its pipes open
// after the browser exits, and the worker then never exits (#916). Windows
// only, where it was seen; and WebKit's path is asked for there alone, since
// Playwright throws on a platform it has no WebKit for.
if (process.platform === 'win32') releaseExitedBrowserPipes(webkit.executablePath());

// The browser checks run against the production build made with `--mode e2e`,
// which adds the test hook (src/testHook.ts) and nothing else.
export default defineConfig({
  testDir: 'e2e',
  // Screenshots for review, run by `pnpm verify` (playwright.capture.config.ts).
  testIgnore: 'capture/**',
  fullyParallel: true,
  // More workers made WebKit on Windows close its browser at page.goto, in a
  // different test each run.
  workers: Number(process.env.AF_E2E_WORKERS) || 4,
  // In CI a shared runner can be slow enough to miss a timing-bound wait: a
  // failed test is tried twice more, and one that then passes is reported as
  // flaky. Never locally, or in the nightly run, where a failure is a failure.
  retries: process.env.CI ? 2 : 0,
  reporter: 'list',
  // A failure keeps its trace, which `pnpm verify` puts in its report. Its
  // own folder: the capture run empties another.
  outputDir: 'test-results/e2e',
  use: { baseURL: `http://localhost:${port}`, trace: 'retain-on-failure' },
  // Chromium, Firefox and WebKit (the nearest stand-in for Tauri on macOS and Linux): plan decision D1.
  projects: [
    { name: 'chromium', use: { ...devices['Desktop Chrome'] } },
    { name: 'firefox', use: { ...devices['Desktop Firefox'] } },
    { name: 'webkit', use: { ...devices['Desktop Safari'] } },
  ],
  webServer: {
    command: `pnpm exec vite preview --outDir dist-e2e --port ${port} --strictPort`,
    port,
    reuseExistingServer: false,
  },
});
