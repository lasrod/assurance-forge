// What the status line says of each state the document is set to: its words,
// the case texts they quote, and which of them a popup at a control says instead.

import type { ReactNode } from 'react';
import type { ArtifactField, BallGone, Package, TextField } from '../core/Core';
import { citerNames, heldLineName, heldText, refusalText } from '../diagram/addMenu';
import { declarationWords } from '../properties/ElementProperties';
import { linkedFileName, linkedReason } from '../modules/LinkedFilesDialog';
import { recoveryReason, unreadableSaid } from './recoveryOffers';
import { promotionText, sharingText, withReferences } from '../modules/moduleSharing';
import { languageName } from '../design';
import { isExportRefusal, isMessageKey, nameList, type Language, type MessageKey } from '../i18n/messages';
import { quoting, slot, type Quoted } from '../shared/caseText';
import { problemKind } from '../i18n/problemKinds';
import { wordRefusal } from '../i18n/refusals';
import { PATTERN_TOPICS } from '../patterns/patternEditor';
import type { DocumentState } from '../document/documentState';
import { kindName } from '../shared/nodeNames';
import { reviewRefusal } from '../review/FindingDialog';
import { acceptedSavedWords, isReportCode, saveReason, savedWords } from './saveWords';
import { unknownWords, VERDICTS } from '../overview/ChangeView';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** A text of an element, as Element Properties labels it. */
const TEXT_FIELDS: Record<TextField, MessageKey> = {
  identifier: 'propertyId',
  name: 'propertyName',
  statement: 'propertyStatement',
  multiplicityLabel: 'propertyMultiplicityLabel',
  participant: 'propertyParticipant',
};

/** Why a review report was not saved or opened, in words: its code's, with its arguments. */
function reportReason(code: string, args: readonly string[], t: T): string {
  if (isReportCode(code)) {
    return t(code, { 0: args[0] ?? '', 1: args[1] ?? '', 2: args[2] ?? '' });
  }
  return code.startsWith('AF-REVIEW-') ? reviewRefusal(code, args, t) : code;
}

/** Why a change file was not opened (#1489), in words. */
function changesReason(code: string, args: readonly string[], t: T): string {
  return isMessageKey(code) ? t(code, { 0: args[0] ?? '' }) : code;
}

/** What a line's removal says of the ball that went with it, on the node `identifier`: its mark stays. */
function ballGone(ball: BallGone, identifier: string, t: T): string[] {
  const said = [t(ball.kind === 'many' ? 'ballWentMany' : 'ballWentOptional', { identifier })];
  // The mark is not the ball's (W54): said only where there is one.
  if (ball.marked) said.push(t('ballWentMarked', { identifier }));
  if (ball.labelled) said.push(t('multiplicityLabelRemoved'));
  return said;
}

/** What was answered, `said`, and what could not be read as the file opened, by its codes, after it. */
function withUnread(said: StatusWords, unread: readonly string[] | undefined, t: T): StatusWords {
  const also = unreadableSaid(unread ?? [], t);
  return also === null ? said : { ...said, text: t('recoveryUnreadableBoth', { setAside: said.text, notRead: also }), tone: 'error' };
}

/** Each state the document is set to says something new: its own key, for the status line's polite region. */
const messageKeys = new WeakMap<DocumentState, number>();
let messagesSaid = 0;
export function messageKey(state: DocumentState): number {
  let key = messageKeys.get(state);
  if (key === undefined) {
    messagesSaid += 1;
    key = messagesSaid;
    messageKeys.set(state, key);
  }
  return key;
}

/**
 * The messages a popup at a control says as well (UT3): the status line
 * shows them, with Undo, and leaves saying them to the popup, so a screen
 * reader hears each once (#990). Kept for the message, so the popup closing
 * does not make the status line say it after all.
 */
export const saidAtControl = new WeakSet<DocumentState>();

/**
 * What the status line says: the interface's words, with the place of each
 * case text it quotes held by its `slot`, and those texts with their
 * languages (WCAG 3.1.2, #1190).
 */
export interface StatusWords {
  text: string;
  tone?: 'error' | 'warning';
  quoted?: Quoted[];
}

/** A status's words on the page: each case text it quotes in a span with its `lang`. */
export function statusShown(words: Pick<StatusWords, 'text' | 'quoted'>): ReactNode {
  return words.quoted ? quoting(words.text, words.quoted) : words.text;
}

/** The sentence `key` says, its `name` the case text `name` in `language`. */
export function nameWords(t: T, key: MessageKey, name: string, language: string | null | undefined): StatusWords {
  return { text: t(key, { name: slot(0) }), quoted: [{ text: name, language }] };
}

