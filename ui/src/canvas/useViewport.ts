// The canvas's view and selection: pan, zoom, fit, the centre's size, and
// what is selected. They stay in the frontend (ARCHITECTURE.md); the core
// knows nothing of them.

import { useCallback, useLayoutEffect, useRef, useState } from 'react';
import type { DiagramAt, DiagramNode } from '../core/Core';
import { boundsOf, copyToShow, drawnNode, findEdge, fit, keepInPlace, nodeInPlace, reveal, zoomAbout, type Viewport } from './draw';

export interface ViewState {
  /** Diagram coordinates to canvas px; null until a new file is fitted. */
  viewport: Viewport | null;
  /** The selected node's SACM id, or a line's key. */
  selected: string | null;
  setSelected: (id: string | null) => void;
  /** The centre surface's size, in CSS px. */
  centreSize: { width: number; height: number };
  /** A view the user chose: zoom, pan, a node brought into view. */
  moveView: (next: Viewport | ((view: Viewport | null) => Viewport | null)) => void;
  onCentreSize: (size: { inline: number; block: number }) => void;
  fitAll: () => void;
  zoomBy: (factor: number) => void;
  /**
   * Selects a node or a line and, if it is not wholly in view, moves the
   * view no further than brings it in, at the same zoom (`reveal`).
   */
  selectAndShow: (id: string) => void;
  /** After a relayout for other text sizes: a view that is still the fit made for the earlier sizes is made again. */
  refitIfFitted: () => void;
  /**
   * After an edit: the view moves so that a node on screen before stays where
   * it was (of those still there: `anchor` first, then the selected node,
   * then the one to select, then any), and `added`, the element the edit
   * gives to select, is selected and brought into view. Without one, a
   * selection that is gone is cleared. With `keepSelection`, `added` is
   * brought into view and the selection stays, as Add as Context leaves the
   * node it was asked for (L7). The first nodes of an empty view the
   * application fitted are fitted instead, as a file opened with them would be.
   */
  followEdit: (before: DiagramAt | null, next: DiagramAt, anchor: string | null, added: string | null, keepSelection?: boolean) => void;
  /**
   * After a relayout for the case's other language (#1690): the zoom stays,
   * and the selected node, or with none in view the one nearest the view's
   * centre, stays where it was drawn while the others move round it.
   */
  keepPlace: (before: DiagramAt | null, next: DiagramAt) => void;
}

/**
 * `opened` counts the files opened: a new one, or none, starts the view and
 * the selection again; a new revision of the same file (an edit) keeps them.
 */
