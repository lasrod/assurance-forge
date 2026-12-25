// The Japanese faces on demand (#1124), in front of the browser's core: the
// web application starts with the Latin and mono faces only, and fetches the
// two Japanese faces once the interface is in Japanese or a text needs them.
// The core never measures a text without the face it is drawn with: a
// diagram, a pattern's preview or an export it would measure so is refused
// as `faces-wanted`, and answered here by handing the faces in and asking
// again. So the page waits for them before it draws such a case, and no node
// drawn ever changes size when they come. The desktop's core has every face
// from the start and is never wrapped.

import type { Core } from './Core';

/**
 * The characters the Japanese faces have, as the build tells them (each
 * range as the gap before it and its length less one), as the core takes
 * them: each range's first and last code point in turn.
 */
export function coverageOf(told: readonly number[]): Uint32Array {
  const flat = new Uint32Array(told.length - (told.length % 2));
  let last = -1;
  for (let at = 0; at + 1 < told.length; at += 2) {
    const first = last + 1 + told[at];
    last = first + told[at + 1];
    flat[at] = first;
    flat[at + 1] = last;
  }
  return flat;
}

/** What the core says when a layout wants the Japanese faces (af-api's `FACES_WANTED`). */
export const FACES_WANTED = 'faces-wanted';

/** Whether `error`, thrown by the core, says it wants the Japanese faces. */
export function wantsFaces(error: unknown): boolean {
  return error instanceof Error && error.message === FACES_WANTED;
}

/**
 * Whether the diagram is waiting for the Japanese faces: an open says it
 * waits for them only then, not while they come for another reason, such as
 * the interface turned to Japanese.
 */
export interface FacesWait {
  subscribe(listener: () => void): () => void;
  waiting(): boolean;
}

/** A [`FacesWait`] and what `facesOnDemand` tells it. */
export function createFacesWait(): FacesWait & { begin(): void; end(): void } {
  let count = 0;
  const listeners = new Set<() => void>();
  const told = (by: number) => {
    count += by;
    for (const listener of listeners) listener();
  };
  return {
    subscribe(listener) {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    waiting: () => count > 0,
    begin: () => told(1),
    end: () => told(-1),
  };
}

/**
 * `core`, its layouts that want the Japanese faces answered once `faces` has
 * fetched them and handed them in, and asked again: once, since the faces
 * are then in. `faces` gives the same promise to every call until it fails.
 * The interface turned to Japanese fetches them at once, whatever the case,
 * without waiting for them; `japaneseFaces` gives the same fetch. `wait`
 * hears while the diagram waits for them.
 */
export function facesOnDemand(core: Core, faces: () => Promise<void>, wait?: { begin(): void; end(): void }): Core {
  /** The faces, `wait` told meanwhile if `told`. */
  const fetched = async (told: boolean) => {
    if (!told || !wait) return faces();
    wait.begin();
    try {
      await faces();
    } finally {
      wait.end();
    }
  };
  /** `call` answered, or, if it wants the faces, answered again once they are in. */
  const again =
    <A extends unknown[], R>(call: (...args: A) => Promise<R>, wanted: (answer: R) => boolean, told = false) =>
    async (...args: A): Promise<R> => {
      let answer: R;
      try {
        answer = await call(...args);
      } catch (error) {
        if (!wantsFaces(error)) throw error;
        await fetched(told);
        return call(...args);
      }
      if (!wanted(answer)) return answer;
      await fetched(told);
      return call(...args);
    };
  const refused = (answer: { result?: string; kind?: string; code?: string }) => (answer.result === 'refused' || answer.kind === 'refused') && answer.code === FACES_WANTED;
  return {
    ...core,
    diagram: again(core.diagram, () => false, true),
    patternPreview: again(core.patternPreview, refused),
    exportSvg: again(core.exportSvg, refused),
    exportPage: again(core.exportPage, refused),
    setLanguage: async (language) => {
      // Fetched at once, not waited for: the change always finishes, and a
      // diagram that wants them waits for them, and fails if they fail.
      if (language === 'ja') faces().catch(() => undefined);
      return core.setLanguage(language);
    },
    readIn: async (language) => {
      // As above: the diagram of the texts read in Japanese will want them.
      if (language.split('-')[0].toLowerCase() === 'ja') faces().catch(() => undefined);
      return core.readIn(language);
    },
    japaneseFaces: faces,
  };
}
