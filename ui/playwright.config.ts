import { defineConfig, devices, webkit } from '@playwright/test';
import { releaseExitedBrowserPipes } from './e2e/browserPipes';
import { reviewerSet } from './e2e/reviewer';
import { expectTimeout, testTimeout } from './e2e/waits';

// The port and the workers can be set from outside, as the nightly run does
// (docs/testing/nightly.md): its own port, so a preview left on 4174 by
// another checkout cannot stop it, and fewer workers, so the machine stays usable.
const port = Number(process.env.AF_E2E_PORT) || 4174;
// The server with the web application's headers (e2e/csp.spec.ts), 13 above:
// from 4174, 4184 (another checkout's scratch port) or the nightly run's 4194,
// it is 4187, 4197 or 4207, none of them a port another run takes (the
// capture server's 4175, the nightly run's 4195 and 4196).
const headersPort = port + 13;
// The servers listen on IPv4 loopback, and the pages are opened there: by
// the name localhost, Vite listened on ::1 alone while Firefox tried
// 127.0.0.1 first, and under load a page could fail to open with
// NS_ERROR_CONNECTION_REFUSED while its server was running (#912).
const HOST = '127.0.0.1';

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
  // The nightly run, with no retries on a machine its owner may be using,
  // waits longer, and so does CI (.github/workflows/ci.yml): Playwright's
  // 5 s for an expectation and 30 s for a test otherwise. Under load,
  // Firefox has taken over 5 s to open a sample (the core compiled, the
  // case read) in each night's run, a different test each time, and on 11
  // December over 30 s to make a page (#1183). On CI's Windows runner,
  // Chromium's page has stopped answering for ten seconds or more as a
  // sample opened or after an edit, then gone on: a test and both its
  // retries failed so (#1377). A wait or test time a test sets itself is
  // lengthened by the same ratio, written `wait(…)` and `testTime(…)`
  // (e2e/waits.ts, #1207).
  expect: { timeout: expectTimeout },
  timeout: testTimeout,
  reporter: 'list',
  // A failure keeps its trace, which `pnpm verify` puts in its report. Its
  // own folder: the capture run empties another.
  outputDir: 'test-results/e2e',
  // A review asks for a name before anything is recorded (#1925): the tests have one.
  use: { baseURL: `http://${HOST}:${port}`, trace: 'retain-on-failure', storageState: reviewerSet(`http://${HOST}:${port}`, `http://${HOST}:${headersPort}`) },
  // Chromium, Firefox and WebKit (the nearest stand-in for Tauri on macOS and Linux): plan decision D1.
  projects: [
    { name: 'chromium', use: { ...devices['Desktop Chrome'] } },
    // Firefox opens a case slowest under load: in CI too, with four browsers
    // on a runner, a page stuck "Laying out the diagram" past 5 s failed a
    // different test each run, Japanese more often (its fonts come on
    // demand), and each failure's new worker opened slower again (#1202).
    // The first tests of a shard, run while every worker's Firefox starts,
    // are slower still: 12 to 18 s on most runners, and over the 30 s of a
    // test, three tries in a row, on a slow one (#1248). It waits 20 s, and
    // a test has 60 s, or the nightly run's longer times. A project's
    // `expect` replaces the one above whole: what is added there is added
    // here too.
    {
      name: 'firefox',
      use: { ...devices['Desktop Firefox'] },
      expect: { timeout: Math.max(20_000, expectTimeout) },
      timeout: Math.max(60_000, testTimeout),
    },
    { name: 'webkit', use: { ...devices['Desktop Safari'] } },
  ],
  // Vite refuses a second preview of one project, whatever its port, unless
  // told it is meant (--bypass-lock): these two run together, and the capture
  // run's (playwright.capture.config.ts) may run beside them. Each still
  // fails on a port that is taken (--strictPort).
  webServer: [
    {
      command: `pnpm exec vite preview --outDir dist-e2e --host ${HOST} --port ${port} --strictPort --bypass-lock`,
      url: `http://${HOST}:${port}/`,
      reuseExistingServer: false,
    },
    // The same build with the web application's headers (deploy/web/_headers,
    // #562), as the hosting sends them: e2e/csp.spec.ts runs on it.
    {
      command: `pnpm exec vite preview --outDir dist-e2e --host ${HOST} --port ${headersPort} --strictPort --bypass-lock`,
      url: `http://${HOST}:${headersPort}/`,
      reuseExistingServer: false,
      env: { ...withoutUndefined(process.env), AF_PREVIEW_HEADERS: '1' },
    },
  ],
});

/** The environment with its unset names left out, as a server's `env` takes it. */
function withoutUndefined(env: NodeJS.ProcessEnv): Record<string, string> {
  return Object.fromEntries(Object.entries(env).filter((entry): entry is [string, string] => entry[1] !== undefined));
}