export function useViewport(diagram: DiagramAt | null, opened: number): ViewState {
  // Pan and zoom, and the selection. A new file starts fitted (null until the
  // canvas has a size) with nothing selected.
  const [viewport, setViewport] = useState<Viewport | null>(null);
  const [selected, setSelected] = useState<string | null>(null);
  // A new file on screen, or another package of it, or its architecture
  // view (CA9), or none: the view and the selection start again. Done while
  // rendering, so the fit below never sees the old view.
  const file = diagram ? `${opened} ${diagram.package ?? ''}${diagram.architecture ? ' architecture' : ''}` : null;
  const [viewFor, setViewFor] = useState<string | null>(file);
  // An element selected and to be shown before its diagram's view is made
  // (a module opened with an element selected in it, #811): brought into
  // view once the fit is made, if the fit does not show it whole.
  const [toShow, setToShow] = useState<string | null>(null);
  if (viewFor !== file) {
    setViewFor(file);
    setViewport(null);
    setSelected(null);
    setToShow(null);
  }
  const selectedRef = useRef(selected);
  selectedRef.current = selected;
  const diagramRef = useRef(diagram);
  diagramRef.current = diagram;
  // What a panel last brought into view, while it stays selected and the
  // view is not moved otherwise: a narrower centre (a dock opened after the
  // choice, as Enter on an Evidence row opens Element Properties) keeps it
  // in view, which keeping the view's centre alone does not for a node
  // brought in only to the margin.
  const shown = useRef<string | null>(null);
  // Of a shared leaf's copies (#996), the parent of the one shown: kept in
  // view, not the first, as the centre narrows.
  const shownUnder = useRef<string | null>(null);

  // The view is a fit the application made (a new file's, or Fit), which the
  // user has not moved since: it is made again when the diagram is laid out
  // again for other text sizes. A resize keeps its centre, and keeps this.
  const fitted = useRef(false);
  const moveView = useCallback((next: Viewport | ((view: Viewport | null) => Viewport | null)) => {
    fitted.current = false;
    shown.current = null;
    setToShow(null);
    setViewport(next);
  }, []);

  // The canvas takes its size from the workspace's centre surface (D5). When
  // it changes, the point at the centre of the view stays at its centre,
  // and what a panel brought into view stays in it.
  const [centreSize, setCentreSize] = useState({ width: 0, height: 0 });
  // The size last given, outside React's updaters: StrictMode calls those
  // twice, which would move the view twice.
  const lastSize = useRef({ width: 0, height: 0 });
  const onCentreSize = useCallback((size: { inline: number; block: number }) => {
    const before = lastSize.current;
    const after = { width: size.inline, height: size.block };
    lastSize.current = after;
    if (before.width > 0 && before.height > 0 && after.width > 0 && after.height > 0) {
      const dx = (after.width - before.width) / 2;
      const dy = (after.height - before.height) / 2;
      const id = shown.current;
      setViewport((view) => {
        if (!view) return view;
        const kept = { ...view, offsetX: view.offsetX + dx, offsetY: view.offsetY + dy };
        const on = diagramRef.current;
        const bounds =
          id !== null && id === selectedRef.current && on ? (drawnNode(on.diagram, id, shownUnder.current)?.bounds ?? boundsOf(on.diagram, id)) : null;
        return bounds ? reveal(kept, bounds, after.width, after.height) : kept;
      });
    }
    setCentreSize(after);
  }, []);

  // A new file is fitted once the canvas has a size, before it is painted.
  useLayoutEffect(() => {
    if (!viewport && diagram && centreSize.width > 0 && centreSize.height > 0) {
      fitted.current = true;
      setViewport(fit(diagram.diagram.bounds, centreSize.width, centreSize.height));
    }
  }, [viewport, diagram, centreSize]);

  // Then an element selected before the fit was made is brought into view,
  // no further than it must be, as selectAndShow does on a view that exists;
  // the view stays the fit when that shows it whole. Not if another is
  // selected since.
  useLayoutEffect(() => {
    if (toShow === null || !viewport || !diagram || centreSize.width <= 0 || centreSize.height <= 0) return;
    setToShow(null);
    const copy = toShow === selected ? copyToShow(diagram.diagram, toShow, viewport, centreSize.width, centreSize.height) : undefined;
    const bounds = toShow === selected ? (copy?.bounds ?? boundsOf(diagram.diagram, toShow)) : null;
    if (!bounds) return;
    shownUnder.current = copy?.copyUnder ?? null;
    const shownView = reveal(viewport, bounds, centreSize.width, centreSize.height);
    if (shownView !== viewport) {
      fitted.current = false;
      setViewport(shownView);
    }
    shown.current = toShow;
  }, [toShow, viewport, diagram, centreSize, selected]);

  const fitAll = () => {
    if (!diagram) return;
    fitted.current = true;
    shown.current = null;
    setToShow(null);
    setViewport(fit(diagram.diagram.bounds, centreSize.width, centreSize.height));
  };
  const zoomBy = (factor: number) => moveView((view) => view && zoomAbout(view, factor, centreSize.width / 2, centreSize.height / 2));

  // Moved no further than brings it in, as an edit's node is: a node
  // centred pushed the rest of a small diagram off the canvas (decided
  // 7 December 2026). A view that shows it already stays as it is, and is
  // still a fit if it was one. The move is made on the latest view. With no
  // view yet (a diagram just shown, its fit not made), once the fit is made.
  const selectAndShow = (id: string) => {
    setSelected(id);
    const bounds = diagram ? boundsOf(diagram.diagram, id) : null;
    if (!bounds) return;
    if (!viewport || centreSize.width <= 0 || centreSize.height <= 0) {
      setToShow(id);
      return;
    }
    setToShow(null);
    const { width, height } = centreSize;
    // Of a shared leaf's copies (#996), one already in view is shown where it is.
    const copy = copyToShow(diagram!.diagram, id, viewport, width, height);
    const target = copy?.bounds ?? bounds;
    if (reveal(viewport, target, width, height) !== viewport) moveView((view) => view && reveal(view, target, width, height));
    shown.current = id;
    shownUnder.current = copy?.copyUnder ?? null;
  };

  const refitIfFitted = useCallback(() => {
    if (fitted.current) setViewport(null);
  }, []);

  const keepPlace = useCallback(
    (before: DiagramAt | null, next: DiagramAt) => {
      const under = shownUnder.current;
      const id = selectedRef.current;
      setViewport((view) => {
        if (!view || !before) return view;
        const kept = nodeInPlace(before.diagram, view, centreSize, id, under);
        const after = kept && next.diagram.nodes.find((node) => node.id === kept.id && node.copyUnder === kept.copyUnder);
        return after ? keepInPlace(view, kept.bounds, after.bounds) : view;
      });
    },
    [centreSize],
  );

  const followEdit = useCallback(
    (before: DiagramAt | null, next: DiagramAt, anchor: string | null, added: string | null, keepSelection = false) => {
      const nodes = before?.diagram.nodes ?? [];
      // The first nodes of an empty view still as the application fitted it
      // (a new module's, or a new file's): it has nothing to keep in place,
      // and its fit centred nothing, so they are fitted as a file opened
      // with them would be (#765). A view the user moved, or one an edit
      // emptied (Undo of that keeps the view), is no fit. Only this view's:
      // another package's is started again as it is shown.
      const first =
        fitted.current &&
        before !== null &&
        nodes.length === 0 &&
        next.diagram.nodes.length > 0 &&
        before.package === next.package &&
        Boolean(before.architecture) === Boolean(next.architecture);
      const find = (list: readonly DiagramNode[], id: string | null) => (id ? list.find((node) => node.id === id) : undefined);
      // The node kept in place is one that is still there: a removal takes
      // the anchor and the selection away, and selects what they were under.
      const survives = (node: DiagramNode | undefined) => node !== undefined && find(next.diagram.nodes, node.id) !== undefined;
      const kept =
        [find(nodes, anchor), find(nodes, selectedRef.current), find(nodes, added)].find(survives) ?? nodes.find(survives);
      const keptAfter = kept && find(next.diagram.nodes, kept.id);
      const addedNode = find(next.diagram.nodes, added);
      // The view is moved now, not a fit, and a relayout keeps it; the
      // first nodes' fit is made again as a new file's is.
      fitted.current = first;
      shown.current = null;
      setViewport((view) => {
        if (!view) return view;
        if (first) return fit(next.diagram.bounds, centreSize.width, centreSize.height);
        const placed = kept && keptAfter ? keepInPlace(view, kept.bounds, keptAfter.bounds) : view;
        return addedNode ? reveal(placed, addedNode.bounds, centreSize.width, centreSize.height) : placed;
      });
      if (added && !keepSelection) setSelected(added);
      else {
        // A node, a line, or the confidence Claim of an ACP, which is no node.
        const stays = (id: string) =>
          next.diagram.nodes.some((node) => node.id === id) ||
          findEdge(next.diagram, id) !== null ||
          next.diagram.edges.some((edge) => edge.acps.some((acp) => acp.claim === id));
        setSelected((current) => (current && stays(current) ? current : null));
      }
    },
    [centreSize],
  );

  return { viewport, selected, setSelected, centreSize, moveView, onCentreSize, fitAll, zoomBy, selectAndShow, refitIfFitted, keepPlace, followEdit };
}
