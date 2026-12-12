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

/** What the core says when a layout wants the Japanese faces (af-api's `FACES_WANTED`). */
export const FACES_WANTED = 'faces-wanted';

/** Whether `error`, thrown by the core, says it wants the Japanese faces. */
export function wantsFaces(error: unknown): boolean {
  return error instanceof Error && error.message === FACES_WANTED;
}

/**
 * `core`, its layouts that want the Japanese faces answered once `faces` has
 * fetched them and handed them in, and asked again: once, since the faces
 * are then in. `faces` gives the same promise to every call until it fails.
 * The interface turned to Japanese fetches them at once, whatever the case.
 */
export function facesOnDemand(core: Core, faces: () => Promise<void>): Core {
  /** `call` answered, or, if it wants the faces, answered again once they are in. */
  const again =
    <A extends unknown[], R>(call: (...args: A) => Promise<R>, wanted: (answer: R) => boolean) =>
    async (...args: A): Promise<R> => {
      let answer: R;
      try {
        answer = await call(...args);
      } catch (error) {
        if (!wantsFaces(error)) throw error;
        await faces();
        return call(...args);
      }
      if (!wanted(answer)) return answer;
      await faces();
      return call(...args);
    };
  const refused = (answer: { result?: string; kind?: string; code?: string }) => (answer.result === 'refused' || answer.kind === 'refused') && answer.code === FACES_WANTED;
  return {
    ...core,
    diagram: again(core.diagram, () => false),
    patternPreview: again(core.patternPreview, refused),
    exportSvg: again(core.exportSvg, refused),
    exportPage: again(core.exportPage, refused),
    setLanguage: async (language) => {
      // Fetched at once, not waited for: the diagram waits if it wants them.
      if (language === 'ja') faces().catch(() => undefined);
      return core.setLanguage(language);
    },
  };
}
