// The browser tests' waits, longer where the run asks for longer ones.
//
// The nightly run (docs/testing/nightly.md) sets AF_E2E_EXPECT_TIMEOUT and
// AF_E2E_TEST_TIMEOUT above Playwright's 5 s and 30 s, as it shares the
// machine and has no retries (#1183), and so does CI, whose runner's browser
// at times stops answering for ten seconds or more (#1377).
// playwright.config.ts takes them for the waits a test does not set; a wait
// a test sets itself, `{ timeout: … }` or `test.setTimeout(…)`, is written
// as `wait(…)` or `testTime(…)`, which lengthen it by the same ratio
// (#1207), or as `exactly(…)` where the time is what the test asserts; the
// lint rule in eslint.config.js flags one written bare. Unset, as on a
// developer's machine, each is the value written.

/** Playwright's own wait for an expectation, and its time for a test. */
export const DEFAULT_EXPECT_TIMEOUT = 5_000;
export const DEFAULT_TEST_TIMEOUT = 30_000;

/** The run's wait for an expectation and time for a test, the defaults unless set. */
export const expectTimeout = configured('AF_E2E_EXPECT_TIMEOUT', DEFAULT_EXPECT_TIMEOUT);
export const testTimeout = configured('AF_E2E_TEST_TIMEOUT', DEFAULT_TEST_TIMEOUT);

// Never shorter than written: the waits were set for the slowest runner seen.
const expectRatio = Math.max(1, expectTimeout / DEFAULT_EXPECT_TIMEOUT);
const testRatio = Math.max(1, testTimeout / DEFAULT_TEST_TIMEOUT);

/** A wait of `ms` written in a test (an expectation's, a poll's, an action's), lengthened as the run's waits are. */
export function wait(ms: number): number {
  return ms * expectRatio;
}

/**
 * A test's own time of `ms`, lengthened as the run's test time is, or as its
 * waits are where that is more: a test that sets its time does so to outlast
 * its waits, and keeps doing so when they are lengthened.
 */
export function testTime(ms: number): number {
  return ms * Math.max(testRatio, expectRatio);
}

/**
 * A time the test holds to, never lengthened: a bound it asserts (an edit
 * answered at once, before what it must not wait for could be done), or a
 * probe that is not a wait for anything.
 */
export function exactly(ms: number): number {
  return ms;
}

function configured(name: string, fallback: number): number {
  return Number(process.env[name]) || fallback;
}
