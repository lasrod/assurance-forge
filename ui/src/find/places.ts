// The way back from a result of Find (#1918, step 3): the places the user
// chose, not the results, which the list still has.

/** The most places kept. */
const MOST = 20;

/**
 * The places after a result was opened from `here`. `led` is where the last
 * result or Back led: a place Find itself led to is not one the user chose.
 */
export function keepPlace<P>(places: readonly P[], here: P, led: P | null, isSame: (a: P, b: P) => boolean): P[] {
  if (led !== null && isSame(here, led)) return [...places];
  return [...places, here].slice(-MOST);
}

/** The last place still there, and those left behind it: null when there is none. */
export function takePlace<P>(places: readonly P[], isThere: (place: P) => boolean): { place: P; left: P[] } | null {
  let at = places.length - 1;
  while (at >= 0 && !isThere(places[at]!)) at -= 1;
  return at === -1 ? null : { place: places[at]!, left: places.slice(0, at) };
}
