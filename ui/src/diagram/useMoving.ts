// Moving a node, and connecting one (W21, W47 to W50, W96): the places the core
// says it may go, by drag, menu or list, and the change made there.

import { type RefObject, useCallback, useEffect, useMemo, useRef, useState } from 'react';
import type { DragEnd } from '../canvas/drag';
import { useViewport } from '../canvas/useViewport';
import type { LineEnds, MoveTargets, NodeKind } from '../core/Core';
import { joinAsked, oneLine, type ConnectAsk, type ConnectMode, type ConnectRow } from './ConnectDialog';
import type { MoveToModuleAsk } from '../modules/MoveToModuleDialog';
import { edgeKey } from '../canvas/draw';
import type { AnchorRect, ContextMenuSource } from '../design';
import type { MessageKey } from '../i18n/messages';
import { kindName } from '../shared/nodeNames';
import type { CaseDocument } from '../document/useDocument';
import type { Connecting } from '../document/documentState';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/**
 * A move being chosen: the node's places at a revision, its kind and
 * identifier for the status, and whether it is dragged (no prompt is shown,
 * and the choice ends with the drop). `connect`: the node is given another
 * parent there, and keeps the one it has (W47 to W50), or its first
 * (`first`); or, from the parent's side (`child`), the node is the parent
 * and what is chosen is connected under it (W96; #1324). `connecting`: the
 * same targets, with the lines each place takes.
 */
export type Moving = { targets: MoveTargets; kind: NodeKind; identifier: string; dragged: boolean; connect?: ConnectMode; connecting?: Connecting };

