// Using a pattern (W80, W81; TP9): from a file, from the Patterns panel, or
// drawn in the case; where it may be used, and why not.

import { useCallback, useEffect, useRef, useState } from 'react';
import type { PatternUseAsk } from '../core/Core';
import { addItems, reasonPhrase } from '../diagram/addMenu';
import { PATTERN_UNREAD, PATTERN_UNREADABLE } from './patternUse';
import type { MessageKey } from '../i18n/messages';
import type { UsePatternAsk } from './UsePatternDialog';
import { INSTANTIATE_UNREAD } from './instantiate';
import { usePatternLibrary, type LibraryEntry } from './patternLibrary';
import type { CaseDocument } from '../document/useDocument';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

export function usePatternUse({
  core,
  opened,
  diagram,
  outline,
  caseOpen,
  isPattern,
  selected,
  proposalOpen,
  shownPackage,
  shownContract,
  readOnlyView,
  editReadOnly,
  library,
  guard,
  t,
  doc,
}: Pick<CaseDocument, 'opened' | 'diagram' | 'outline'> & {
  core: CaseDocument['core'];
  caseOpen: boolean;
  isPattern: boolean;
  selected: string | null;
  proposalOpen: string | null;
  shownPackage: string | null;
  shownContract: boolean;
  readOnlyView: boolean;
  editReadOnly: string | undefined;
  library: ReturnType<typeof usePatternLibrary>;
  /** Asks what may be lost, once `read` says there is something to open, and goes on unless something else is asked for since. */
  guard: (then: () => void, read?: Promise<boolean>) => void;
  t: T;
  doc: CaseDocument;
}) {
  const { refresh: refreshLibrary } = library;
  const { addChoices } = doc;
  // Use pattern… (W80, W81): a pattern file chosen, by the desktop's open
  // dialog or the browser's file input, read by the core, and its dialog
  // opened for the Goal `goal`, or for a new top-level Goal.
  const [useAsk, setUseAsk] = useState<UsePatternAsk | null>(null);
  const patternInput = useRef<HTMLInputElement>(null);
  // The last one asked for, on which Goal: an answer to an earlier one, or
  // to one of another file, is dropped (#1775).
  const patternAsked = useRef<{ goal: string | null }>({ goal: null });
  useEffect(() => {
    patternAsked.current = { goal: null };
    setUseAsk(null);
  }, [opened]);
  /** Why Use pattern… cannot be used on `goal` (null: the empty canvas), or null when it can. */
  const patternRefusal = (goal: string | null): string | null => {
    if (goal === null) return null;
    const node = diagram?.diagram.nodes.find((each) => each.id === goal);
    if (!node || node.kind !== 'goal') return t('usePatternOnlyGoal');
    if (diagram?.diagram.edges.some((edge) => edge.from === goal && edge.kind === 'supportedBy')) return t('menuReasonSupportedBelow');
    return null;
  };
  /** The Goal Use pattern… was asked on, as its dialog names it, or null for a new top-level Goal. */
  const patternGoalAsked = ({ goal }: { goal: string | null }): UsePatternAsk['goal'] => {
    const row = goal ? outline.find((each) => each.id === goal && !each.reference) : undefined;
    return goal ? { id: goal, identifier: row?.identifier ?? goal, statement: row?.statement ?? null, statementLanguage: row?.statementLanguage } : null;
  };
  /** The one the browser's file input was opened for. */
  const patternPicked = useRef<{ goal: string | null } | null>(null);
  /** The request a file picked in the browser is for, given to `readPattern` or `patternUnreadable` with it. */
  const patternRequest = () => patternPicked.current ?? patternAsked.current;
  const readPattern = async (file: string, text: string, asked: { goal: string | null }) => {
    if (!core || !diagram || asked !== patternAsked.current) return;
    const goal = patternGoalAsked(asked);
    const revision = diagram.revision;
    let result: UsePatternAsk['result'];
    try {
      result = await core.patternForm(text);
    } catch {
      // Not silent: the dialog says the pattern in the file was not read.
      result = { kind: 'refused', code: PATTERN_UNREAD };
    }
    if (asked !== patternAsked.current) return;
    setUseAsk({
      file,
      text,
      result,
      revision,
      goal,
    });
  };
  /** A file chosen that could not be read: refused as a file that is not a pattern is, and another can be chosen. */
  const patternUnreadable = (file: string, asked: { goal: string | null }) => {
    if (!diagram || asked !== patternAsked.current) return;
    setUseAsk({ file, text: '', result: { kind: 'refused', code: PATTERN_UNREADABLE }, revision: diagram.revision, goal: patternGoalAsked(asked) });
  };
  const startUsePattern = (goal: string | null) => {
    if (!core) return;
    const asked = { goal };
    patternAsked.current = asked;
    if (core.pickPatternFile) {
      void core.pickPatternFile().then(
        (picked) => {
          if (picked) void readPattern(picked.name, picked.text, asked);
        },
        // The desktop names no file it could not read.
        () => patternUnreadable('', asked),
      );
    } else {
      patternPicked.current = asked;
      patternInput.current?.click();
    }
  };
  // Instantiate… (T10; TP17): the core reads the branch drawn with pattern
  // notation as the pattern it would be once moved into a pattern package,
  // and the dialog opens on the Goal it hangs from.
  const startInstantiate = async (node: string) => {
    if (!core || !diagram) return;
    const asked = { goal: node };
    patternAsked.current = asked;
    const revision = diagram.revision;
    let read: Awaited<ReturnType<typeof core.instantiateForm>>;
    try {
      read = await core.instantiateForm(node);
    } catch {
      // Not silent: the dialog says the branch was not read.
      read = { kind: 'refused', code: INSTANTIATE_UNREAD };
    }
    if (asked !== patternAsked.current) return;
    const goal = read.kind === 'form' ? read.goal : node;
    const row = outline.find((each) => each.id === goal && !each.reference);
    setUseAsk({
      file: '',
      text: '',
      result: read.kind === 'form' ? { kind: 'form', form: read.form } : { kind: 'refused', code: read.code, line: read.line },
      revision,
      goal: { id: goal, identifier: row?.identifier ?? goal, statement: row?.statement ?? null, statementLanguage: row?.statementLanguage },
      instantiate: true,
    });
  };
  const previewPattern = useCallback(
    (text: string, ask: PatternUseAsk) => (core ? core.patternPreview(text, ask) : Promise.reject(new Error('no core'))),
    [core],
  );
  const patternOffered = () => caseOpen && !isPattern && !readOnlyView && proposalOpen === null;
  // Edit ▸ Use pattern… builds under the Goal selected, or a new Goal on the
  // canvas when nothing is: where the menus would offer it, a Goal added
  // there (W81). The core's add choices say so, as for the menus.
  const editPatternGoal = selected && diagram?.diagram.nodes.some((node) => node.id === selected) ? selected : null;
  const editPatternKey = `${diagram?.revision ?? ''}|${shownPackage ?? ''}|${selected ?? ''}`;
  const [editPatternChecked, setEditPatternChecked] = useState<{ key: string; reason: string | null } | null>(null);
  useEffect(() => {
    if (!diagram || isPattern || readOnlyView) return;
    const key = editPatternKey;
    const goal = editPatternGoal;
    // A line or an ACP selected: nothing is built on it.
    if (selected !== null && goal === null) {
      setEditPatternChecked({ key, reason: t('usePatternOnlyGoal') });
      return;
    }
    let live = true;
    void addChoices(goal).then(
      (answer) => {
        if (!live || !answer) return;
        let reason: string | null;
        if (goal !== null) {
          const first = answer.choices.find((choice) => choice.refusal !== null)?.refusal ?? null;
          reason = addItems(answer.choices, t).length > 0 ? null : first ? reasonPhrase(first, 'goal', t) : t('usePatternOnlyGoal');
        } else {
          const offered = answer.choices.find((choice) => choice.kind === 'goal');
          reason = shownContract
            ? reasonPhrase('AF-EDIT-080', null, t)
            : !offered
              ? t('usePatternOnlyGoal')
              : offered.refusal !== null
                ? reasonPhrase(offered.refusal, null, t)
                : null;
        }
        setEditPatternChecked({ key, reason });
      },
      () => undefined,
    );
    return () => {
      live = false;
    };
    // The key names the revision, the module shown and the selection.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [editPatternKey, isPattern, readOnlyView, shownContract, addChoices, t]);
  /** Why Edit ▸ Use pattern… is unavailable, or null when it is not; undefined while the core is asked. */
  const editPatternReason = (): string | null | undefined => {
    const refused = patternRefusal(editPatternGoal);
    if (refused !== null) return refused;
    return editPatternChecked?.key === editPatternKey ? editPatternChecked.reason : undefined;
  };

  /**
   * Why the Patterns panel's Use pattern… cannot use `entry` now (TP9): as
   * Edit ▸ Use pattern…, on the Goal selected or a new top-level Goal, and
   * not with a pattern Use pattern… would refuse. Undefined while the core
   * is asked.
   */
  const whyNotUse = (entry: LibraryEntry): string | null | undefined => {
    if (!caseOpen) return t('patternsNoCase');
    if (isPattern) return t('patternsWithinPattern');
    if (proposalOpen !== null) return t('patternsProposalOpen');
    if (readOnlyView) return editReadOnly ?? t('patternsReadOnly');
    if (entry.summary.unusable) return reasonPhrase(entry.summary.unusable, null, t);
    return editPatternReason();
  };
  const useFromLibrary = (entry: LibraryEntry) => {
    if (whyNotUse(entry) !== null) return;
    const asked = { goal: editPatternGoal };
    patternAsked.current = asked;
    // The file as it is now: a file of a folder may have changed since it was listed.
    void library.text(entry).catch(() => null).then((text) => {
      if (text !== null) {
        void readPattern(entry.file.name, text, asked);
        return;
      }
      patternUnreadable(entry.file.name, asked);
      void refreshLibrary();
    });
  };
  const openFromLibrary = (entry: LibraryEntry) => {
    if (entry.kind !== 'shipped') return guard(() => doc.openLibrary(entry.file.id, entry.file.name));
    // Read before it is asked: what is changed meanwhile is asked about (#1744).
    // Asked for as it is clicked, though: what is asked for after it wins (#1775).
    let text: string | null = null;
    const read = library.text(entry).then((there) => {
      text = there;
      return there !== null;
    });
    guard(() => {
      if (text !== null) doc.openShipped(entry.file.name, text);
    }, read);
  };
  return {
    useAsk,
    setUseAsk,
    patternInput,
    patternRefusal,
    patternRequest,
    readPattern,
    patternUnreadable,
    startUsePattern,
    startInstantiate,
    previewPattern,
    patternOffered,
    whyNotUse,
    useFromLibrary,
    openFromLibrary,
  };
}
