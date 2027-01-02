// The review the user asks of their own agents (DL16): asking for it, how far
// it has come, what the status bar says of it, and how it ends.

import { useEffect, useMemo, useRef, useState } from 'react';
import type { AskReviewFor } from './AskReviewDialog';
import type { Agents, Core, RequestKind, Review, ReviewAsk, ReviewScope } from '../core/Core';
import type { RequestedMarks } from '../canvas/draw';
import type { MessageKey } from '../i18n/messages';
import { activityOf, beingChecked, checkingNode, pickedUp, requestNodes, requestProgress, requestState } from './reviewRequest';
import { reviewStatusText } from './ReviewStatus';
import { reviewRefusal } from './FindingDialog';
import { namedFor, type Recording } from './useReviewer';
import type { CaseDocument } from '../document/useDocument';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

export function useReviewRequest(
  core: Core | null,
  {
    opened,
    caseOpen,
    review,
    outline,
    diagram,
    selected,
    descriptions,
    fileName,
    agents,
    now,
    recording,
    nodeName,
    t,
    doc,
    onAsked,
  }: Pick<CaseDocument, 'opened' | 'outline' | 'descriptions' | 'diagram' | 'fileName'> & {
    caseOpen: boolean;
    review: Review | null;
    selected: string | null;
    agents: Agents | null;
    now: number;
    /** Who it is recorded as, asked for while no name is set (#1925). */
    recording: Recording;
    nodeName: (id: string) => string;
    t: T;
    doc: Pick<CaseDocument, 'say' | 'changeReview' | 'sameFile'>;
    onAsked: () => void;
  },
) {
  // Ask an agent to review… (DL16): offered while the user's own agents can
  // reach the case (Agents (MCP) on, in the desktop). Asking is a change to
  // the review, as filing is: the request is kept in it, and in its report
  // and recovery copy, the next replacing it. The page shows the active one
  // in the Review tab and on the diagram until it is withdrawn, and tells
  // the shell it and the node selected, which an agent reads with
  // `review_request` when the user asks it to in its chat. Nothing is
  // copied: the user asks in their own words.
  const reach = !!core?.agents && agents?.on === true;
  // Held with the file it was made on: one of an earlier file is none, from
  // the render that shows the new file.
  const [askingFor, setAskingFor] = useState<{ about: AskReviewFor; kind: RequestKind; of: typeof opened } | null>(null);
  // With no case open there is no request either.
  const about = caseOpen && askingFor?.of === opened ? askingFor.about : null;
  useEffect(() => {
    if (caseOpen) return;
    setAskingFor(null);
  }, [caseOpen]);
  const askingKind: RequestKind = askingFor?.kind ?? 'review';
  const setAsking = (about: AskReviewFor | null, kind: RequestKind = 'review') => setAskingFor(about ? { about, kind, of: opened } : null);
  // The review's active request, as the shell is told it. The review is of
  // the file open (`useReview`), so the shell is never told the last case's
  // request after the case changed.
  const activeRequest = caseOpen ? (review?.requests.find((each) => each.status.status === 'active') ?? null) : null;
  const request = useMemo<ReviewAsk | null>(
    () => (activeRequest ? { id: activeRequest.id, scope: activeRequest.scope, nodes: activeRequest.nodes, at: activeRequest.at } : null),
    // A new review read holds the same request again: told once, unless
    // what it is changed (another report opened in place of the review).
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [activeRequest?.id, activeRequest?.at, activeRequest?.scope, activeRequest?.nodes.join(' ')],
  );
  // A node, or an ACP's description, which is reviewed as one (V14).
  const selectedNode = selected !== null && (diagram?.diagram.nodes.some((node) => node.id === selected) || descriptions.some((each) => each.id === selected)) ? selected : null;
  useEffect(() => {
    const link = core?.agents;
    if (!link || !reach) return;
    link.tell(request, selectedNode, fileName ?? null).catch(() => undefined);
  }, [core, reach, request, selectedNode, fileName]);
  /** Ask an agent to review… or, with `challenge`, Ask an agent to challenge… (CR3 of the challenge round), about the node `id`. */
  const start = (id: string, kind: RequestKind = 'review') => {
    setAsking({ node: id, name: nodeName(id), under: requestNodes(outline, descriptions, id, 'branch').length - 1, whole: requestNodes(outline, descriptions, id, 'case').length }, kind);
  };
  const ask = async (scope: ReviewScope) => {
    if (!about) return;
    const asked = askingKind;
    // Not given: nothing is asked for, and the dialog stays.
    const by = recording.now() ?? (await namedFor(recording, doc.sameFile()));
    if (by === null) return;
    setAsking(null);
    const nodes = requestNodes(outline, descriptions, about.node, scope);
    const at = Date.now();
    const result = await doc.changeReview((on) => (asked === 'challenge' ? on.askChallenge(scope, nodes, by, at) : on.askReview(scope, nodes, by, at)));
    if (result.result === 'refused') {
      doc.say({ kind: 'reviewRequestRefused', text: reviewRefusal(result.code, result.arguments, t) });
      return;
    }
    doc.say({ kind: asked === 'challenge' ? 'challengeAsked' : 'reviewAsked', id: result.finding ?? '' });
    // Where it is kept: the Review tab, with how to start it.
    onAsked();
  };
  // How far the request has come: a node is checked once every pass of its
  // profile has filed since it was asked, by anyone (RP2). A node no longer
  // in the case, and a neutral node, which has no profile and so no packet,
  // cannot be: they are left out, of the count and of the marks.
  // A challenge request counts its nodes challenged, and the challenges
  // open on them (CR10 of the challenge round).
  const kind: RequestKind = activeRequest?.kind ?? 'review';
  const progress = useMemo(() => (request ? requestProgress(request, review, kind) : null), [request, review, kind]);
  // What agents did on the request, as the core measured it from the
  // calls it answered (step 2): what waiting, in progress and quiet are
  // read from (RP3), and the node being checked. Not any call: a call for
  // another request, or for none, is not activity on this one.
  const activity = request ? activityOf(request, agents?.activity) : null;
  // In the browser, whether af-mcp was paired since agents were turned on:
  // dialing again is then a pairing lost, not one still to be made.
  const [paired, setPaired] = useState(false);
  const pairingState = agents?.pairing?.state ?? null;
  useEffect(() => {
    if (pairingState === 'connected') setPaired(true);
    else if (pairingState === null) setPaired(false);
  }, [pairingState]);
  // The request's state, said in the status bar (RP1, RP3): derived, never set.
  const state =
    request && progress
      ? requestState(
          request,
          progress,
          { on: reach, listening: agents?.listening ?? false, pairing: agents?.pairing ?? null, paired: paired, activity },
          now,
        )
      : null;
  const current = checkingNode(state, progress, activity?.node);
  const checking = current === null ? null : (outline.find((row) => row.id === current && !row.reference)?.identifier ?? nodeName(current));
  const reading = activity?.reading ?? null;
  const shown = request && state && progress ? { id: request.id, kind, state, checked: progress.checked.size, total: progress.nodes.length, node: checking, reading, last: activity?.last } : null;
  // What the status bar's review button says, said for a screen reader as
  // the state changes (WCAG 4.1.3): not each count, minute or file read, and not
  // finished, which the Notice says. A cancel is the status line's.
  const [announced, setAnnounced] = useState('');
  const stateSaid = useRef<string | null>(null);
  const stateKey = request && state ? `${request.id} ${state.state}` : null;
  useEffect(() => {
    if (stateKey === stateSaid.current) return;
    stateSaid.current = stateKey;
    if (!shown || shown.state.state === 'done') return;
    setAnnounced(reviewStatusText(shown, t));
    // Once per state of a request.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [stateKey]);
  // By what it holds, not by each call an agent makes: the diagram is drawn
  // again only when a mark changes.
  const being = progress ? [...beingChecked(state, progress, kind, activity?.nodes ?? [])].join(' ') : '';
  const marks = useMemo<RequestedMarks | null>(
    () => (progress ? { nodes: new Set(progress.nodes), checked: progress.checked, being: new Set(being === '' ? [] : being.split(' ')) } : null),
    [progress, being],
  );
  /**
   * Cancel review (RP4 to RP7): the request ends, and with it its review;
   * the core refuses agents its nodes until the user asks again. What was
   * filed stays (RP9), and the status line says how many findings. The
   * shell is then told none. A proposal open does not hold it.
   */
  const cancel = async () => {
    if (!request) return;
    const id = request.id;
    const findings = progress?.findings ?? 0;
    const result = await doc.changeReview((on) => on.withdrawReviewRequest(id, Date.now()));
    if (result.result === 'refused') doc.say({ kind: 'reviewRequestRefused', text: reviewRefusal(result.code, result.arguments, t) });
    else {
      // The status line says it, a polite region itself.
      doc.say({ kind: 'reviewCancelled', id, findings, challenge: kind === 'challenge' });
    }
  };
  /** Dismiss, once every node is checked. The shell is then told none. */
  const dismiss = async () => {
    if (!request) return;
    const id = request.id;
    const result = await doc.changeReview((on) => on.dismissReviewRequest(id, Date.now()));
    if (result.result === 'refused') doc.say({ kind: 'reviewRequestRefused', text: reviewRefusal(result.code, result.arguments, t) });
  };
  // A request that finishes while the page watches is announced once, in
  // the one Notice (RP10, RP11): finished is read from the filings, never
  // said by the agent. One already done when the case is opened is not.
  const [finished, setFinished] = useState<{ id: string; kind: RequestKind; checked: number; total: number } | null>(null);
  const unfinished = useRef(new Set<string>());
  const finishedNow = request && progress?.done ? { id: request.id, kind, checked: progress.checked.size, total: progress.nodes.length } : null;
  useEffect(() => {
    if (!request || !progress) return;
    if (!progress.done) unfinished.current.add(request.id);
    else if (finishedNow && unfinished.current.delete(request.id)) setFinished(finishedNow);
    // Once per request, as it becomes done.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [request?.id, progress?.done]);
  // The Notice is the request's: it goes when the request is dismissed,
  // cancelled or replaced, or another review is opened.
  useEffect(() => {
    setFinished((shown) => (shown && shown.id === request?.id ? shown : null));
  }, [request?.id]);
  useEffect(() => {
    unfinished.current.clear();
    setFinished(null);
  }, [opened]);
  // What Cancel review asks first, once something was picked up (RP5):
  // what stays, and that the agent is stopped in its own chat.
  const confirmCancel =
    request && progress && pickedUp(request, progress, activity)
      ? progress.filed
        ? t(kind === 'challenge' ? 'challengeCancelConfirm' : 'reviewCancelConfirm', { id: request.id, count: progress.findings })
        : t(kind === 'challenge' ? 'challengeCancelConfirmNothing' : 'reviewCancelConfirmNothing', { id: request.id })
      : null;
  return {
    /** The user's agents can reach the case: a review can be asked of them. */
    reach,
    /** What is being asked, in its dialog. */
    asking: about ? { about, kind: askingKind } : null,
    start,
    ask,
    stopAsking: () => setAsking(null),
    /** The active request, and how far it has come. */
    request,
    kind,
    progress,
    state,
    shown,
    announced,
    marks,
    checking,
    confirmCancel,
    cancel,
    dismiss,
    finished,
    forgetFinished: () => setFinished(null),
  };
}
