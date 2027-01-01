// The evidence: where it is, its artifact, what it cites, and what a report
// covers.
import type { CoversAnswer, CoversSaid } from '../properties/Covers';
import { useCallback } from 'react';
import type { ArtifactField, CaseInputs, CitableEvidence } from '../core/Core';
import type { TextOutcome } from '../properties/textDraft';
import type { DocumentState, EditShown } from './documentState';
import type { Edits } from './edits';

export function useEvidenceCommands({ coreRef, shown, inflight, setState, edit }: Pick<Edits, 'coreRef' | 'shown' | 'inflight' | 'setState' | 'edit'>) {
  /**
   * Sets the location of the evidence `evidence` (W45, W46): in the Resource
   * `resource` it cites, or with none in a new one, in an artifact package
   * named `newPackageName` when the file has none. `onMade` hears the
   * revision an applied edit made, and what it created. The canvas keeps its view and selection.
   */
  const setLocation = useCallback(
    (evidence: string, resource: string | null, newPackageName: string, text: string, onShown: EditShown, shared?: string[], language?: string, onMade?: (revision: number, created: readonly string[]) => void) =>
      edit(
        async (on) => {
          const result = await on.setEvidenceLocation(evidence, resource, newPackageName, text, language);
          if (result.result === 'applied') onMade?.(result.revision, result.created);
          return result;
        },
        'location',
        evidence,
        'solution',
        onShown,
        { kind: 'locationChanged', shared },
      ),
    [edit],
  );
  /**
   * Sets the name, the version or the date of the Artifact `artifact` the
   * evidence `evidence` cites, or with none of the only one, or of a new one,
   * in an artifact package named `newPackageName` when the file has none
   * (W53): a name in `language` (LG6). `onMade` hears the revision an
   * applied edit made, for its Undo, and what it created. The canvas keeps its view and selection.
   */
  const setArtifact = useCallback(
    (
      evidence: string,
      artifact: string | null,
      newPackageName: string,
      field: ArtifactField,
      text: string,
      onShown: EditShown,
      shared?: string[],
      language?: string,
      onMade?: (revision: number, created: readonly string[]) => void,
    ) =>
      edit(
        async (on) => {
          const result = await on.setEvidenceArtifact(evidence, artifact, newPackageName, field, text, language);
          if (result.result === 'applied') onMade?.(result.revision, result.created);
          return result;
        },
        'location',
        evidence,
        'solution',
        onShown,
        { kind: 'artifactChanged', field, shared },
      ),
    [edit],
  );
  /**
   * What a piece of evidence may cite (W101, #1380), at the revision shown
   * once the edits on their way are answered: a field left by the click
   * that asked sends its text just before. Null when nothing is open or the
   * document changed before it came.
   */
  const citableEvidence = useCallback(async (): Promise<CitableEvidence | null> => {
    await Promise.allSettled([...inflight.current]);
    const on = coreRef.current;
    const revision = shown.current;
    if (!on || revision === null) return null;
    try {
      const answer = await on.citableEvidence();
      if (!answer || answer.revision !== revision || shown.current !== revision) return null;
      return answer;
    } catch {
      return null;
    }
  }, [coreRef, inflight, shown]);
  /**
   * The evidence `evidence` cites the Artifact or Resource `element` the
   * file holds already (W101): one undo step, the canvas keeping its view
   * and selection; `said` what the status says of it.
   */
  const citeEvidence = useCallback(
    async (
      evidence: string,
      element: string,
      onShown: EditShown,
      said: Extract<DocumentState, { kind: 'evidenceCited' }>,
    ): Promise<{ outcome: TextOutcome; code: string | null }> => {
      let code: string | null = null;
      const outcome = await edit(
        async (on) => {
          const result = await on.citeEvidence(evidence, element);
          if (result.result === 'refused') code = result.code;
          return result;
        },
        'location',
        evidence,
        'solution',
        onShown,
        said,
      );
      return { outcome, code };
    },
    [edit],
  );
  /**
   * The evidence `evidence` stops citing the Artifact or Resource `element`,
   * which stays in the file (W104, #1380): one undo step, the canvas keeping
   * its view and selection. `said`, what the status says of it, is said by
   * `publish`, once the caller has moved the focus (a screen reader cuts
   * short a status said before the focus moves); a refusal is said at once.
   */
  const stopCiting = useCallback(
    async (
      evidence: string,
      element: string,
      onShown: EditShown,
      said: Extract<DocumentState, { kind: 'evidenceUncited' }>,
    ): Promise<{ outcome: TextOutcome; code: string | null; publish: (() => void) | null }> => {
      let code: string | null = null;
      let made: number | null = null;
      // 'mark': an edit that says nothing of itself, its words left to `publish`.
      const outcome = await edit(
        async (on) => {
          const result = await on.stopCiting(evidence, element);
          if (result.result === 'refused') code = result.code;
          if (result.result === 'applied') made = result.revision;
          return result;
        },
        'mark',
        evidence,
        'solution',
        onShown,
      );
      const revision = made;
      // For the status line's Undo (UT3), with the revision it made; not
      // said over a later edit's words.
      const publish =
        outcome === 'applied' && revision !== null
          ? () => {
              if (shown.current === revision) setState({ ...said, made: revision });
            }
          : null;
      return { outcome, code, publish };
    },
    [edit, setState, shown],
  );
  /** What a report may be said to cover (V37, #1489), read as `citableEvidence` is; null when the document changed before it came. */
  const caseInputs = useCallback(async (): Promise<CaseInputs | null> => {
    await Promise.allSettled([...inflight.current]);
    const on = coreRef.current;
    const revision = shown.current;
    if (!on || revision === null) return null;
    try {
      const answer = await on.caseInputs();
      if (!answer || answer.revision !== revision || shown.current !== revision) return null;
      return answer;
    } catch {
      return null;
    }
  }, [coreRef, inflight, shown]);
  /**
   * The report `artifact`, which `evidence` cites, covers `cover.key` at
   * `cover.version`, or with null no longer covers it (W106, #1489): one undo
   * step. `said` is said by `publish`, as `stopCiting`'s is. `onMade` hears
   * the revision an applied edit made.
   */
  const setCovers = useCallback(
    async (
      evidence: string,
      artifact: string,
      cover: { key: string; name: string | null; language: string | null; version: string | null },
      onShown: EditShown,
      said: CoversSaid,
      onMade?: (revision: number) => void,
    ): Promise<CoversAnswer> => {
      let code: string | null = null;
      let made: number | null = null;
      const outcome = await edit(
        async (on) => {
          const result = await on.setCovers(artifact, cover.key, cover.name, cover.language, cover.version);
          if (result.result === 'refused') code = result.code;
          if (result.result === 'applied') {
            made = result.revision;
            onMade?.(result.revision);
          }
          return result;
        },
        'mark',
        evidence,
        'solution',
        onShown,
      );
      const revision = made;
      const publish =
        outcome === 'applied' && revision !== null
          ? () => {
              if (shown.current === revision) setState({ ...said, made: revision });
            }
          : null;
      return { outcome, code, publish };
    },
    [edit, setState, shown],
  );
  /**
   * Removes the Resource `resource`, which nothing cites, with what it holds
   * (W52), as its problem of `revision` offered; `name` is its name, if it
   * has one, for the status, in `language`. The canvas keeps its view and
   * selection.
   */
  const removeResource = useCallback(
    (resource: string, revision: number, name: string | null, onShown: EditShown, language?: string | null) =>
      // At the revision offered, as a renumbering: an edit made meanwhile refuses it (AF-EDIT-009).
      edit((on) => on.removeResource(resource, revision), 'mark', null, null, onShown, { kind: 'resourceRemoved', name, language }),
    [edit],
  );
  /**
   * Removes the Artifact `artifact`, which nothing cites, with what it holds
   * (W103, #1380), as its problem of `revision` offered; `name` is its name,
   * if it has one, for the status, in `language`. The canvas keeps its view
   * and selection.
   */
  const removeArtifact = useCallback(
    (artifact: string, revision: number, name: string | null, onShown: EditShown, language?: string | null) =>
      edit((on) => on.removeArtifact(artifact, revision), 'mark', null, null, onShown, { kind: 'artifactRemoved', name, language }),
    [edit],
  );
  return {
    setLocation,
    setArtifact,
    citableEvidence,
    citeEvidence,
    stopCiting,
    caseInputs,
    setCovers,
    removeResource,
    removeArtifact,
  };
}
