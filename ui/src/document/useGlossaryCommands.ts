// The glossary: its terms, a pattern's parameters among them, and its
// categories.
import { useCallback } from 'react';
import type { Core, EditResult, GlossaryUses, TermField } from '../core/Core';
import type { TextOutcome } from '../properties/textDraft';
import type { DocumentState, EditShown, GlossaryAnswer } from './documentState';
import { IN_NO_LANGUAGE } from '../shared/caseText';
import type { Edits } from './edits';

/** The language a name first written is tagged with (W16), as the core's `af_terms::text::DEFAULT_LANGUAGE`. */
const ENGLISH = 'en';

export function useGlossaryCommands({ coreRef, shown, edit }: Pick<Edits, 'coreRef' | 'shown' | 'edit'>) {
  /**
   * A change of the glossary, shown as every edit is, the canvas keeping its
   * view and selection. Answers what the core made of it, with the element
   * an add made or the code of a refusal.
   */
  const glossaryEdit = useCallback(
    async (run: (on: Core) => Promise<EditResult>, onShown: EditShown, said?: DocumentState, onMade?: (revision: number) => void): Promise<GlossaryAnswer> => {
      let element: string | null = null;
      let code: string | null = null;
      const outcome = await edit(
        async (on) => {
          const result = await run(on);
          if (result.result === 'applied') {
            element = result.element;
            onMade?.(result.revision);
          }
          if (result.result === 'refused') code = result.code;
          return result;
        },
        'glossary',
        null,
        null,
        (before, next) => onShown(before, next, null, null),
        said,
      );
      return { outcome, element, code };
    },
    [edit],
  );
  /**
   * Adds a term written `text`, defined as `definition` in `language`, to
   * `packageId` or the file's one (W40); `newGlossary` when the file has none, and the status says one
   * was made for it.
   */
  const addTerm = useCallback(
    (packageId: string | null, newPackageName: string, text: string, definition: string, language: string, newGlossary: boolean, onShown: EditShown) =>
      glossaryEdit((on) => on.addTerm(packageId, newPackageName, text, definition, language), onShown, {
        kind: 'termAdded',
        name: text.trim(),
        // A term's text is in no language (LG7).
        language: IN_NO_LANGUAGE,
        newGlossary,
      }),
    [glossaryEdit],
  );
  /** Sets a text of the term `id` (W41). */
  const setTermText = useCallback(
    async (id: string, field: TermField, text: string, onShown: EditShown, language?: string, onMade?: (revision: number) => void): Promise<TextOutcome> =>
      (await glossaryEdit((on) => on.setTermText(id, field, text, language), onShown, undefined, onMade)).outcome,
    [glossaryEdit],
  );
  /** Sets the categories of the term `id` (W41). */
  const setTermCategories = useCallback(
    (id: string, categories: string[], onShown: EditShown) => glossaryEdit((on) => on.setTermCategories(id, categories), onShown),
    [glossaryEdit],
  );
  /** Removes the term `id`, named `name` in the status, in `language` (W43). */
  const removeTerm = useCallback(
    (id: string, name: string, onShown: EditShown, language?: string | null) =>
      glossaryEdit((on) => on.removeTerm(id), onShown, { kind: 'termRemoved', name, language }),
    [glossaryEdit],
  );
  /**
   * Declares `token` a parameter of the open pattern (W79), with
   * `definition`, in the file's glossary or a new one named
   * `newPackageName`. Answers the term made, or the refusal's code.
   */
  const declareParameter = useCallback(
    (token: string, definition: string, newPackageName: string, onShown: EditShown) =>
      glossaryEdit((on) => on.declareParameter(token, definition, newPackageName), onShown, { kind: 'parameterDeclared', token: token.trim() }),
    [glossaryEdit],
  );
  /** Removes the parameter `id`, written `token`, which no text uses (W43). */
  const removeParameter = useCallback(
    (id: string, token: string, onShown: EditShown) => glossaryEdit((on) => on.removeTerm(id), onShown, { kind: 'parameterRemoved', token }),
    [glossaryEdit],
  );
  /** Adds a glossary named `name` in `language`, one of the two (W110, #1602). Answers the glossary made. */
  const addGlossary = useCallback(
    (name: string, language: string, onShown: EditShown) =>
      glossaryEdit((on) => on.addGlossary(name, language), onShown, { kind: 'glossaryAdded', name: name.trim(), language }),
    [glossaryEdit],
  );
  /**
   * Renames the glossary `id` in `language` (W111, LG6), which leaves the
   * name in `written`; `retagged` when its language alone changes, which
   * the status then says as any change of the glossary.
   */
  const setGlossaryName = useCallback(
    (id: string, name: string, language: string, { written, retagged }: { written: string | null; retagged: boolean }, onShown: EditShown, onMade?: (revision: number) => void) =>
      glossaryEdit((on) => on.setGlossaryName(id, name, language), onShown, retagged ? undefined : { kind: 'glossaryRenamed', name: name.trim(), language: written }, onMade),
    [glossaryEdit],
  );
  /** Adds a category named `name`, placed as a term is (W42). */
  const addCategory = useCallback(
    (packageId: string | null, newPackageName: string, name: string, onShown: EditShown) =>
      glossaryEdit((on) => on.addCategory(packageId, newPackageName, name), onShown, { kind: 'categoryAdded', name, language: name.trim() ? ENGLISH : null }),
    [glossaryEdit],
  );
  /** Renames the category `id` (W42). */
  const setCategoryName = useCallback(
    async (id: string, name: string, onShown: EditShown, language?: string, onMade?: (revision: number) => void): Promise<TextOutcome> =>
      (await glossaryEdit((on) => on.setCategoryName(id, name, language), onShown, undefined, onMade)).outcome,
    [glossaryEdit],
  );
  /** Removes the category `id`, named `name` in the status, in `language` (W43). */
  const removeCategory = useCallback(
    (id: string, name: string, onShown: EditShown, language?: string | null) =>
      glossaryEdit((on) => on.removeCategory(id), onShown, { kind: 'categoryRemoved', name, language }),
    [glossaryEdit],
  );
  /** What refers to a term or a category, at the revision on screen; null if it changed before the answer came. */
  const glossaryUses = useCallback(async (id: string): Promise<GlossaryUses | null> => {
    const on = coreRef.current;
    if (!on) return null;
    try {
      const answer = await on.glossaryUses(id);
      return answer && answer.revision === shown.current ? answer : null;
    } catch {
      return null;
    }
  }, [coreRef, shown]);
  return {
    addTerm,
    setTermText,
    setTermCategories,
    removeTerm,
    declareParameter,
    removeParameter,
    addGlossary,
    setGlossaryName,
    addCategory,
    setCategoryName,
    removeCategory,
    glossaryUses,
  };
}
