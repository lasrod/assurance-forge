// The user's name for reviews, which every review asks for before anything is
// recorded (#1925): the browser tests start with one set, as a user has after
// the first time. A test of having none starts with `NO_REVIEWER`.

/** The name the tests review under. */
export const REVIEWER = 'Rin';

/** A browser's storage for the pages at `origins`, with the name set. */
export const reviewerSet = (...origins: string[]) => ({
  cookies: [],
  origins: origins.map((origin) => ({ origin, localStorage: [{ name: 'assurance-forge.reviewer.v1', value: REVIEWER }] })),
});

export const NO_REVIEWER = { cookies: [], origins: [] };
