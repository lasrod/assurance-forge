// The modules of the case, its contract modules and patterns, and its name.
import { useCallback } from 'react';
import type { ContractParticipants, ContractTable } from '../core/Core';
import type { DocumentState, EditShown, GlossaryAnswer } from './documentState';
import type { Edits } from './edits';

export function useModuleCommands({ coreRef, shown, edit }: Pick<Edits, 'coreRef' | 'shown' | 'edit'>) {
  /**
   * A change of a module from the Case Explorer (W57 to W59), with the
   * package it made and a refusal's code. The canvas keeps its view; the
   * selection stays if it is still drawn.
   */
  const moduleEdit = useCallback(
    async (run: Parameters<Edits['edit']>[0], onShown: EditShown, said: DocumentState, onMade?: (revision: number) => void): Promise<GlossaryAnswer> => {
      let element: string | null = null;
      let code: string | null = null;
      const outcome = await edit(
        async (on, following) => {
          const result = await run(on, following);
          if (result.result === 'applied') {
            element = result.element;
            onMade?.(result.revision);
          }
          if (result.result === 'refused') code = result.code;
          return result;
        },
        'mark',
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
   * Adds an empty argument package named `name` beside `beside`, or where
   * W57 puts one for null (W57). Answers the package made, which the caller
   * shows.
   */
  const addModule = useCallback(
    (beside: string | null, name: string, onShown: EditShown) =>
      moduleEdit((on) => on.addModule(beside, name), onShown, { kind: 'moduleAdded', name: name.trim() }),
    [moduleEdit],
  );
  /**
   * Adds an empty argument package named `name` inside `inside`, named
   * `holder` in the status (W57, MX21 a). Answers the package made, which
   * the caller shows.
   */
  const addModuleInside = useCallback(
    (inside: string, holder: string, name: string, onShown: EditShown) =>
      moduleEdit((on) => on.addModuleInside(inside, name), onShown, { kind: 'moduleAddedInside', name: name.trim(), inside: holder }),
    [moduleEdit],
  );
  /**
   * Makes a contract module named `name` relating `participants` (W71),
   * said with `modules`, their identifiers. Answers the contract module
   * made, which the caller shows.
   */
  const addContractModule = useCallback(
    (name: string, participants: string[], modules: readonly string[], onShown: EditShown) =>
      moduleEdit((on) => on.addContractModule(name, participants), onShown, { kind: 'contractModuleAdded', name: name.trim(), modules }),
    [moduleEdit],
  );
  /** The modules a new contract module may relate (W71), or null when nothing is open. */
  const contractParticipants = useCallback(async (): Promise<ContractParticipants | null> => {
    const on = coreRef.current;
    if (!on) return null;
    return on.contractParticipants();
  }, [coreRef]);
  /** The contract table of the contract module `id` (CA14), or null when nothing is open or `id` is none. */
  const contractTable = useCallback(async (id: string): Promise<ContractTable | null> => {
    const on = coreRef.current;
    if (!on) return null;
    return on.contractTable(id);
  }, [coreRef]);
  /** Renames the argument package or, when `contract`, the contract module `id` (W58, W73). `onMade` hears the revision it made. */
  const renameModule = useCallback(
    (id: string, name: string, onShown: EditShown, contract = false, onMade?: (revision: number) => void) =>
      moduleEdit((on) => on.renameModule(id, name), onShown, { kind: 'moduleRenamed', name: name.trim(), contract }, onMade),
    [moduleEdit],
  );
  /**
   * Sets the case's own name, that of its package `id` (W93), in `language`
   * (LG6), which leaves it in `written`, and is all that changes when it is
   * `retagged`, as the Case Explorer on screen offered it: at another revision the core refuses it as out of date. `onMade` hears the revision it made.
   */
  const setCaseName = useCallback(
    (id: string, name: string, language: string, { written, retagged }: { written: string | null; retagged: boolean }, onShown: EditShown, onMade?: (revision: number) => void) => {
      const revision = shown.current ?? 0;
      return moduleEdit(async (on, following) => on.setCaseName(id, name, language, await following(revision)), onShown, { kind: 'caseRenamed', name: name.trim(), language: written, retagged }, onMade);
    },
    [shown, moduleEdit],
  );
  /**
   * Removes the argument package `id`, named `name` in the status (W59), as
   * the Case Explorer on screen offered it: at another revision the core
   * refuses it as out of date.
   */
  const removeModule = useCallback(
    (id: string, name: string, onShown: EditShown, contract = false) => {
      const revision = shown.current ?? 0;
      return moduleEdit(async (on, following) => on.removeModule(id, await following(revision)), onShown, { kind: 'moduleRemoved', name, contract });
    },
    [shown, moduleEdit],
  );
  /**
   * Removes the pattern package `id`, the copy of the pattern `name` (W82),
   * as the Case Explorer on screen offered it: at another revision the core
   * refuses it as out of date.
   */
  const removePattern = useCallback(
    (id: string, name: string, onShown: EditShown, language?: string | null) => {
      const revision = shown.current ?? 0;
      return moduleEdit(async (on, following) => on.removePattern(id, await following(revision)), onShown, { kind: 'patternRemoved', name, language });
    },
    [shown, moduleEdit],
  );
  return {
    addModule,
    addModuleInside,
    addContractModule,
    contractParticipants,
    contractTable,
    renameModule,
    setCaseName,
    removeModule,
    removePattern,
  };
}