/** A package as the status names it: its name in its language, else its id, which is no case text (#1190). */
export function packageNamed(item: Package): { name: string; language: string | null | undefined } {
  const name = item.name?.trim();
  return name ? { name, language: item.nameLanguage } : { name: item.id, language: undefined };
}

/** What the status says of an Artifact's name, version, date, owner or status set (W53; the name, #1362): for its evidence, or for every evidence citing it. */
const ARTIFACT_CHANGED: Record<ArtifactField, { one: MessageKey; shared: MessageKey }> = {
  name: { one: 'artifactNameChanged', shared: 'artifactNameChangedFor' },
  version: { one: 'versionChanged', shared: 'versionChangedFor' },
  date: { one: 'dateChanged', shared: 'dateChangedFor' },
  owner: { one: 'ownerChanged', shared: 'ownerChangedFor' },
  status: { one: 'approvalStatusChanged', shared: 'approvalStatusChangedFor' },
};

/** What the status line says of `state`. */
export function statusWords(state: DocumentState, t: T, language: Language): StatusWords {
  switch (state.kind) {
    case 'starting':
      return { text: t('starting') };
    case 'failed':
      if (state.code === 'font-unreadable') return { text: t('fontUnreadable', { face: state.detail }), tone: 'error' };
      if (state.code === 'font-missing') return { text: t('fontMissing'), tone: 'error' };
      return { text: t('failed'), tone: 'error' };
    // The Welcome screen says how to start (R11).
    case 'empty':
      return { text: '' };
    case 'recentClearFailed':
      return { text: t('recentClearFailed'), tone: 'error' };
    case 'recentCleared':
      return { text: t('recentCleared') };
    case 'openCancelled':
      return { text: state.name ? t('openCancelled', { name: state.name }) : t('openCancelledUnnamed') };
    case 'recentGone':
      return { text: t('recentGone'), tone: 'error' };
    case 'libraryGone':
      return { text: t('libraryGone'), tone: 'error' };
    case 'unreadable':
      return { text: t('unreadable'), tone: 'error' };
    case 'exampleMissing':
      return { text: t('exampleMissing'), tone: 'error' };
    case 'updatedMeanwhile':
      return { text: t('updatedMeanwhile', { failed: t(state.failed) }), tone: 'error' };
    case 'relayoutFailed':
      return { text: t('relayoutFailed'), tone: 'error' };
    case 'fontsMissing':
      return { text: t('fontsMissing'), tone: 'error' };
    case 'fontsFailed':
      return { text: t(state.open ? 'fontsFailed' : 'fontsNotLoaded'), tone: 'error' };
    case 'added': {
      const said = [
        state.module
          ? t('awayAdded', { kind: kindName(state.added, t), identifier: state.identifier, module: state.module })
          : t('added', { kind: kindName(state.added, t), identifier: state.identifier }),
      ];
      // The line it joins as a premise keeps its description (#944).
      if (state.described && state.described.length > 0) said.push(t('premisesKeptDescription', { identifiers: state.described.join(t('listSeparator')) }));
      return { text: said.join(t('sentenceJoin')) };
    }
    case 'acpAdded':
      return { text: t('acpAdded', { identifier: state.identifier }) };
    case 'acpLinked':
      return { text: withReferences(t('acpLinked', { label: state.label }), citerNames(state.references ?? [], t), t) };
    case 'acpRemoved':
      return { text: withReferences(t(state.withArgument ? 'acpRemovedWithArgument' : 'acpRemoved', { label: state.label }), citerNames(state.references ?? [], t), t) };
    case 'lineRemoved': {
      const said = [
        state.acps.length > 0
          ? t('lineRemovedWithAcps', { from: state.from, to: state.to, acps: state.acps.join(t('listSeparator')) })
          : t('lineRemoved', { from: state.from, to: state.to }),
      ];
      // The ball on it went with it, and its label (W37, W55).
      if (state.ball) said.push(...ballGone(state.ball, state.to, t));
      return { text: withReferences(said.join(t('sentenceJoin')), citerNames(state.references ?? [], t), t) };
    }
    case 'challenged':
      return { text: t(state.added === 'solution' ? 'counterEvidenceAdded' : 'counterGoalAdded', { identifier: state.identifier }) };
    case 'textChanged':
      return { text: t('textChanged', { field: t(TEXT_FIELDS[state.field]) }) };
    case 'patternTextChanged':
      return { text: t('textChanged', { field: t(PATTERN_TOPICS[state.topic].label) }) };
    case 'packageDescriptionChanged':
      return { text: t('textChanged', { field: t('propertyStatement') }) };
    case 'furtherDescription':
      return {
        text: t(state.action === 'changed' ? 'furtherDescriptionChanged' : 'furtherDescriptionRemoved', { n: state.place }),
      };
    case 'statementLanguage': {
      // Each language named in the interface's (#1307); a text in none said so.
      const named = (tag: string | null) => (tag ? languageName(tag, language) : '');
      const from = named(state.from);
      const to = named(state.to);
      const said = [
        state.action === 'remove'
          ? state.from
            ? t('statementRemoved', { language: from })
            : t('statementRemovedNone')
          : state.action === 'swap'
            ? t('statementSwapped', { from, to })
            : state.action === 'replace'
              ? t(state.from ? 'statementReplacedStatus' : 'statementReplacedStatusNone', { from, to })
              : t(state.from ? 'statementMoved' : 'statementMovedNone', { from, to }),
      ];
      // What the diagram shows changed with it (LG5).
      if (state.shownNow !== undefined) said.push(state.shownNow ? t('statementShownNow', { language: named(state.shownNow) }) : t('statementShownNone'));
      return { text: said.join(t('sentenceJoin')) };
    }
    case 'labelMarked':
      return {
        text: [t('textChanged', { field: t('propertyMultiplicityLabel') }), t('markedUninstantiated', { identifier: state.identifier })].join(t('sentenceJoin')),
      };
    case 'removed': {
      const said = [
        state.more === 0
          ? t('removed', { kind: kindName(state.removed, t), identifier: state.identifier })
          : t('removedWithMore', { kind: kindName(state.removed, t), identifier: state.identifier, count: state.more }),
      ];
      // What went with it besides the elements under it (R4): ACPs, its
      // citations in interfaces, and an interface left with nothing, whose
      // module shares everything again (MX16).
      if (state.acps.length > 0) said.push(t('removedWithAcps', { acps: state.acps.join(t('listSeparator')) }));
      if (state.publications.length > 0) said.push(t('removedFromInterface', { identifiers: state.publications.join(t('listSeparator')) }));
      for (const module of state.sharedAgain) said.push(t('moduleSharedAgain', { module }));
      // A line that lost it as a premise keeps its description (#929).
      if (state.described.length > 0) said.push(t('removedKeptDescription', { identifiers: state.described.join(t('listSeparator')) }));
      return { text: withReferences(said.join(t('sentenceJoin')), citerNames(state.references ?? [], t), t) };
    }
    case 'moved': {
      const said = [
        state.to === null
          ? t('movedToTop', { kind: kindName(state.moved, t), identifier: state.identifier })
          : t('moved', { kind: kindName(state.moved, t), identifier: state.identifier, to: state.to }),
      ];
      // To the top level, its line went, and the ball on it (W21, W55).
      if (state.ball) said.push(...ballGone(state.ball, state.identifier, t));
      // A line that gained or lost it as a premise keeps its description (#937).
      if (state.described.length > 0) said.push(t('premisesKeptDescription', { identifiers: state.described.join(t('listSeparator')) }));
      return { text: said.join(t('sentenceJoin')) };
    }
    case 'movedToModule':
      return {
        text:
          state.more > 0
            ? t('movedToModuleWithMore', { kind: kindName(state.moved, t), identifier: state.identifier, count: state.more, module: state.module })
            : t('movedToModule', { kind: kindName(state.moved, t), identifier: state.identifier, module: state.module }),
      };
    case 'connected': {
      const said = [t(state.first ? 'connectedFirst' : 'connected', { kind: kindName(state.connected, t), identifier: state.identifier, to: state.to })];
      if (state.described.length > 0) said.push(t('premisesKeptDescription', { identifiers: state.described.join(t('listSeparator')) }));
      return { text: said.join(t('sentenceJoin')) };
    }
    case 'challengeMoved':
      return { text: t('challengeMoved', { identifier: state.identifier, to: state.to }) };
    case 'undevelopedSet':
      return {
        text: t(state.undeveloped ? (state.wasContract ? 'markedUndevelopedReplaced' : 'markedUndeveloped') : 'clearedUndeveloped', {
          identifier: state.identifier,
        }),
      };
    case 'contractSet':
      return {
        text: t(
          state.supportedByContract ? (state.wasUndeveloped ? 'markedSupportedByContractReplaced' : 'markedSupportedByContract') : 'clearedSupportedByContract',
          { identifier: state.identifier },
        ),
      };
    case 'secondLanguage':
      return { text: state.language === null ? t('secondLanguageEnglishOnly') : t('secondLanguageChosen', { language: languageName(state.language, language) }) };
    case 'untaggedTagged':
      return { text: t('untaggedTagged', { count: state.count, language: languageName(state.language, language) }) };
    case 'declarationCleared':
      return { text: t('declarationCleared', { line: heldLineName(state, t), declaration: declarationWords(state.declaration, t) }) };
    case 'defeatSet':
      if (state.line)
        return { text: t(state.defeated ? 'markedLineDefeated' : 'clearedLineDefeat', { from: state.line.from, to: state.line.to }) };
      return { text: t(state.defeated ? 'markedDefeated' : 'clearedDefeat', { identifier: state.identifier }) };
    case 'uninstantiatedSet':
      return { text: t(state.uninstantiated ? 'markedUninstantiated' : 'clearedUninstantiated', { identifier: state.identifier }) };
    case 'awayTextCleared':
      return { text: t('awayTextCleared', { identifier: state.identifier }) };
    case 'publicSet':
      if (state.promotion) return { text: promotionText(state.identifier, state.isPublic, state.promotion, t) };
      if (state.module !== undefined && state.isPublic && state.cited)
        return { text: withReferences(t('madePublicNarrowedCited', { identifier: state.identifier, module: state.module, names: state.cited }), state.references, t) };
      if (state.module !== undefined)
        return {
          text: withReferences(
            t(state.isPublic ? 'madePublicNarrowed' : 'clearedPublicShared', { identifier: state.identifier, module: state.module }),
            state.isPublic ? state.references : undefined,
            t,
          ),
        };
      return { text: t(state.isPublic ? 'madePublic' : 'clearedPublic', { identifier: state.identifier }) };
    case 'multiplicitySet': {
      // What the ball did, then what came with it: the mark (PT6), the label gone.
      const named = state.choice === null ? state.identifier : t('choiceName', { identifier: state.choice });
      const said = [t(state.multiplicity === null ? 'multiplicityCleared' : state.multiplicity === 'many' ? 'multiplicitySetMany' : 'multiplicitySetOptional', { identifier: named })];
      if (state.marked) said.push(t('markedUninstantiated', { identifier: state.identifier }));
      if (state.unlabelled) said.push(t('multiplicityLabelRemoved'));
      // W91: a choice's mark, which nothing else needed, went with its ball.
      if (state.unmarked) said.push(t('clearedUninstantiated', { identifier: named }));
      return { text: said.join(t('sentenceJoin')) };
    }
    case 'choiceAdded':
      return { text: t('choiceAdded', { goal: state.goal }) };
    case 'choiceRemoved':
      return { text: t('choiceRemoved') };
    case 'strategyFolded':
      return { text: t('strategyFolded', { strategy: state.strategy, goal: state.goal }) };
    // A name quoted from the case, in its language (#1190).
    case 'termAdded':
      return nameWords(t, state.newGlossary ? 'termAddedNewGlossary' : 'termAdded', state.name, state.language);
    case 'termRemoved':
      return nameWords(t, 'termRemoved', state.name, state.language);
    case 'parameterDeclared':
      return { text: t('parameterDeclared', { token: state.token }) };
    case 'parameterRemoved':
      return { text: t('parameterRemoved', { token: state.token }) };
    case 'patternUsed':
      return nameWords(t, 'usePatternUsed', state.name, state.language);
    case 'glossaryAdded':
      return nameWords(t, 'glossaryAdded', state.name, state.language);
    case 'glossaryRenamed':
      return nameWords(t, 'glossaryRenamed', state.name, state.language);
    case 'categoryAdded':
      return nameWords(t, 'categoryAdded', state.name, state.language);
    case 'categoryRemoved':
      return nameWords(t, 'categoryRemoved', state.name, state.language);
    case 'glossaryChanged':
      return { text: t('glossaryChanged') };
    // Shared with other evidence (EV8): the change is theirs too, and said so.
    case 'locationChanged':
      return { text: state.shared ? t('locationChangedFor', { identifiers: nameList(language, state.shared) }) : t('locationChanged') };
    case 'artifactChanged':
      if (state.shared) return { text: t(ARTIFACT_CHANGED[state.field].shared, { identifiers: nameList(language, state.shared) }) };
      return { text: t(ARTIFACT_CHANGED[state.field].one) };
    // Cited (W101, #1380): with the others citing it, whom an edit of it changes too (EV8).
    case 'evidenceCited': {
      const key: MessageKey = state.resource
        ? state.shared.length > 0
          ? 'evidenceCitedResourceShared'
          : 'evidenceCitedResource'
        : state.shared.length > 0
          ? 'evidenceCitedArtifactShared'
          : 'evidenceCitedArtifact';
      return {
        text: t(key, { identifier: state.identifier, name: slot(0), identifiers: nameList(language, [...state.shared]) }),
        quoted: [{ text: state.name, language: state.language }],
      };
    }
    // No longer cited (W104, #1380): by whom it still is, or by no Solution, whose problem then follows.
    case 'evidenceUncited': {
      const still = state.still.length > 0;
      const key: MessageKey = state.resource
        ? still
          ? 'evidenceUncitedResourceStill'
          : 'evidenceUncitedResource'
        : still
          ? 'evidenceUncitedArtifactStill'
          : 'evidenceUncitedArtifact';
      return {
        text: t(key, { identifier: state.identifier, name: slot(0), identifiers: nameList(language, [...state.still]) }),
        quoted: [{ text: state.name, language: state.language }],
      };
    }
    // What a report covers (W106, #1489): the report and the thing covered, each in its language.
    case 'coversChanged': {
      const key: MessageKey = state.change === 'added' ? 'coversAdded' : state.change === 'version' ? 'coversVersionChanged' : 'coversStopped';
      return {
        text: t(key, { report: slot(0), name: slot(1), version: state.version }),
        quoted: [
          { text: state.report, language: state.reportLanguage },
          { text: state.name, language: state.language },
        ],
      };
    }
    case 'resourceRemoved':
      return state.name === null ? { text: t('resourceRemovedUnnamed') } : nameWords(t, 'resourceRemoved', state.name, state.language);
    case 'artifactRemoved':
      return state.name === null ? { text: t('artifactRemovedUnnamed') } : nameWords(t, 'artifactRemoved', state.name, state.language);
    case 'moduleAdded':
      return { text: t('moduleAdded', { name: state.name }) };
    case 'moduleAddedInside':
      return { text: t('moduleAddedInside', { name: state.name, inside: state.inside }) };
    case 'contractModuleAdded':
      return { text: t('contractModuleAdded', { name: state.name, modules: state.modules.join(t('listSeparator')) }) };
    case 'moduleRenamed':
      return { text: t(state.contract ? 'contractModuleRenamed' : 'moduleRenamed', { name: state.name }) };
    case 'moduleRemoved':
      return { text: t(state.contract ? 'contractModuleRemoved' : 'moduleRemoved', { name: state.name }) };
    case 'caseRenamed':
      // Its name shown is what it was when its language alone changed (LG6).
      if (state.retagged && state.language) return { text: t('caseNameLanguage', { language: languageName(state.language, language) }) };
      return nameWords(t, 'caseRenamed', state.name, state.language);
    case 'patternRemoved':
      return nameWords(t, 'patternRemoved', state.name, state.language);
    case 'renumbered':
      return { text: t('renumbered', { identifiers: state.identifiers.join(t('listSeparator')) }) };
    case 'repaired': {
      const said = [t('repaired', { kind: state.repaired ? kindName(state.repaired, t) : '', identifier: state.identifier }).trim()];
      // The line it leaves keeps its description (#944).
      if (state.described.length > 0) said.push(t('premisesKeptDescription', { identifiers: state.described.join(t('listSeparator')) }));
      return { text: said.join(t('sentenceJoin')) };
    }
    case 'undone':
    case 'redone': {
      if (!state.what) return { text: t(state.kind) };
      // What was said as the edit was made, its quoted texts in their languages.
      const { text, quoted } = statusWords(state.what, t, language);
      return { text: t(state.kind === 'undone' ? 'undoneWhat' : 'redoneWhat', { what: text }), quoted };
    }
    case 'problemFilter': {
      const [code, ...more] = [...state.hid, ...state.shown];
      const what =
        code === undefined || more.length > 0
          ? t('problemKindsWereShown')
          : t(state.hid.length > 0 ? 'problemKindWasHidden' : 'problemKindWasShown', { kind: problemKind(code, language), code });
      return { text: t(state.redone ? 'redoneWhat' : 'undoneWhat', { what }) };
    }
    case 'editRefused': {
      // A proposal's refusal is the review's (AF-REVIEW-012 to 018).
      // #940: refused for what a line holds, the line and its declaration by name.
      // A restore's refusal is the recovery copy's (AF-RECOVER-*).
      const reason = state.code.startsWith('AF-REVIEW-')
        ? reviewRefusal(state.code, [], t)
        : state.code.startsWith('AF-RECOVER-')
          ? recoveryReason(state.code, t)
          : state.held
          ? heldText(state.held.line, state.held.change, t)
          : refusalText(state.code, state.about, t, state.citedBy && citerNames(state.citedBy, t));
      return { text: t('editRefused', { reason }), tone: 'error' };
    }
    case 'saved':
      // SF8: a save to another folder says which references it rewrote;
      // SG5 of the agent save plan: then how the review's report fared.
      return savedWords(state, t, (code) => reportReason(code, [], t));
    case 'imported':
      return { text: t(state.downloaded ? 'importedDownloaded' : 'imported', { source: state.source, name: state.name }) };
    case 'saveRefused':
      return { text: t('saveRefused', { reason: saveReason(state.code, state.document, t) }), tone: 'error' };
    case 'reviewSaved':
      return {
        text: state.markdown
          ? t(state.downloaded ? 'reviewExportDownloaded' : 'reviewExported', { name: state.name })
          : t(state.downloaded ? 'reviewDownloaded' : 'reviewSaved', { name: state.name }),
      };
    case 'findingsExported':
      return { text: t(state.downloaded ? 'reviewExportDownloaded' : 'findingsExported', { name: state.name }) };
    case 'cseExported':
      return { text: t(state.downloaded ? 'reviewExportDownloaded' : 'cseExported', { name: state.name }) };
    case 'cseExportRefused':
      return { text: t('cseNotWritten', { reason: reportReason(state.code, [], t) }), tone: 'error' };
    case 'findingsExportRefused':
      return { text: t('findingsNotWritten', { reason: reportReason(state.code, [], t) }), tone: 'error' };
    case 'reviewSaveRefused':
      return { text: t('reviewNotSaved', { reason: reportReason(state.code, [], t) }), tone: 'error' };
    case 'svgExported':
      // The interactive page says what it is and holds (X10, X11 of the UI text plan); the kit, where to read how it goes on a site (X5).
      if (state.as === 'page') return { text: t(state.downloaded ? 'pageExportDownloaded' : 'pageExported', { name: state.name }) };
      if (state.as === 'kit') return { text: t(state.downloaded ? 'kitExportDownloaded' : 'kitExported', { name: state.name }) };
      return { text: t(state.downloaded ? 'svgExportDownloaded' : 'svgExported', { name: state.name }) };
    case 'svgExportRefused': {
      return { text: t('svgNotExported', { reason: isExportRefusal(state.code) ? t(state.code) : state.code }), tone: 'error' };
    }
    case 'reviewOpened': {
      // Each count with its noun, which agrees with it (#780).
      const held = {
        findings: t('countFindings', { count: state.findings }),
        marks: t('countChecksFoundNothing', { count: state.marks }),
        proposals: t('countProposals', { count: state.proposals }),
      };
      return {
        text:
          state.stale + state.orphaned === 0
            ? t('reviewOpened', held)
            : t('reviewOpenedChanged', { ...held, stale: state.stale, orphaned: state.orphaned }),
      };
    }
    case 'reviewOpenRefused':
      return { text: t('reviewNotOpened', { reason: reportReason(state.code, state.arguments, t) }), tone: 'error' };
    case 'changesOpened':
      return { text: t('changesOpened', { name: state.name, again: t('changesReports', { count: state.again }), unknown: unknownWords(state.unknown, t) }) };
    case 'changesRefused':
      return { text: t('changesNotOpened', { reason: changesReason(state.code, state.arguments, t) }), tone: 'error' };
    case 'changesClosed':
      return { text: t('changesClosed') };
    case 'restored':
      return withUnread({ text: t('restored') }, state.unread, t);
    case 'findingsRestored':
      return { text: t('findingsRestored') };
    case 'proposalShown': {
      const shown = t('proposalShownStatus', { id: state.id });
      // Accept, or Reject, and open next (RT9): both are said, as one status.
      return { text: state.decided ? [statusWords(state.decided, t, language).text, shown].join(t('sentenceJoin')) : shown };
    }
    case 'proposalClosed':
      return { text: t('proposalClosedStatus', { id: state.id }) };
    case 'proposalAccepted': {
      // What the public marks it set changed in modules' sharing, as a mark
      // made from the menu says it (MX16, #753).
      const accepted = [t('proposalAcceptedStatus', { id: state.ids.join(t('listSeparator')) }), ...(state.modules ?? []).map((each) => sharingText(each, t)), ...(state.sharingUnread ? [t('proposalSharingUnread')] : [])].join(t('sentenceJoin'));
      // Saved on accept (SG9 of the agent save plan): the accept was made
      // whatever the save says, and a save refused says why, as an error.
      return state.saved ? acceptedSavedWords(accepted, state.saved, t, (code) => reportReason(code, [], t)) : { text: accepted };
    }
    case 'proposalReopened':
      return { text: t(state.ids.length > 1 ? 'proposalsReopenedStatus' : 'proposalReopenedStatus', { id: state.ids.join(t('listSeparator')) }) };
    case 'proposalRejected':
      return {
        text: [
          t('proposalRejectedStatus', { id: state.ids.join(t('listSeparator')) }),
          ...(state.refused ?? []).map(({ id, code }) => t('proposalNotRejected', { id, reason: reviewRefusal(code, [id], t) })),
        ].join(t('sentenceJoin')),
        tone: state.refused ? 'error' : undefined,
      };
    case 'proposalRemoved':
      return { text: t('proposalRemovedStatus', { id: state.id }) };
    case 'proposalRemade':
      return { text: t('proposalRemadeStatus', { id: state.id }) };
    case 'markSet':
      return { text: state.notJudged > 0 ? t('markSetRestStatus', { node: state.node, pass: state.pass, count: state.notJudged }) : t('markSetStatus', { node: state.node, pass: state.pass }) };
    case 'changeDecided':
      return { text: t('changesDecidedStatus', { name: state.name ?? t('changesNoName'), decision: t(state.verdict === null ? 'changesUndecided' : VERDICTS[state.verdict]) }) };
    case 'suggestionDismissed':
      return { text: t('changesDismissedStatus', { name: state.name ?? t('changesNoName') }) };
    case 'assessmentRemoved':
      return { text: t('assessmentRemovedStatus', { node: state.node, guideline: state.guideline }) };
    case 'markRemoved':
      return { text: t('markRemovedStatus', { node: state.node, pass: state.pass }) };
    case 'markTaken':
      return { text: t('markTakenStatus', { node: state.node, pass: state.pass }) };
    case 'challengeMarkTaken':
      return { text: t('challengeMarkTakenStatus', { node: state.node }) };
    case 'linkedRead':
      return { text: t('linkedReadDone', { name: state.document }) };
    case 'linkedNotRead':
      return { text: t('linkedNotRead', { name: state.document, reason: linkedReason(state, t) }), tone: 'error' };
    case 'linkedWrongName':
      return { text: t('linkedWrongName', { name: linkedFileName(state.document), chosen: state.chosen }), tone: 'error' };
    case 'agentSaved':
      if (state.case !== null && state.review !== null) return { text: t('agentSavedBoth', { client: state.client, case: state.case }) };
      if (state.case !== null) return { text: t('agentSavedCase', { client: state.client, case: state.case }) };
      return { text: t('agentSavedReview', { client: state.client, review: state.review ?? '' }) };
    case 'agentFiled':
      return {
        text:
          state.what === 'mark' || state.what === 'assessment'
            ? t('agentChecked', { client: state.client, node: state.node })
            : state.what === 'challenged'
            ? t('agentChallenged', { client: state.client, node: state.node })
            : state.what === 'proposal'
              ? t('agentFiledProposal', { client: state.client, id: state.id })
              : state.what === 'suggestion'
              ? t('agentSuggestedDecision', { client: state.client, id: state.id })
              : state.what === 'citation'
                ? t('agentCitedFinding', { client: state.client, id: state.id, node: state.node })
                : state.what === 'noLongerApplies'
                  ? t('agentNoLongerApplies', { client: state.client, id: state.id, node: state.node })
                : state.what === 'amended'
                  ? t('agentAmendedFinding', { client: state.client, id: state.id })
                  : state.what === 'withdrawn'
                    ? t('agentWithdrewFinding', { client: state.client, id: state.id })
                    : t('agentFiledFinding', { client: state.client, id: state.id, node: state.node }),
      };
    case 'reviewAsked':
      return { text: t('reviewAskedStatus', { id: state.id }) };
    case 'challengeAsked':
      return { text: t('challengeAskedStatus', { id: state.id }) };
    case 'challengeRecorded':
      return { text: t(state.refuted ? 'challengeRefutedRecordedStatus' : 'challengeRecordedStatus', { id: state.finding, identifier: state.identifier, counteredBy: state.counteredBy ?? '' }) };
    case 'pairingCopied':
      return state.copied ? { text: t('agentsPairingCopied') } : { text: t('packetCopyFailed'), tone: 'error' };
    case 'setupCopied':
      return state.copied ? { text: t('agentsSetupCopied', { client: state.client }) } : { text: t('packetCopyFailed'), tone: 'error' };
    case 'addressOpening':
      return { text: t(state.inBrowser ? 'addressOpeningBrowser' : 'addressOpeningTab', { address: state.address }) };
    case 'addressFailed':
      // The shell's codes (af_desktop::address): no opener, an address the
      // case does not hold, or one that is not a web address that opens.
      return {
        text: t(state.code === 'address-unopened' ? 'addressUnopened' : state.code === 'address-not-held' ? 'addressNotHeld' : 'addressRefused', { address: state.address }),
        tone: 'error',
      };
    case 'agentFileOpened':
      if (state.which === 'bundle') return state.opened ? { text: t('agentsBundleOpened') } : { text: t('agentsBundleNotOpened'), tone: 'error' };
      if (state.which === 'vscode' || state.which === 'cursor') {
        // The desktop's shell opened the client's install link, or could not.
        const client = state.which === 'vscode' ? 'VS Code' : 'Cursor';
        return state.opened ? { text: t('agentsInstallOpened', { client }) } : { text: t('agentsInstallNotOpened', { client }), tone: 'error' };
      }
      return state.opened ? { text: t('agentsPluginShown') } : { text: t('agentsPluginNotShown'), tone: 'error' };
    case 'agentInstallAsked':
      return { text: t('agentsInstallAsked', { client: state.which === 'vscode' ? 'VS Code' : 'Cursor' }) };
    case 'requestCopied':
      return state.copied ? { text: t('reviewRequestCopied') } : { text: t('packetCopyFailed'), tone: 'error' };
    case 'unappliedGone':
      return { text: t('unappliedGone'), tone: 'error' };
    case 'unappliedNotShown':
      return { text: t('unappliedNotShown'), tone: 'error' };
    case 'agentsTurnedOn':
      return { text: t('agentsTurnedOn') };
    case 'agentFindingsCapNotSet':
      return { text: t('agentsFindingsCapNotSet'), tone: 'error' };
    case 'agentsKeptOff':
      return { text: t('agentsOffWithoutCap'), tone: 'error' };
    case 'agentAlwaysStopped':
      return state.stopped
        ? { text: t('agentsAlwaysStopped', { client: state.client }) }
        : { text: t('agentsAlwaysNotStopped', { client: state.client }), tone: 'error' };
    case 'findingConfirmed':
      return { text: t('findingStillApplies', { id: state.id }) };
    case 'findingResolved':
      if (state.together) return { text: t('findingsNoLongerStatus', { count: state.together, left: state.left ?? 0 }) };
      return { text: state.left === undefined ? t('findingResolvedStatus', { id: state.id }) : t('findingNoLongerStatus', { id: state.id, count: state.left }) };
    case 'notTakenBack':
      return { text: state.id === null ? t('notMadeStatus') : t('notTakenBackStatus', { id: state.id }), tone: 'error' };
    case 'notUndone':
      return { text: t(state.crossed ? 'notUndoneCrossedStatus' : 'notUndoneStatus'), tone: 'error' };
    case 'notRedone':
      return { text: t('notRedoneStatus'), tone: 'error' };
    case 'savedAsAccepted':
      return { text: t('savedAsAcceptedStatus', { id: state.id }), tone: 'warning' };
    case 'patternNotOpened':
      return { text: t('patternNotOpenedStatus', { id: state.id }), tone: 'error' };
    case 'notAccepted':
      return { text: t('notAcceptedStatus', { id: state.ids.join(t('listSeparator')), changed: state.changed }), tone: 'error' };
    case 'findingTakenBack':
      return { text: state.together ? t('findingsTakenBackStatus', { count: state.together }) : t('findingTakenBackStatus', { id: state.id }) };
    case 'findingRemoved':
      return { text: t('findingRemovedStatus', { id: state.id }) };
    case 'proposalWhySaved':
      return { text: t(state.cleared ? 'proposalWhyClearedStatus' : 'proposalWhySavedStatus', { id: state.id }) };
    case 'reviewCancelled':
      return { text: t(state.challenge ? 'challengeCancelledStatus' : 'reviewCancelledStatus', { id: state.id, count: state.findings }) };
    case 'reviewRequestRefused':
      return { text: state.text, tone: 'error' };
    case 'recoveryDiscarded':
      return withUnread({ text: t('recoveryDiscarded') }, state.unread, t);
    case 'recoveryNotDiscarded':
      return withUnread({ text: t('recoveryNotDiscarded'), tone: 'error' }, state.unread, t);
    case 'unreadCopyKept':
      return withUnread({ text: t('unreadCopyKept') }, state.unread, t);
    case 'reportDiscarded':
      return withUnread({ text: t('reportDiscarded') }, state.unread, t);
    case 'reportNotDiscarded':
      return { text: t('reportNotDiscarded'), tone: 'error' };
    case 'recoverySetAside':
      return { text: unreadableSaid(state.codes, t) ?? '', tone: 'error' };
    case 'recoveryNotKept':
      return { text: t('recoveryNotKept', { reason: recoveryReason(state.code, t) }), tone: 'error' };
    case 'recoveryNotRemoved':
      return { text: t('recoveryNotRemoved', { name: state.name }), tone: 'error' };
    case 'recoveryEarlierSetAside':
      return { text: t(state.inBrowser ? 'recoveryEarlierSetAsideInBrowser' : 'recoveryEarlierSetAside') };
    case 'result': {
      const result = state.result;
      // The counts come with the problem list, after the diagram (RS7).
      if (result.result === 'opened') return { text: t('opened', { nodes: t('countNodes', { count: result.nodes }), edges: t('countEdges', { count: result.edges }) }) };
      // A new case not made had no file to open: its words say so alone.
      if (result.code === 'AF-NEW-001') return { text: wordRefusal(result, language), tone: 'error' };
      return { text: t('notOpened', { reason: wordRefusal(result, language) }), tone: 'error' };
    }
  }
}
