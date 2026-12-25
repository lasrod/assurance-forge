// The asks to read the case in a language (#1690), which may come faster
// than the diagram is drawn: only the last draws.

export interface LanguageAsk {
  /** The file it was asked of is still the one open. */
  current: () => boolean;
  /** Tells the core. Answers whether it read the case in another until then. */
  tell: () => Promise<boolean>;
  /** Reads what the core has now and shows it, unless no longer `wanted`; answers whether it did. */
  draw: (wanted: () => boolean) => Promise<boolean>;
  fail: (error: unknown) => void;
}

/**
 * Runs the asks. What the core was told and the page has not drawn, as
 * another ask came or the drawing failed, is still to be drawn: the next ask
 * does it, though the core answers that it reads that language already.
 */
export function languageAsks(): (ask: LanguageAsk) => Promise<void> {
  let last = 0;
  let undrawn = false;
  return async ({ current, tell, draw, fail }) => {
    const mine = (last += 1);
    const wanted = () => mine === last && current();
    try {
      if (await tell()) undrawn = true;
      if (undrawn && wanted() && (await draw(wanted))) undrawn = false;
    } catch (error) {
      if (wanted()) fail(error);
    }
  };
}