export function useMoving({
  diagram,
  outline,
  menuAt,
  setSelected,
  followEdit,
  drawnAt,
  menuRequest,
  t,
  doc,
}: Pick<CaseDocument, 'diagram' | 'outline'> & {
  /** Where the menu open was asked for; null for none. */
  menuAt: { x: number; y: number } | null;
  setSelected: (id: string | null) => void;
  followEdit: ReturnType<typeof useViewport>['followEdit'];
  drawnAt: (id: string) => AnchorRect | null;
  menuRequest: RefObject<number>;
  t: T;
  doc: CaseDocument;
}) {
  const { moveTargets, move: moveWith, moveRefused, moveChallenge: moveChallengeWith } = doc;
  const { connectTargets, connect: connectWith, connectChildren, connectChild: connectChildWith } = doc;
  // A move being chosen: the node to move and where the core says it may
  // go, at a revision. Another revision on screen, or another file, ends it:
  // its targets are of the document before.
  const [moving, setMoving] = useState<Moving | null>(null);
  // The node being dragged: places that come after it was dropped are not shown.
  const dragged = useRef<string | null>(null);
  // Each move or connection begun: the core's answer to an earlier one is
  // not shown over a later one.
  const choosing = useRef(0);
  // The move of the drag under way, as soon as the core has answered: a drop
  // that comes before the answer is on screen still finds it.
  const dragMove = useRef<Moving | null>(null);
  // A drop that came before the core's answer, kept for it.
  const earlyDrop = useRef<{ id: string; end: DragEnd } | null>(null);
  // With no diagram there is no drag: one the canvas took away with it is over.
  useEffect(() => {
    if (diagram) return;
    dragged.current = null;
    dragMove.current = null;
    earlyDrop.current = null;
  }, [diagram]);
  const shownRevision = diagram?.revision ?? null;
  if (moving && moving.targets.revision !== shownRevision) setMoving(null);
  // Nothing moves or connects in the architecture view (CA13): a Move or
  // Connect chosen before it is shown ends, and a click opens a symbol.
  if (moving && diagram?.architecture === true) setMoving(null);
  /** Whether the node `id` is drawn under another node (a challenge is not). */
  const drawnUnder = useCallback(
    (id: string) => diagram?.diagram.edges.some((edge) => edge.to === id && edge.from !== id && edge.kind !== 'challenge') ?? false,
    [diagram],
  );
  /**
   * Whether the node `id` may be given a parent at all (W47), as the diagram
   * draws it: a node of a known kind other than a Strategy that challenges
   * nothing; `other` under at least one node, `first` under none (#1324).
   * Where it goes is the core's.
   */
  const connectable = useCallback(
    (id: string): 'other' | 'first' | null => {
      const drawn = diagram?.diagram;
      const node = drawn?.nodes.find((candidate) => candidate.id === id);
      if (!drawn || !node || node.kind === 'strategy' || node.kind === 'neutral' || node.kind === 'module' || node.kind === 'contract') return null;
      if (drawn.edges.some((edge) => edge.from === id && edge.kind === 'challenge')) return null;
      return drawnUnder(id) ? 'other' : 'first';
    },
    [diagram, drawnUnder],
  );
  /**
   * Whether an element may be connected under the node `id` (W96): a Goal
   * or a Strategy of this case, not an away goal. What goes under it is the
   * core's, which says why when nothing can.
   */
  const childConnectable = useCallback(
    (id: string) => {
      const node = diagram?.diagram.nodes.find((candidate) => candidate.id === id);
      return !!node && (node.kind === 'goal' || node.kind === 'strategy') && node.away === null;
    },
    [diagram],
  );
  // Either line allowed where the element was chosen: which, asked at the
  // element (#1324). The connection stays chosen until it is answered.
  const [joinAsk, setJoinAsk] = useState<{ current: Moving; to: string; at: { x: number; y: number }; source: ContextMenuSource } | null>(null);
  if (joinAsk && (!moving || joinAsk.current.targets.revision !== shownRevision)) setJoinAsk(null);
  // The same chosen from a list (#1324): open while the connection is.
  const [connectAsk, setConnectAsk] = useState<ConnectAsk | null>(null);
  // Move to Module… (W105, #1359): the dialog's ask, while open; another edit closes it.
  const [moveModuleAsk, setMoveModuleAsk] = useState<MoveToModuleAsk | null>(null);
  if (moveModuleAsk && shownRevision !== null && moveModuleAsk.targets.revision !== shownRevision) setMoveModuleAsk(null);
  // A move made from the dialog: the focus goes to the canvas that shows the node moved.
  const moduleMade = useRef(false);
  // A connection made from the list: the focus goes to the canvas that shows it, not the banner gone.
  const connectMade = useRef(false);
  /**
   * The focus to the canvas once a menu has closed, where it had nowhere to
   * go back to: the kind question opens after the menu it came from (#1324).
   */
  const canvasIfLost = useCallback(() => {
    requestAnimationFrame(() => {
      if (document.activeElement === null || document.activeElement === document.body) document.querySelector<HTMLElement>('.af-canvas-host')?.focus();
    });
  }, []);
  if (connectAsk && (!moving?.connect || connectAsk.revision !== shownRevision)) setConnectAsk(null);
  /**
   * Makes the connection `current` is choosing to the node `to`, by the
   * line `asContext` chose where both were allowed: the node under `to`, or
   * from the parent's side, `to` under the node (W96), an element of
   * another module through an away element.
   */
  const finishConnect = useCallback(
    (current: Moving, to: string, asContext: boolean | null) => {
      const connecting = current.connecting;
      if (!connecting) return;
      const name = (id: string) => outline.find((row) => row.id === id)?.identifier ?? id;
      setMoving(null);
      setJoinAsk(null);
      setConnectAsk(null);
      const target = connecting.nodes.find((node) => node.id === to);
      // Where only one line is allowed, that one: nothing was asked.
      const said = asContext ?? oneLine(target);
      if (current.connect === 'child') {
        // A reused away element is what is connected, and what the status names.
        const child = target?.reuses ?? to;
        const kind = diagram?.diagram.nodes.find((node) => node.id === child)?.kind ?? 'goal';
        connectChildWith(connecting, to, current, { kind, identifier: name(child), first: !drawnUnder(child) }, followEdit, said);
        return;
      }
      connectWith(connecting, to, current, name(to), followEdit, said, current.connect === 'first');
    },
    [outline, diagram, drawnUnder, connectChildWith, connectWith, followEdit],
  );
  const moveMarks = useMemo(
    () =>
      moving
        ? {
            source: moving.targets.id,
            allowed: new Set(moving.targets.nodes.filter((target) => target.refusal === null).map((target) => target.id)),
            lines: moving.targets.lines.length
              ? new Set(moving.targets.lines.filter((line) => line.refusal === null).map((line) => edgeKey(line)))
              : undefined,
          }
        : null,
    [moving],
  );
  /** Moves the node being moved under `to` (null: to the top level), or says why it cannot go there. */
  const moveTo = useCallback(
    (to: string | null, current: Moving | null = moving, source: ContextMenuSource = 'pointer') => {
      if (!current) return;
      const place = to === null ? null : current.targets.nodes.find((target) => target.id === to);
      const refusal = to === null ? current.targets.canvas : place ? place.refusal : 'AF-EDIT-011';
      if (refusal !== null) {
        // The kind a leaf's refusal names is the place's, not the node's moved.
        const kind = to ? (diagram?.diagram.nodes.find((node) => node.id === to)?.kind ?? null) : null;
        // #940: refused for what a line holds, the line by name.
        const line = to === null ? current.targets.canvasHeld : (place?.held ?? null);
        const identifier = outline.find((row) => row.id === current.targets.id)?.identifier ?? current.targets.id;
        moveRefused(refusal, kind, line ? { line, change: { kind: current.connect ? 'connect' : 'move', identifier } } : undefined);
        return;
      }
      if (current.connect) {
        if (!to) return;
        // Either line allowed there: asked at the element, the choice kept until answered.
        if (joinAsked(current.connecting?.nodes.find((target) => target.id === to))) {
          const box = drawnAt(to);
          const at = box ? { x: box.x, y: box.y + box.height + 4 } : (menuAt ?? { x: window.innerWidth / 2, y: window.innerHeight / 2 });
          // After a drop, which ends the drag, it is still being chosen.
          setMoving({ ...current, dragged: false });
          setJoinAsk({ current, to, at, source });
          return;
        }
        finishConnect(current, to, null);
        return;
      }
      const toIdentifier = to ? (outline.find((row) => row.id === to)?.identifier ?? to) : null;
      setMoving(null);
      // A counter goal or counter evidence: its challenge is moved.
      if (to && current.targets.lines.length) moveChallengeWith(current.targets, to, current, toIdentifier ?? to, followEdit);
      else moveWith(current.targets, to, current, toIdentifier, followEdit);
    },
    [moving, diagram, outline, moveRefused, moveWith, moveChallengeWith, finishConnect, drawnAt, menuAt, followEdit],
  );
  /** Moves the challenge being moved onto the line `edge`, or says why it cannot go there. */
  const moveToLine = useCallback(
    (edge: { relationship: string } & LineEnds, current: Moving | null = moving) => {
      // Only a challenge goes onto a line: for another node, a drop on one
      // is a drop on the canvas, and is given up.
      if (!current || !current.targets.lines.length) return;
      const line = current.targets.lines.find(
        (candidate) => candidate.relationship === edge.relationship && candidate.from === edge.from && candidate.to === edge.to,
      );
      const refusal = line ? line.refusal : 'AF-EDIT-011';
      if (refusal !== null) {
        moveRefused(refusal, null);
        return;
      }
      const name = (id: string) => outline.find((row) => row.id === id)?.identifier ?? id;
      // A challenge line ends at a relationship, which has no identifier: it
      // is named by its challenger, and the view keeps in place the node
      // that challenge is drawn to, not the challenger beside it.
      const drawn = diagram?.diagram.edges;
      const ofChallenge = drawn?.find((candidate) => edgeKey(candidate) === edgeKey(edge))?.toRelationship === true;
      const challenged = ofChallenge ? drawn?.find((candidate) => candidate.relationship === edge.to) : undefined;
      const anchor = challenged && !challenged.toRelationship ? challenged.to : edge.from;
      setMoving(null);
      moveChallengeWith(
        current.targets,
        { relationship: edge.relationship, from: edge.from, to: edge.to },
        current,
        ofChallenge ? t('challengeBy', { from: name(edge.from) }) : t('lineBetween', { from: name(edge.from), to: name(edge.to) }),
        followEdit,
        anchor,
      );
    },
    [moving, diagram, outline, moveRefused, moveChallengeWith, followEdit, t],
  );
  /**
   * Whether the node `id` is an away goal or a module reference joined to
   * nothing: it takes either line, which a move does not ask (AF-EDIT-049)
   * and a connection does (W47, #1757).
   */
  const lineUnsaid = useCallback(
    (id: string) => {
      const node = diagram?.diagram.nodes.find((candidate) => candidate.id === id);
      return !!node && ((node.kind === 'goal' && node.away !== null) || node.kind === 'moduleReference') && connectable(id) === 'first';
    },
    [diagram, connectable],
  );
  /**
   * Starts choosing where the node `id` goes, from the menu or by a drag;
   * the status says why when it cannot be moved. Answers whether it can.
   * One whose line is unsaid is given its first by a connection, which asks
   * for support or context where both may be.
   */
  const startMove = useCallback(
    async (id: string, byDrag: boolean): Promise<boolean> => {
      // A menu still being asked for does not open into the move.
      menuRequest.current += 1;
      const request = ++choosing.current;
      dragged.current = byDrag ? id : null;
      dragMove.current = null;
      earlyDrop.current = null;
      const connecting = lineUnsaid(id) ? await connectTargets(id) : null;
      const targets = lineUnsaid(id) ? connecting : await moveTargets(id);
      // Another move, drag or connection begun since wins over this answer:
      // what is selected, dragged or dropped is that one's.
      if (request !== choosing.current) return true;
      const node = diagram?.diagram.nodes.find((candidate) => candidate.id === id);
      if (!targets || !node) {
        // Not movable: the drag is over, and a Goal's menu opens again.
        if (dragged.current === id) dragged.current = null;
        return false;
      }
      const row = outline.find((candidate) => candidate.id === id);
      const move: Moving = { targets, kind: node.kind, identifier: row?.identifier ?? id, dragged: byDrag, ...(connecting ? { connect: 'first', connecting } : {}) };
      // Dropped, or given up, before the core answered: a drop on a node is
      // made now, as it would have been.
      if (byDrag && dragged.current !== id) {
        // Set by the drop while the core was answering, which narrowing does not see.
        const early = earlyDrop.current as { id: string; end: DragEnd } | null;
        earlyDrop.current = null;
        if (early?.id === id && early.end.on === 'node') moveTo(early.end.id, move);
        if (early?.id === id && early.end.on === 'line') moveToLine(early.end.edge, move);
        return true;
      }
      setSelected(id);
      if (byDrag) dragMove.current = move;
      setMoving(move);
      return true;
    },
    [moveTargets, connectTargets, lineUnsaid, diagram, outline, setSelected, moveTo, moveToLine, menuRequest],
  );
  /**
   * Starts choosing another parent for the node `id`, or its first, or from
   * the parent's side an element to connect under it (`child`), from the
   * menu, as a move is chosen; the status says why when nothing can be.
   */
  const startConnect = useCallback(
    async (id: string, mode: ConnectMode) => {
      menuRequest.current += 1;
      // A move, a drag or another connection begun after this one wins over
      // its answer.
      const request = ++choosing.current;
      dragged.current = null;
      dragMove.current = null;
      earlyDrop.current = null;
      const targets = await (mode === 'child' ? connectChildren(id) : connectTargets(id));
      if (request !== choosing.current) return;
      const node = diagram?.diagram.nodes.find((candidate) => candidate.id === id);
      if (!targets || !node) return;
      const row = outline.find((candidate) => candidate.id === id);
      setSelected(id);
      setMoving({ targets, kind: node.kind, identifier: row?.identifier ?? id, dragged: false, connect: mode, connecting: targets });
    },
    [connectTargets, connectChildren, diagram, outline, setSelected, menuRequest],
  );
  /**
   * The rows of the list a connection is chosen from (#1324): each element
   * the core allows, once, in the Navigator's order, with its module in the
   * whole case.
   */
  const connectRows = useCallback(
    (current: Moving): ConnectRow[] => {
      const allowed = new Map((current.connecting?.nodes ?? []).filter((target) => target.refusal === null).map((target) => [target.id, target]));
      const nodes = new Map((diagram?.diagram.nodes ?? []).map((node) => [node.id, node]));
      const seen = new Set<string>();
      return outline.flatMap((row) => {
        const target = allowed.get(row.id);
        if (row.reference || seen.has(row.id) || !target || row.id === current.targets.id) return [];
        seen.add(row.id);
        const node = nodes.get(row.id);
        const kind = kindName(node?.kind ?? row.kind, t);
        return [
          {
            id: row.id,
            identifier: row.identifier,
            module: target.module,
            kind: node?.away ? t('connectAway', { kind }) : kind,
            name: row.name,
            nameLanguage: row.nameLanguage,
            statement: row.statement,
            statementLanguage: row.statementLanguage,
            target,
          },
        ];
      });
    },
    [diagram, outline, t],
  );
  /** Opens the list of what the connection being chosen may be made to (#1324). */
  const chooseConnectFromList = useCallback(() => {
    if (!moving?.connect) return;
    connectMade.current = false;
    setConnectAsk({
      mode: moving.connect,
      source: moving.targets.id,
      sourceIdentifier: moving.identifier,
      about: moving.kind,
      revision: moving.targets.revision,
      rows: connectRows(moving),
    });
  }, [moving, connectRows]);
  /**
   * A dragged node was dropped: on a place it may go, it moves there; on one
   * it may not, the status says why. A drop on nothing gives the drag up: a
   * Goal goes to the top level from the menu, not by a drop that missed.
   * The choice ends with the drop either way.
   */
  const endDrag = useCallback(
    (end: DragEnd) => {
      // The drag's own, never a move the menu began before it.
      const current = dragMove.current;
      const id = dragged.current;
      dragged.current = null;
      dragMove.current = null;
      setMoving(null);
      if (!current) {
        // The core has not answered yet: the drop waits for it.
        if (id !== null) earlyDrop.current = { id, end };
        return;
      }
      if (end.on !== 'node' && end.on !== 'line') return;
      // The argument changed under the drag: its places are of before.
      if (current.targets.revision !== shownRevision) moveRefused('AF-EDIT-009', null);
      else if (end.on === 'line') moveToLine(end.edge, current);
      else moveTo(end.id, current);
    },
    [moveTo, moveToLine, moveRefused, shownRevision],
  );
  return {
    moving,
    setMoving,
    dragged,
    shownRevision,
    joinAsk,
    setJoinAsk,
    connectAsk,
    setConnectAsk,
    moveModuleAsk,
    setMoveModuleAsk,
    moduleMade,
    connectMade,
    connectable,
    childConnectable,
    canvasIfLost,
    finishConnect,
    moveMarks,
    moveTo,
    moveToLine,
    startMove,
    startConnect,
    chooseConnectFromList,
    endDrag,
  };
}
