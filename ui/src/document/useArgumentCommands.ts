// What is added to the argument, and what an element or a line is marked as:
// elements, away elements, confidence claim points, multiplicities, challenges
// and defeats, with the choices the menus ask for first.
import { UNTAGGED_UNCHANGED } from '../languages/languages';
import { useCallback } from 'react';
import type { RemovalCiter, AcpChoices, PatternUseAsk, AcpKind, AddChoice, DefeatChoice, Declaration, Core, EditResult, ElementKind, FindingShown, LineEnds, NodeKind, MultiplicityChoices, AwayChoices, MultiplicityKind } from '../core/Core';
import type { TextOutcome } from '../properties/textDraft';
import { REVIEW_NOT_ANSWERED, type DocumentState, type EditShown, type Said } from './documentState';
import type { Edits } from './edits';

export function useArgumentCommands({ coreRef, shown, setReviewStale, edit }: Pick<Edits, 'coreRef' | 'shown' | 'setReviewStale' | 'edit'>) {
  /**
   * A proposal started, opened, closed, accepted or removed (milestone 4,
   * step 2): another case is shown, or the case changed, and everything is
   * read again as after an edit (PP3). `said` is the status it leaves.
   */
  const proposal = useCallback(
    (run: (on: Core) => Promise<EditResult>, said: DocumentState | undefined, onShown: EditShown) =>
      edit(run, 'proposal', null, null, onShown, said),
    [edit],
  );
  /**
   * Adds an element of `kind` under `parent` (null: at the top level), from
   * the add menu of `revision`; the core refuses it if that is not current.
   * `described`: the menu's, the relationship it joins that keeps its
   * description (#944), which the status says.
   */
  const add = useCallback(
    (parent: string | null, kind: ElementKind, revision: number, about: NodeKind | null, onShown: EditShown, described: string[] = []) =>
      void edit((on) => on.add(parent, kind, revision), 'add', parent, about, onShown, undefined, described),
    [edit],
  );
  /**
   * The away elements the add menu may offer under the node `parent` (W60,
   * W61), with the revision they are of; null if the document changed
   * before they came.
   */
  const awayChoices = useCallback(async (parent: string): Promise<AwayChoices | null> => {
    const on = coreRef.current;
    const revision = shown.current;
    if (!on || revision === null) return null;
    try {
      const answer = await on.awayChoices(parent);
      if (!answer || answer.revision !== revision || shown.current !== revision) return null;
      return answer;
    } catch {
      return null;
    }
  }, [coreRef, shown]);
  /**
   * Adds an away element of `kind` under the node `parent`, of kind
   * `about`, citing `cites` (W60 to W62), as chosen from the menu of
   * `revision`; the status names it and its module. Answers what the core
   * made of it.
   */
  const addAway = useCallback(
    async (
      parent: string,
      kind: ElementKind,
      cites: string,
      asContext: boolean,
      revision: number,
      about: NodeKind | null,
      onShown: EditShown,
      /** The relationship an away goal joins by support that keeps its description (#944). */
      described: string[] = [],
      /** The module it was chosen in, whose interface a contract cites it through (#1771). */
      module: string | null = null,
    ): Promise<{ outcome: TextOutcome; code: string | null }> => {
      let code: string | null = null;
      const outcome = await edit(
        async (on) => {
          const result = await on.addAway(parent, kind, cites, asContext, module, revision);
          if (result.result === 'refused') code = result.code;
          return result;
        },
        'add',
        parent,
        about,
        onShown,
        undefined,
        described,
      );
      return { outcome, code };
    },
    [edit],
  );
  /**
   * Adds a module reference under the node `parent`, of kind `about`,
   * naming the argument package `module` (W68), as chosen from the menu of
   * `revision`. Answers what the core made of it.
   */
  const addModuleReference = useCallback(
    async (
      parent: string,
      module: string,
      asContext: boolean,
      revision: number,
      about: NodeKind | null,
      onShown: EditShown,
    ): Promise<{ outcome: TextOutcome; code: string | null }> => {
      let code: string | null = null;
      const outcome = await edit(
        async (on) => {
          const result = await on.addModuleReference(parent, module, asContext, revision);
          if (result.result === 'refused') code = result.code;
          return result;
        },
        'add',
        parent,
        about,
        onShown,
      );
      return { outcome, code };
    },
    [edit],
  );
  /**
   * Adds the term `term` as context of the node `node`, of kind `about`
   * (W44), as asked at `revision`; the status names the context added.
   * Answers what the core made of it.
   */
  const addTermContext = useCallback(
    (node: string, term: string, revision: number, about: NodeKind, onShown: EditShown) =>
      edit(async (on, following) => on.addTermContext(node, term, await following(revision)), 'add', node, about, onShown),
    [edit],
  );
  /** The balls a line's menu may offer (W55), with the revision they are of; null if the document changed before they came. */
  const multiplicityChoices = useCallback(async (relationship: string, line: LineEnds): Promise<MultiplicityChoices | null> => {
    const on = coreRef.current;
    const revision = shown.current;
    if (!on || revision === null) return null;
    try {
      const answer = await on.multiplicityChoices(relationship, line);
      if (!answer || answer.revision !== revision || shown.current !== revision) return null;
      return answer;
    } catch {
      return null;
    }
  }, [coreRef, shown]);
  /**
   * Sets the ball of the line `line` of `relationship`, or removes it (W55),
   * from the menu of `revision`; the view keeps the line's upper end in
   * place. `offered` is what the menu said, for the status.
   */
  const setMultiplicity = useCallback(
    (relationship: string, line: LineEnds, kind: MultiplicityKind | null, offered: MultiplicityChoices, onShown: EditShown) =>
      edit(
        async (on, following) => on.setMultiplicity(relationship, line, kind, await following(offered.revision)),
        'mark',
        line.from,
        null,
        onShown,
        {
          kind: 'multiplicitySet',
          multiplicity: kind,
          // G5-Q1: a choice is named by its Goal, and its mark is not drawn.
          identifier: offered.identifier,
          choice: offered.choice,
          marked: kind !== null && offered.marks && offered.choice === null,
          // W91: None on the line into a choice clears its mark too, where nothing else needs it.
          unmarked: kind === null && offered.unmarks,
          unlabelled: kind !== 'many' && offered.labelled,
        },
      ),
    [edit],
  );
  /** The ACPs a line's menu may offer, with the revision they are of; null if the document changed before they came. */
  const acpChoices = useCallback(async (relationship: string, line: LineEnds): Promise<AcpChoices | null> => {
    const on = coreRef.current;
    const revision = shown.current;
    if (!on || revision === null) return null;
    try {
      const answer = await on.acpChoices(relationship, line);
      if (!answer || answer.revision !== revision || shown.current !== revision) return null;
      return answer;
    } catch {
      return null;
    }
  }, [coreRef, shown]);
  /**
   * Adds an ACP of `kind` to the line `line` of `relationship`, from the
   * menu of `revision`; the view keeps the line's upper end in place.
   */
  const addAcp = useCallback(
    (relationship: string, line: LineEnds, kind: AcpKind, packageName: string, revision: number, onShown: EditShown) =>
      void edit((on) => on.addAcp(relationship, line, kind, packageName, revision), 'acp', line.from, null, onShown),
    [edit],
  );
  /**
   * Names the goal `claim` as an ACP of the line `line` of `relationship`,
   * from the menu of `revision`; the status says `said`. The view keeps the
   * line's upper end in place.
   */
  const linkAcp = useCallback(
    (relationship: string, line: LineEnds, claim: string, said: { label: string; references: RemovalCiter[] }, revision: number, onShown: EditShown, onMade?: (revision: number) => void) =>
      void edit(
        async (on) => {
          const result = await on.linkAcp(relationship, line, claim, revision);
          if (result.result === 'applied') onMade?.(result.revision);
          return result;
        },
        'acp',
        line.from,
        null,
        onShown,
        { kind: 'acpLinked', ...said },
      ),
    [edit],
  );
  /**
   * Marks the node or line `at` defeated, or clears its defeat (W87, W88),
   * as asked at `revision`; the view keeps the node, or the line's upper
   * end, in place. `said` names them for the status.
   */
  const setDefeated = useCallback(
    (
      at: string,
      line: LineEnds | null,
      defeated: boolean,
      revision: number,
      about: NodeKind | null,
      said: { identifier: string; line?: { from: string; to: string } },
      onShown: EditShown,
    ) =>
      edit(
        async (on, following) => on.setDefeated(at, line, defeated, await following(revision)),
        'mark',
        line ? line.from : at,
        about,
        onShown,
        { kind: 'defeatSet', defeated, ...said },
      ),
    [edit],
  );
  /**
   * Sets the declaration of the relationship `relationship` back to
   * asserted (W89, #940), from the properties of `revision`. `line` names
   * it in the status, by its ends, with what it was declared; the view
   * keeps `from`, the node its lines leave, in place.
   */
  const clearDeclaration = useCallback(
    (relationship: string, revision: number, line: { from: string; to: string[]; declaration: Declaration }, anchor: string | null, onShown: EditShown) =>
      edit(
        async (on, following) => on.clearDeclaration(relationship, await following(revision)),
        'mark',
        anchor,
        null,
        onShown,
        { kind: 'declarationCleared', ...line },
      ),
    [edit],
  );
  /**
   * Tags each text of the case that has no language with `language`, the
   * person's choice, as counted at `revision`, `count` of them (#1195,
   * W92): one undo step, said in the status with Undo. Answers the code it
   * was refused with, or null.
   */
  const tagUntagged = useCallback(
    async (language: string, revision: number, count: number, onShown: EditShown): Promise<string | null> => {
      let code: string | null = null;
      const outcome = await edit(
        async (on, following) => {
          const result = await on.tagUntagged(language, await following(revision));
          if (result.result === 'refused') code = result.code;
          return result;
        },
        'mark',
        null,
        null,
        onShown,
        { kind: 'untaggedTagged', count, language },
      );
      // Nothing left to tag by the time it was made: said, as a refusal is.
      if (outcome === 'unchanged') return UNTAGGED_UNCHANGED;
      return outcome === 'refused' ? (code ?? '') : null;
    },
    [edit],
  );
  /**
   * Mark Defeated or Clear Defeat for the node or line `at` (W87, W88), with
   * the revision it is of; null if the document changed before it came.
   */
  const defeatChoice = useCallback(async (at: string, line: LineEnds | null): Promise<DefeatChoice | null> => {
    const on = coreRef.current;
    const revision = shown.current;
    if (!on || revision === null) return null;
    try {
      const answer = await on.defeatChoice(at, line);
      if (!answer || answer.revision !== revision || shown.current !== revision) return null;
      return answer;
    } catch {
      return null;
    }
  }, [coreRef, shown]);
  /**
   * The challenge items of a node's or a line's menu, with the revision they
   * are of; null if the document changed before they came.
   */
  const challengeChoices = useCallback(async (at: string, line: LineEnds | null): Promise<{ revision: number; choices: AddChoice[] } | null> => {
    const on = coreRef.current;
    const revision = shown.current;
    if (!on || revision === null) return null;
    try {
      const answer = await on.challengeChoices(at, line);
      if (!answer || answer.revision !== revision || shown.current !== revision) return null;
      return { revision, choices: answer.choices };
    } catch {
      return null;
    }
  }, [coreRef, shown]);
  /**
   * Challenges the node `at`, or with `line` that line of the relationship
   * `at`, with a new element of `kind`, from the menu of `revision`: a
   * counter goal or counter evidence, which the status names.
   */
  const challenge = useCallback(
    (at: string, line: LineEnds | null, kind: ElementKind, revision: number, about: NodeKind | null, onShown: EditShown) =>
      // The view keeps what is challenged in place: the node, or the line's upper end.
      void edit((on) => on.challenge(at, line, kind, revision), 'challenge', line ? line.from : at, about, onShown),
    [edit],
  );
  /**
   * Records the challenge `id` in the case (CR7 of the challenge round): a
   * counter goal on its node, one undo step, from the case of `revision`, as
   * the finding was `asShown`, by `by` with an optional note. Shown as an edit is, the status naming
   * the counter goal. Answers the refusal, its code and arguments, or null.
   * With `refuted`, it is refuted with `note`, its reason, and recorded so
   * (CR8): the counter goal, a second stating the note that challenges its
   * line, and that line marked defeated, still one undo step.
   */
  const recordChallenge = useCallback(
    async (
      id: string,
      asShown: FindingShown,
      by: string | null,
      note: string | null,
      revision: number,
      onShown: EditShown,
      refuted = false,
    ): Promise<{ code: string; arguments: string[] } | null> => {
      let refused: { code: string; arguments: string[] } | null = null;
      // Said once made: a refutation names the counter goal that counters it too (CR8).
      const said: Extract<Said, { kind: 'challengeRecorded' }> = { kind: 'challengeRecorded', finding: id, identifier: '', refuted };
      const outcome = await edit(
        async (on, following) => {
          const asked = await following(revision);
          const result = refuted ? await on.recordRefutation(id, asShown, by, note, Date.now(), asked) : await on.recordChallenge(id, asShown, by, note, Date.now(), asked);
          if (result.result === 'refused') {
            // Said where it was asked, in the Review tab: nothing changed.
            refused = { code: result.code, arguments: result.arguments };
            return { result: 'unchanged' };
          }
          // Read only for the status: the change is made, so a failed read names it by its id.
          if (result.counteredBy) said.counteredBy = (await on.element(result.counteredBy).catch(() => null))?.identifier ?? result.counteredBy;
          return { result: 'applied', revision: result.revision, element: result.counterGoal, created: result.created, changed: result.changed, deleted: result.deleted };
        },
        // The view keeps the challenged node in place, as Add Counter Goal does.
        'challenge',
        asShown.node,
        null,
        onShown,
        said,
      );
      if (outcome === 'refused' && refused === null) refused = { code: REVIEW_NOT_ANSWERED, arguments: [] };
      if (outcome === 'applied') setReviewStale(true);
      return refused;
    },
    [edit, setReviewStale],
  );
  /**
   * The add menu's choices for `parent` (null: the empty canvas), with the
   * revision they are of; null if the document changed before they came.
   */
  const addChoices = useCallback(async (parent: string | null): Promise<{ revision: number; choices: AddChoice[] } | null> => {
    const on = coreRef.current;
    const revision = shown.current;
    if (!on || revision === null) return null;
    try {
      const answer = await on.addChoices(parent);
      if (!answer || answer.revision !== revision || shown.current !== revision) return null;
      return { revision, choices: answer.choices };
    } catch {
      return null;
    }
  }, [coreRef, shown]);
  /**
   * Adds a choice below the Goal `id`, of identifier `goal`, over its
   * support lines (W83), as its menu of `revision` offered; the view
   * selects the choice.
   */
  const addChoice = useCallback(
    (id: string, revision: number, goal: string, onShown: EditShown) =>
      edit(async (on, following) => on.addChoice(id, await following(revision)), 'add', id, 'goal', onShown, { kind: 'choiceAdded', goal }),
    [edit],
  );
  /** Removes the choice `id` (W85), as its menu of `revision` offered; its alternatives stay under the Goal. */
  const removeChoice = useCallback(
    (id: string, revision: number, onShown: EditShown) =>
      edit(async (on, following) => on.removeChoice(id, await following(revision)), 'remove', id, 'choice', onShown, { kind: 'choiceRemoved' }),
    [edit],
  );
  /**
   * Uses the pattern whose file text is `text` as `ask` says, as asked at
   * `revision` (W80, W81): one undo step, the Goal that stands for the
   * pattern's top selected. `name` is the pattern's, in `language`, for the
   * status. Null when it is made, else the code it was
   * refused with, which the status line says too: empty when the core gave
   * none (it failed, and the status line says so).
   */
  const applyPattern = useCallback(
    async (text: string, ask: PatternUseAsk, revision: number, name: string, onShown: EditShown, language?: string | null): Promise<string | null> => {
      let code: string | null = null;
      const outcome = await edit(
        async (on, following) => {
          const result = await on.usePattern(text, ask, await following(revision));
          if (result.result === 'refused') code = result.code;
          return result;
        },
        'add',
        ask.goal,
        'goal',
        onShown,
        { kind: 'patternUsed', name, language },
      );
      return outcome === 'applied' ? null : (code ?? '');
    },
    [edit],
  );
  return {
    proposal,
    add,
    awayChoices,
    addAway,
    addModuleReference,
    addTermContext,
    multiplicityChoices,
    setMultiplicity,
    acpChoices,
    addAcp,
    linkAcp,
    setDefeated,
    clearDeclaration,
    tagUntagged,
    defeatChoice,
    challengeChoices,
    challenge,
    recordChallenge,
    addChoices,
    addChoice,
    removeChoice,
    applyPattern,
  };
}
