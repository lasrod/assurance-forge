// The marks and the texts of an element, a module and a pattern.
import { useCallback } from 'react';
import type { Core, EditResult, NodeKind, TextField, WhenHeld, PatternTopic } from '../core/Core';
import type { DocumentState, EditShown, Promotion } from './documentState';
import type { Edits } from './edits';

export function useTextCommands({ edit }: Pick<Edits, 'edit'>) {
  /**
   * Marks the Goal `id` undeveloped, or clears the mark, as asked at
   * `revision`; the view keeps the Goal in place. The core refuses it if the
   * revision is not current. `onMade` is told the revision an applied mark
   * made: a text left by the click that asked may be applied before it.
   */
  const setUndeveloped = useCallback(
    (id: string, undeveloped: boolean, revision: number, identifier: string, onShown: EditShown, onMade?: (revision: number) => void, wasContract = false) =>
      edit(
        async (on, following) => {
          const result = await on.setUndeveloped(id, undeveloped, await following(revision));
          if (result.result === 'applied') onMade?.(result.revision);
          return result;
        },
        'mark',
        id,
        'goal',
        onShown,
        { kind: 'undevelopedSet', undeveloped, identifier, wasContract },
      ),
    [edit],
  );
  /**
   * Marks the node `id` uninstantiated, or clears the mark (W54), as asked
   * at `revision`; the view keeps the node in place. The core refuses it if
   * the revision is not current.
   */
  const setUninstantiated = useCallback(
    (id: string, uninstantiated: boolean, revision: number, identifier: string, about: NodeKind | null, onShown: EditShown) =>
      edit(
        async (on, following) => on.setUninstantiated(id, uninstantiated, await following(revision)),
        'mark',
        id,
        about,
        onShown,
        { kind: 'uninstantiatedSet', uninstantiated, identifier },
      ),
    [edit],
  );
  /**
   * Clears the away element `id`'s own identifier, name and statement (W95,
   * AF-GSN-015's repair; #742), as asked at `revision`; what the diagram
   * draws, the cited element's text, stays. The core refuses it if the
   * revision is not current.
   */
  const clearAwayText = useCallback(
    (id: string, revision: number, identifier: string, about: NodeKind | null, onShown: EditShown) =>
      edit(async (on, following) => on.clearAwayText(id, await following(revision)), 'mark', id, about, onShown, { kind: 'awayTextCleared', identifier }),
    [edit],
  );
  /**
   * Makes the node `id` public, or private (W67, MX16): a citation of it in
   * its module's interface added, or those that publish it removed, as
   * asked at `revision`; the view keeps the node in place. `into`, the
   * module chosen of several, and what that changes (W107).
   */
  const setPublic = useCallback(
    (
      id: string,
      isPublic: boolean,
      revision: number,
      identifier: string,
      about: NodeKind | null,
      onShown: EditShown,
      module?: string,
      cited?: string,
      onMade?: (revision: number) => void,
      into?: { module: string; promotion: Promotion },
      references?: string,
    ) =>
      edit(
        async (on, following) => {
          const result = await on.setPublic(id, isPublic, await following(revision), into?.module);
          if (result.result === 'applied') onMade?.(result.revision);
          return result;
        },
        'mark',
        id,
        about,
        onShown,
        { kind: 'publicSet', isPublic, identifier, module, cited, references, promotion: into?.promotion },
      ),
    [edit],
  );
  /**
   * Marks the Goal `id` to be supported by contract, or clears the mark
   * (W70; modular plan MX18), as asked at `revision`; the view keeps the
   * Goal in place. Marking an undeveloped Goal replaces its undeveloped
   * mark, the two being exclusive (GSN v3 Table 1:4-1): `wasUndeveloped`
   * says so in the status.
   */
  const setSupportedByContract = useCallback(
    (
      id: string,
      supportedByContract: boolean,
      revision: number,
      identifier: string,
      wasUndeveloped: boolean,
      onShown: EditShown,
      onMade?: (revision: number) => void,
    ) =>
      edit(
        async (on, following) => {
          const result = await on.setSupportedByContract(id, supportedByContract, await following(revision));
          if (result.result === 'applied') onMade?.(result.revision);
          return result;
        },
        'mark',
        id,
        'goal',
        onShown,
        { kind: 'contractSet', supportedByContract, identifier, wasUndeveloped },
      ),
    [edit],
  );
  /**
   * Makes the repair a problem of `revision` offers: the element joined by a
   * support line is joined by context. The core refuses it if the revision
   * is not current.
   */
  const repair = useCallback(
    (
      offered: { element: string; relationship: string; described?: string[] },
      revision: number,
      about: { kind: NodeKind | null; identifier: string },
      onShown: EditShown,
    ) =>
      edit(async (on, following) => on.repairJoin(offered.element, offered.relationship, await following(revision)), 'mark', offered.element, about.kind, onShown, {
        kind: 'repaired',
        repaired: about.kind,
        identifier: about.identifier,
        // The relationship it leaves keeps its description (#944).
        described: offered.described ?? [],
      }),
    [edit],
  );
  /**
   * Renumbers the nodes `nodes`, which share one identifier, the first
   * keeping it, as their problem of `revision` offered; `identifiers` are
   * those the others are given, for the status.
   */
  const renumber = useCallback(
    (nodes: string[], revision: number, identifiers: string[], onShown: EditShown) =>
      // At the revision offered, not after edits on their way: the
      // identifiers given would be worked out again, and the status would
      // name others. An edit made meanwhile refuses it (AF-EDIT-009).
      edit((on) => on.renumber(nodes, revision), 'mark', nodes[1] ?? null, null, onShown, {
        kind: 'renumbered',
        identifiers,
      }),
    [edit],
  );
  /**
   * Makes the Strategy `id` the reasoning of the one relationship above it,
   * as its problem of `revision` offered; `named` holds the identifiers of
   * the Strategy and its Goal, for the status.
   */
  const foldStrategy = useCallback(
    (id: string, revision: number, named: { strategy: string; goal: string }, onShown: EditShown) =>
      // At the revision offered, as a renumbering: the status names what it showed.
      edit((on) => on.foldStrategy(id, revision), 'mark', id, 'strategy', onShown, {
        kind: 'strategyFolded',
        ...named,
      }),
    [edit],
  );
  /**
   * Sets the identifier, name or statement of the node `id`, of kind `about`,
   * in `language`, one of the case's two (LG2, LG7; a name takes it, LG6).
   * Answers what the core made of it: a refusal is also said in the status.
   * `onMade` hears the revision an applied edit made, for its Undo;
   * `onRefused`, the code of a refusal as it comes, answering whether the
   * field says it, which then marks the status line's as said there (#1300);
   * null where the core did not answer (#1812).
   */
  const setText = useCallback(
    (
      id: string,
      field: TextField,
      text: string,
      about: NodeKind | null,
      onShown: EditShown,
      marks?: string,
      language?: string,
      onMade?: (revision: number) => void,
      onRefused?: (code: string | null) => boolean,
    ) => {
      let taken = false;
      return edit(
        async (on) => {
          let result: EditResult;
          try {
            result = await on.setText(id, field, text, language);
          } catch (error) {
            onRefused?.(null);
            throw error;
          }
          if (result.result === 'applied') onMade?.(result.revision);
          if (result.result === 'refused') taken = onRefused?.(result.code) ?? false;
          return result;
        },
        field,
        id,
        about,
        onShown,
        marks === undefined ? undefined : { kind: 'labelMarked', identifier: marks },
        [],
        () => (taken ? id : null),
      );
    },
    [edit],
  );
  /**
   * Says the text of the node `id`'s statement in `from` is in `to`, or,
   * with `to` null, removes it (#1307): one edit, one undo step, said as
   * `said`. `onMade` hears the revision an applied edit made, for its Undo.
   */
  const setStatementLanguage = useCallback(
    (id: string, from: string, to: string | null, whenHeld: WhenHeld, about: NodeKind | null, said: DocumentState, onShown: EditShown, onMade?: (revision: number) => void) =>
      edit(
        async (on) => {
          const result = to === null ? await on.removeStatementText(id, from) : await on.setStatementLanguage(id, from, to, whenHeld);
          if (result.result === 'applied') onMade?.(result.revision);
          return result;
        },
        'mark',
        id,
        about,
        onShown,
        said,
      ),
    [edit],
  );
  /**
   * A node's further description (#1364): one added holding `text` in
   * `language`, its key (its SACM id) given to `made` once it is; one set
   * in `language`, or removed, named by its key, which names it wherever
   * the edits made meanwhile have moved it; one edit, one undo step, said
   * with the number its label shows (`place`). A set's key may be on its
   * way, an add's answer: the set is sent at once, among the edits a save
   * waits for, and made once the key is known; with none (the add
   * refused), its text is added instead, its key given to `made`. A
   * removal's key may be on its way too (#1769); with none, it changes
   * nothing, nor does a text emptied. `onMade` hears the revision an
   * applied change made.
   */
  const furtherDescription = useCallback(
    (
      id: string,
      change:
        | { kind: 'add'; text: string; language: string; place: number; made?: (key: string) => void }
        | { kind: 'set'; key: string | Promise<string | null>; place: number; text: string; language: string; made?: (key: string) => void }
        | { kind: 'remove'; key: string | Promise<string | null>; place: number },
      about: NodeKind | null,
      onShown: EditShown,
      onMade?: (revision: number) => void,
    ) => {
      const said: DocumentState = {
        kind: 'furtherDescription',
        action: change.kind === 'add' ? 'added' : change.kind === 'set' ? 'changed' : 'removed',
        place: change.place,
      };
      const added = async (on: Core, text: string, language: string, made?: (key: string) => void) => {
        const result = await on.addDescription(id, text, language);
        const key = result.result === 'applied' ? result.created[0] : undefined;
        if (key !== undefined) made?.(key);
        return result;
      };
      const run = async (on: Core): Promise<EditResult> => {
        if (change.kind === 'add') return added(on, change.text, change.language, change.made);
        const key = await change.key;
        if (key === null) {
          if (change.kind === 'remove' || change.text.trim() === '') return { result: 'unchanged' };
          if (said.kind === 'furtherDescription') said.action = 'added';
          return added(on, change.text, change.language, change.made);
        }
        if (change.kind === 'remove') return on.removeDescription(id, key);
        return on.setDescriptionText(id, key, change.text, change.language);
      };
      return edit(
        async (on) => {
          const result = await run(on);
          if (result.result === 'applied') onMade?.(result.revision);
          return result;
        },
        'mark',
        id,
        about,
        onShown,
        said,
      );
    },
    [edit],
  );
  /**
   * Sets the description of the module, contract module or case `id` in
   * `language` (W102, #1358), from Element Properties with nothing selected:
   * one edit, one undo step. `onMade` hears the revision an applied edit
   * made.
   */
  const setPackageDescription = useCallback(
    (id: string, text: string, language: string, onShown: EditShown, onMade?: (revision: number) => void) =>
      edit(
        async (on) => {
          const result = await on.setPackageDescription(id, text, language);
          if (result.result === 'applied') onMade?.(result.revision);
          return result;
        },
        'mark',
        null,
        null,
        onShown,
        { kind: 'packageDescriptionChanged' },
      ),
    [edit],
  );
  /**
   * Sets the topic `topic` of the open pattern's description (W77), from
   * Pattern Properties. Answers what the core made of it: a refusal is also
   * said in the status.
   */
  const setPatternText = useCallback(
    (topic: PatternTopic, text: string, onShown: EditShown, language?: string, onMade?: (revision: number) => void) =>
      edit(
        async (on) => {
          const result = await on.setPatternText(topic, text, language);
          if (result.result === 'applied') onMade?.(result.revision);
          return result;
        },
        'mark',
        null,
        null,
        onShown,
        { kind: 'patternTextChanged', topic },
      ),
    [edit],
  );
  return {
    setUndeveloped,
    setUninstantiated,
    clearAwayText,
    setPublic,
    setSupportedByContract,
    repair,
    renumber,
    foldStrategy,
    setText,
    setStatementLanguage,
    furtherDescription,
    setPackageDescription,
    setPatternText,
  };
}
