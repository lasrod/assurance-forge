// What is removed from the argument, moved in it and connected, with what each
// would do, asked first.
import { useCallback } from 'react';
import type { AcpRemoval, HeldLine, Core, LineEnds, LineRemoval, NodeKind, ModuleTargets, MoveTargets, ConnectTargets, Removal } from '../core/Core';
import type { HeldChange } from '../diagram/addMenu';
import type { TextOutcome } from '../properties/textDraft';
import type { Connecting, EditShown } from './documentState';
import type { Edits } from './edits';

export function useStructureCommands({ coreRef, shown, latest, outlineRef, setState, edit, followingEdits }: Pick<Edits, 'coreRef' | 'shown' | 'latest' | 'outlineRef' | 'setState' | 'edit' | 'followingEdits'>) {
  /**
   * What removing the node `id` would delete, with the revision it is of;
   * null if the document changed before it came, or if it cannot be
   * removed, which the status then says.
   */
  const removal = useCallback(async (id: string): Promise<Removal | null> => {
    const on = coreRef.current;
    const revision = shown.current;
    if (!on || revision === null) return null;
    const request = latest.current;
    try {
      const answer = await on.removal(id);
      if (!answer || request !== latest.current) return null;
      // The diagram on screen is not the one the answer is of: say so,
      // rather than let Delete or Remove do nothing.
      if (answer.revision !== revision || shown.current !== revision) {
        setState({ kind: 'editRefused', code: 'AF-EDIT-009', about: null });
        return null;
      }
      // A node that cannot be removed: the status says why, naming the away
      // elements that cite what it would delete (W63), each in its module.
      if (answer.refusal !== null) {
        const citedBy = answer.citedBy.length > 0 ? answer.citedBy : undefined;
        // #940: the line a declaration refuses it for, by name.
        const identifier = outlineRef.current.find((row) => row.id === id)?.identifier ?? id;
        const held = answer.held ? { line: answer.held, change: { kind: 'remove' as const, identifier } } : undefined;
        setState({ kind: 'editRefused', code: answer.refusal, about: null, citedBy, held });
        return null;
      }
      return answer;
    } catch {
      return null;
    }
  }, [coreRef, latest, outlineRef, setState, shown]);
  /**
   * Removes what `shown` lists, as the core said at its revision; the core
   * refuses it if that is not current. The status names the node chosen and
   * counts the rest.
   */
  const remove = useCallback(
    (shownRemoval: Removal, onShown: EditShown, onMade?: (revision: number) => void) => {
      const [first] = shownRemoval.nodes;
      if (!first) return;
      void edit(
        async (on) => {
          const result = await on.remove(first.id, shownRemoval.revision);
          if (result.result === 'applied') onMade?.(result.revision);
          return result;
        },
        'remove',
        first.id,
        first.kind,
        onShown,
        {
          kind: 'removed',
          removed: first.kind,
          identifier: first.identifier,
          more: shownRemoval.nodes.length - 1,
          acps: shownRemoval.acps,
          // Its citations in interfaces, which go with it (MX16), as the
          // identifiers of what they published.
          publications: shownRemoval.publications.map((publication) => publication.identifier),
          sharedAgain: shownRemoval.sharedAgain,
          // The lines that lost it as a premise and keep their description
          // (W18, #929), by the node each supports.
          described: shownRemoval.described,
          references: shownRemoval.references,
        },
      );
    },
    [edit],
  );
  /**
   * What removing the ACP that `relationship` carries for `claim` would
   * delete, with the revision it is of; null if the document changed before
   * it came, or since `asked`, the revision of the menu that offered it, or
   * if it cannot be removed, which the status then says.
   */
  const acpRemoval = useCallback(async (relationship: string, claim: string, asked: number | null = null): Promise<AcpRemoval | null> => {
    const on = coreRef.current;
    if (!on || shown.current === null) return null;
    // Edits on their way, such as a text left by the click that chose it,
    // are the user's own, made just before the menu's choice: followed.
    const revision = asked === null ? shown.current : await followingEdits(asked);
    const request = latest.current;
    try {
      const answer = await on.acpRemoval(relationship, claim);
      if (!answer || request !== latest.current) return null;
      if (answer.revision !== revision || shown.current !== revision) {
        setState({ kind: 'editRefused', code: 'AF-EDIT-009', about: null });
        return null;
      }
      if (answer.refusal !== null) {
        setState({ kind: 'editRefused', code: answer.refusal, about: null });
        return null;
      }
      return answer;
    } catch {
      return null;
    }
  }, [coreRef, followingEdits, latest, setState, shown]);
  /**
   * Removes the ACP that `relationship` carries for `claim`, with its
   * confidence argument when `withArgument`, as `shownRemoval` said at its
   * revision. The view keeps `anchor`, the line's upper end, in place.
   */
  const removeAcp = useCallback(
    (relationship: string, claim: string, shownRemoval: AcpRemoval, withArgument: boolean, anchor: string, onShown: EditShown, onMade?: (revision: number) => void) => {
      const gone = withArgument && shownRemoval.argument !== null;
      void edit(
        async (on) => {
          const result = await on.removeAcp(relationship, claim, withArgument, shownRemoval.revision);
          if (result.result === 'applied') onMade?.(result.revision);
          return result;
        },
        'remove',
        anchor,
        null,
        onShown,
        {
          kind: 'acpRemoved',
          label: shownRemoval.label,
          withArgument: gone,
          // Its goal gone too, none stands for it (V16, #1827).
          references: gone ? [] : shownRemoval.references,
        },
      );
    },
    [edit],
  );
  /**
   * What removing the line `line` of `relationship` would take with it,
   * with the revision it is of; null if the document changed before it
   * came, or if the line cannot be removed, which the status then says.
   */
  const lineRemoval = useCallback(async (relationship: string, line: LineEnds): Promise<LineRemoval | null> => {
    const on = coreRef.current;
    const asked = shown.current;
    if (!on || asked === null) return null;
    // Edits on their way, such as a text left by the click that asked, are
    // the user's own, made just before: the answer is of the revision after them.
    const revision = await followingEdits(asked);
    const request = latest.current;
    try {
      const answer = await on.lineRemoval(relationship, line);
      if (!answer || request !== latest.current) return null;
      if (answer.revision !== revision || shown.current !== revision) {
        setState({ kind: 'editRefused', code: 'AF-EDIT-009', about: null });
        return null;
      }
      if (answer.refusal !== null) {
        // #940: the line's own declaration, by name.
        const held = answer.held ? { line: answer.held, change: { kind: 'removeLine' as const } } : undefined;
        setState({ kind: 'editRefused', code: answer.refusal, about: null, held });
        return null;
      }
      return answer;
    } catch {
      return null;
    }
  }, [coreRef, followingEdits, latest, setState, shown]);
  /**
   * Removes the line `line` of `relationship`, as `shownRemoval` said at its
   * revision; `named` holds the identifiers of its ends, for the status.
   * The view keeps the line's upper end in place.
   */
  const removeLine = useCallback(
    (relationship: string, line: LineEnds, shownRemoval: LineRemoval, named: LineEnds, onShown: EditShown, onMade?: (revision: number) => void) =>
      edit(
        async (on) => {
          const result = await on.removeLine(relationship, line, shownRemoval.revision);
          if (result.result === 'applied') onMade?.(result.revision);
          return result;
        },
        'remove',
        line.from,
        null,
        onShown,
        {
          kind: 'lineRemoved',
          from: named.from,
          to: named.to,
          acps: shownRemoval.acps,
          ball: shownRemoval.ball,
          references: shownRemoval.references,
        },
      ),
    [edit],
  );
  /**
   * Where the node `id` may be moved, with the revision it is of; null if
   * the document changed before it came, or if the node cannot be moved,
   * which the status then says.
   */
  const moveTargets = useCallback(async (id: string): Promise<MoveTargets | null> => {
    const on = coreRef.current;
    const asked = shown.current;
    if (!on || asked === null) return null;
    const request = latest.current;
    // A text left by the press that began the move is set first.
    const revision = await followingEdits(asked);
    try {
      const answer = await on.moveTargets(id);
      if (!answer || request !== latest.current) return null;
      if (answer.revision !== revision || shown.current !== revision) {
        setState({ kind: 'editRefused', code: 'AF-EDIT-009', about: null });
        return null;
      }
      if (answer.refusal !== null) {
        setState({ kind: 'editRefused', code: answer.refusal, about: null });
        return null;
      }
      return answer;
    } catch {
      return null;
    }
  }, [coreRef, followingEdits, latest, setState, shown]);
  /**
   * Moves the node `targets` is of under the node `to` (null: to the top
   * level), as the core said at its revision; the core refuses it if that is
   * not current. `moved` and `toIdentifier` are for the status to say.
   */
  const move = useCallback(
    (
      targets: MoveTargets,
      to: string | null,
      moved: { kind: NodeKind; identifier: string },
      toIdentifier: string | null,
      onShown: EditShown,
    ) =>
      // The place it goes to is kept where it is, and the node moved is shown.
      void edit((on) => on.moveNode(targets.id, to, targets.revision), 'move', to ?? targets.id, moved.kind, onShown, {
        kind: 'moved',
        moved: moved.kind,
        identifier: moved.identifier,
        to: toIdentifier,
        ball: to === null ? targets.canvasBall : null,
        // A line that gains or loses it as a premise keeps its description (#937).
        described: to === null ? targets.canvasDescribed : (targets.nodes.find((target) => target.id === to)?.described ?? []),
      }),
    [edit],
  );
  /**
   * Moves the node `targets` is of, with what is under it only through it,
   * into the module `module`, named `moduleName` (W105, #1359), as the core
   * said at its revision; the core refuses it if that is not current. The
   * node moved stays selected. Answers the outcome and a refusal's code.
   */
  const moveToModule = useCallback(
    async (
      targets: ModuleTargets,
      module: string,
      moved: { kind: NodeKind; identifier: string },
      moduleName: string,
      onShown: EditShown,
    ): Promise<{ outcome: TextOutcome; code: string | null }> => {
      let code: string | null = null;
      const outcome = await edit(
        async (on) => {
          const result = await on.moveToModule(targets.id, module, targets.revision);
          if (result.result === 'refused') code = result.code;
          return result;
        },
        'move',
        targets.id,
        moved.kind,
        onShown,
        { kind: 'movedToModule', moved: moved.kind, identifier: moved.identifier, module: moduleName, more: targets.nodes.length - 1 },
      );
      return { outcome, code };
    },
    [edit],
  );
  /**
   * The core's answer of where a connection may be made (W47 to W50, W96),
   * in the shape of a move's places (no top level, no lines), with the
   * revision it is of; null if the document changed before it came, or if
   * nothing can be connected, which the status then says.
   */
  const connecting = useCallback(
    async (ask: (on: Core) => Promise<ConnectTargets | null>): Promise<Connecting | null> => {
      const on = coreRef.current;
      const asked = shown.current;
      if (!on || asked === null) return null;
      const request = latest.current;
      const revision = await followingEdits(asked);
      try {
        const answer = await ask(on);
        if (!answer || request !== latest.current) return null;
        if (answer.revision !== revision || shown.current !== revision) {
          setState({ kind: 'editRefused', code: 'AF-EDIT-009', about: null });
          return null;
        }
        if (answer.refusal !== null) {
          setState({ kind: 'editRefused', code: answer.refusal, about: null });
          return null;
        }
        // A connection goes under a node: never to the top level.
        return { ...answer, canvas: 'AF-EDIT-011', canvasBall: null, canvasDescribed: [], canvasHeld: null, lines: [] };
      } catch {
        return null;
      }
    },
    [coreRef, followingEdits, latest, setState, shown],
  );
  /** Where the node `id` may be given another parent, or its first (W47; #1324). */
  const connectTargets = useCallback((id: string) => connecting((on) => on.connectTargets(id)), [connecting]);
  /** What may be connected under the node `parent` (W96; #1324). */
  const connectChildren = useCallback((parent: string) => connecting((on) => on.connectChildren(parent)), [connecting]);
  /**
   * Gives the node `targets` is of another parent, or its first, the node
   * `to`, as the core said at its revision, by the line `asContext` chose
   * where both were allowed. The new parent is kept where it is.
   */
  const connect = useCallback(
    (
      targets: Connecting,
      to: string,
      connected: { kind: NodeKind; identifier: string },
      toIdentifier: string,
      onShown: EditShown,
      asContext: boolean | null = null,
      first = false,
    ) =>
      void edit((on) => on.connectNode(targets.id, to, asContext, targets.revision), 'move', to, connected.kind, onShown, {
        kind: 'connected',
        connected: connected.kind,
        identifier: connected.identifier,
        to: toIdentifier,
        // The line it joins as a premise keeps its description (#937).
        described: asContext ? [] : (targets.nodes.find((target) => target.id === to)?.described ?? []),
        first,
      }),
    [edit],
  );
  /**
   * Connects the node `child` under the node `targets` is of (W96), as the
   * core said at its revision, by the line `asContext` chose where both were
   * allowed. An element of another module is cited by an away element: a
   * new one is said as an away element added; one reused, as connected.
   * The parent is kept where it is.
   */
  const connectChild = useCallback(
    (
      targets: Connecting,
      child: string,
      parent: { kind: NodeKind; identifier: string },
      connected: { kind: NodeKind; identifier: string; first: boolean },
      onShown: EditShown,
      asContext: boolean | null = null,
    ) => {
      const target = targets.nodes.find((node) => node.id === child);
      const run = (on: Core) => on.connectChild(targets.id, child, asContext, targets.revision);
      const described = asContext ? [] : (target?.described ?? []);
      if (target?.cites) {
        void edit(run, 'add', targets.id, parent.kind, onShown, undefined, described);
        return;
      }
      void edit(run, 'move', targets.id, parent.kind, onShown, {
        kind: 'connected',
        connected: connected.kind,
        identifier: connected.identifier,
        to: parent.identifier,
        described,
        first: connected.first,
      });
    },
    [edit],
  );
  /**
   * Moves the challenge `targets` is of to the node `to`, or onto a line;
   * the status says what it challenges now, `toLabel`. The view keeps
   * `anchor` in place: by default the node, or the line's upper end.
   */
  const moveChallenge = useCallback(
    (
      targets: MoveTargets,
      to: string | ({ relationship: string } & LineEnds),
      moved: { kind: NodeKind; identifier: string },
      toLabel: string,
      onShown: EditShown,
      anchor: string = typeof to === 'string' ? to : to.from,
    ) =>
      void edit(
        (on) => (typeof to === 'string' ? on.moveNode(targets.id, to, targets.revision) : on.moveToLine(targets.id, to, targets.revision)),
        'move',
        // The place it goes to is kept where it is.
        anchor,
        moved.kind,
        onShown,
        { kind: 'challengeMoved', identifier: moved.identifier, to: toLabel },
      ),
    [edit],
  );
  /** Says why a move cannot be made to the place the user chose. */
  const moveRefused = useCallback(
    (code: string, about: NodeKind | null, held?: { line: HeldLine; change: HeldChange }) => setState({ kind: 'editRefused', code, about, held }),
    [setState],
  );
  return {
    removal,
    remove,
    acpRemoval,
    removeAcp,
    lineRemoval,
    removeLine,
    moveTargets,
    move,
    moveToModule,
    connectTargets,
    connectChildren,
    connect,
    connectChild,
    moveChallenge,
    moveRefused,
  };
}
