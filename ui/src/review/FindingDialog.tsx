// Filing a review finding (FI8 of "Review findings" in ARCHITECTURE.md): the
// node named at the top, the guidelines of its profile to choose one from
// (D1 of the SCCG 0.12 plan: a finding cites one guideline), grouped by pass
// where the profile has passes and filtered by typing, the problem and the
// repair. The guideline chosen offers its published repair statements to
// copy; the repair is the reviewer's, never applied (SCCG). The picker is
// named by its profile (DF1 of docs/roadmap/ui-text.md). A finding saved
// citing several, from before SCCG 0.12, says so, and is saved only once one
// is chosen (D2). A finding filed may say its kind of doubt, which makes it
// a challenge (CR4 of the challenge round); an edit keeps it.

import { useEffect, useId, useMemo, useRef, useState, type ReactNode } from 'react';
import { DOUBTS } from './challenges';
import type { Doubt, FindingShown, Guideline, GuidelineProfile, Guidelines } from '../core/Core';
import { Button, Dialog, Field, HelpTip, RadioList, Select } from '../design';
import type { MessageKey } from '../i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** What the dialog is opened for: a node, and what is chosen already. */
export interface Filing {
  /** The node's SACM id. */
  node: string;
  /** The node as the interface names it, such as "Goal G3". */
  name: string;
  /** The profile its role chooses. */
  profile: string;
  /**
   * Guidelines chosen already: a candidate's, the one a guideline's page was
   * on, or the finding's. Several only for a finding saved before SCCG 0.12
   * (D2): none of them is then chosen.
   */
  guidelines: string[];
  /** The problem, when a candidate's words start it, or the finding's. */
  problem: string;
  /** The repair, when a finding is edited. */
  repair?: string;
  /** The id of the finding edited; none when one is filed. */
  edit?: string;
  /** What the finding edited said when the edit began, or when it was last refused as changed (#1800). */
  shown?: FindingShown;
}

/** A kind of doubt's name (CR4), as the dialog offers it. */
export const DOUBT_LABELS: Record<Doubt, MessageKey> = {
  rebutting: 'doubtRebutting',
  undercutting: 'doubtUndercutting',
  undermining: 'doubtUndermining',
};

/** The guideline a challenge applies, cited when a kind of doubt is chosen with none (CR4). */
const CHALLENGE_GUIDELINE = 'SU.1';

/** Why a finding was not filed: the core's code, and its words (FI3). */
export interface FindingRefusal {
  code: string;
  text: string;
}

/** The refusal of a decision on a finding that is not as it was shown (#1800). */
export const FINDING_CHANGED = 'AF-REVIEW-076';

/** The refusal about the problem's text, none written (#991): said at the Problem field. */
const NO_PROBLEM = 'AF-REVIEW-008';

/** The refusal codes' words (FI3): what the core named, in the dialog. */
export function reviewRefusal(code: string, args: readonly string[], t: T): string {
  switch (code) {
    case 'AF-REVIEW-001':
      return t('reviewRefusedNode');
    case 'AF-REVIEW-002':
      return t('reviewRefusedProfile');
    case 'AF-REVIEW-003':
      return t('reviewRefusedUnknown', { id: args[0] ?? '' });
    case 'AF-REVIEW-004':
      return t('reviewRefusedRetired', { id: args[0] ?? '', replacements: args.slice(1).join(t('listSeparator')) });
    case 'AF-REVIEW-005':
      return t('reviewRefusedNotInProfile', { id: args[0] ?? '' });
    case 'AF-REVIEW-006':
      return t('reviewRefusedPasses');
    case 'AF-REVIEW-007':
      return t('reviewRefusedNoGuideline');
    case 'AF-REVIEW-008':
      return t('reviewRefusedNoProblem');
    case 'AF-REVIEW-009':
      return t('reviewRefusedFinding');
    case 'AF-REVIEW-060':
      return t('reviewRefusedSeveral');
    case 'AF-REVIEW-012':
      return t('reviewRefusedProposal');
    case 'AF-REVIEW-013':
      return t('reviewRefusedStale');
    case 'AF-REVIEW-014':
      return t('reviewRefusedNotMade');
    // Make again alone is refused with it, for a description named by its place (#1750).
    case 'AF-REVIEW-031':
      return t('reviewRefusedDescription', { place: args[1] ?? '' });
    // So is it for a file it cites that has no name from the folder saved to (#1823).
    case 'AF-REVIEW-077':
      return t('reviewRefusedUnnamed', { id: args[0] ?? '', file: args[1] ?? '' });
    case 'AF-REVIEW-078':
      return t('reviewRefusedFiledAsAnother', { id: args[0] ?? '' });
    case 'AF-REVIEW-079':
      return t('reviewRefusedNotToConfirm', { id: args[0] ?? '' });
    case 'AF-REVIEW-081':
      return t('reviewRefusedConfirmed', { id: args[0] ?? '' });
    case 'AF-REVIEW-080':
      return t('reviewResolveNoteNeeded');
    case 'AF-REVIEW-015':
      return t('reviewRefusedDecided');
    case 'AF-REVIEW-016':
      return t('reviewRefusedOpen');
    case 'AF-REVIEW-017':
      return t('reviewRefusedEmpty');
    case 'AF-REVIEW-018':
      return t('reviewRefusedProposing');
    case 'AF-REVIEW-011':
      return t('reviewNotAnswered');
    case 'AF-REVIEW-022':
      return t('reviewRefusedPassFindings', { id: args[0] ?? '' });
    case 'AF-REVIEW-023':
      return t('reviewRefusedMark');
    case 'AF-REVIEW-027':
      return t('reviewRefusedPassUnknown');
    case 'AF-REVIEW-033':
      return args.length >= 2 ? t('reviewRefusedAfter', { id: args[0], after: args[1] }) : t('reviewRefusedAfterUnnamed');
    case 'AF-REVIEW-035':
    case 'AF-REVIEW-036':
      return t('reviewRefusedRequest', { id: args[0] ?? '' });
    case 'AF-REVIEW-037':
      return t('reviewRefusedRequestEmpty');
    case 'AF-REVIEW-041':
      return t('reviewRefusedPattern');
    case 'AF-REVIEW-043':
      return t('reviewRefusedWhyAgents');
    case 'AF-REVIEW-046':
      return t('reviewRefusedRefutedNote');
    case 'AF-REVIEW-047':
      return t('reviewRefusedNotChallengeable', { node: args[1] ?? '' });
    case 'AF-REVIEW-049':
      return t('reviewRefusedChallengeOpen', { id: args[0] ?? '' });
    case 'AF-REVIEW-050':
      return t('reviewRefusedEnding', { id: args[0] ?? '' });
    case 'AF-REVIEW-051':
      return t('reviewRefusedRecorded', { id: args[0] ?? '', counterGoal: args[1] ?? '' });
    case 'AF-REVIEW-056':
      return t('reviewRefusedWithdrawn', { id: args[0] ?? '' });
    case FINDING_CHANGED:
      return t('reviewRefusedChanged', { id: args[0] ?? '' });
    case 'AF-REVIEW-061':
    case 'AF-REVIEW-063':
      return t('reviewRefusedNothingToDecide');
    case 'AF-REVIEW-067':
      return t('reviewRefusedNoSuggestion');
    case 'AF-REVIEW-064':
      return t('reviewRefusedDecidedOnOther');
    case 'AF-REVIEW-062':
      return t('changesReasonNeeded');
    default:
      return t('reviewRefusedUnavailable');
  }
}

/** What a finding still needs to be filed, the first in the form's order, as a message key; null when it can be. */
export function findingMissing(chosen: string | null, problem: string): MessageKey | null {
  if (chosen === null) return 'reviewRefusedNoGuideline';
  return problem.trim() === '' ? 'reviewRefusedNoProblem' : null;
}

/** The group of guidelines cited outside the profile, in an edit. */
const OUTSIDE = '\u0000outside';

/** The groups the picker shows: the profile's passes, or the profile as one. */
function groups(profile: GuidelineProfile): { id: string | null; name: string | null; ids: string[] }[] {
  return profile.passes.length > 0
    ? profile.passes.map((pass) => ({ id: pass.id, name: pass.displayName, ids: pass.guidelineIds }))
    : [{ id: null, name: null, ids: profile.guidelineIds }];
}

/** Whether `guideline` is found by `query`: its id, title or short rule. */
function matches(guideline: Guideline, query: string): boolean {
  const words = query.trim().toLowerCase();
  if (words === '') return true;
  return [guideline.id, guideline.title, guideline.shortRule].some((text) => text.toLowerCase().includes(words));
}

/** How long after the last key a search that finds nothing is said: a word is typed first. */
const SAID_AFTER = 1000;

/**
 * Says to a screen reader that the search found nothing, which the list only
 * draws (#1460). It goes when DATUM's list says so itself (lasrod/datum-ui#347),
 * or it is said twice.
 */
function SearchStatus({ text }: { text: string | null }) {
  const [said, setSaid] = useState<string | null>(null);
  useEffect(() => {
    const timer = setTimeout(() => setSaid(text), text === null ? 0 : SAID_AFTER);
    return () => clearTimeout(timer);
  }, [text]);
  return (
    <span role="status" className="af-visually-hidden" data-testid="finding-search-status">
      {text === null ? null : said}
    </span>
  );
}

export function FindingDialog({
  filing,
  catalogue,
  t,
  recorded = null,
  onCancel,
  onFile,
}: {
  /** What is filed on; null while the dialog is closed. */
  filing: Filing | null;
  catalogue: Guidelines;
  t: T;
  /** Who a finding filed is recorded as, and a way to change it (RT10); an edit keeps who filed it. */
  recorded?: ReactNode;
  onCancel: () => void;
  /** Files it, citing the one guideline chosen, a challenge with its kind of doubt; answers why it was not filed, or null. */
  onFile: (guidelines: string[], problem: string, repair: string, doubt: Doubt | null) => Promise<FindingRefusal | null>;
}) {
  const open = filing !== null;
  // Started from the filing: the caller gives each filing a key of its own,
  // so a new one is a new form. Of several, saved before SCCG 0.12, none is
  // chosen for the user (D2): which one the finding is about is theirs to say.
  const given = filing?.guidelines ?? [];
  const [chosen, setChosen] = useState<string | null>(given.length === 1 ? (given[0] ?? null) : null);
  // SU.1 chosen by giving a kind of doubt, not by the user, since.
  const [cited, setCited] = useState(false);
  const [query, setQuery] = useState('');
  const [problem, setProblem] = useState(filing?.problem ?? '');
  const [repair, setRepair] = useState(filing?.repair ?? '');
  const [doubt, setDoubt] = useState<Doubt | null>(null);
  const [refusal, setRefusal] = useState<FindingRefusal | null>(null);
  const problemField = useRef<HTMLTextAreaElement>(null);
  const [busy, setBusy] = useState(false);
  // Which answer the refusal is of: the same one again is a new alert, so it is said again.
  const [answers, setAnswers] = useState(0);
  const problemId = useId();
  // The refusal about the problem is said where it is put right: the field
  // takes the focus once it has the refusal as its description (#991).
  useEffect(() => {
    if (refusal?.code === NO_PROBLEM) problemField.current?.focus();
  }, [refusal]);
  const earlierId = useId();
  const repairId = useId();
  const profile = useMemo(() => catalogue.profiles.find((each) => each.id === filing?.profile), [catalogue, filing]);
  const byId = useMemo(() => new Map(catalogue.guidelines.map((guideline) => [guideline.id, guideline])), [catalogue]);
  if (!filing || !profile) return null;
  // In an edit, guidelines it cites that the profile does not hold: a
  // retired one, or one of the node's profile before its kind changed.
  // Shown, so what it cites is seen until another is chosen.
  const outside = given.length > 1 ? [] : given.filter((id) => !profile.guidelineIds.includes(id));
  const all = outside.length > 0 ? [...groups(profile), { id: OUTSIDE, name: t('reviewOutsideProfile'), ids: outside }] : groups(profile);
  // A finding saved citing several, from before SCCG 0.12 (D2): those
  // outside the profile are named, not offered, as the core would refuse
  // them; one alone, saved, is kept as it is.
  const several = filing.edit && given.length > 1 ? given : null;
  const missing = findingMissing(chosen, problem);
  const file = () => {
    if (missing !== null || busy || chosen === null) return;
    setBusy(true);
    void onFile([chosen], problem, repair, filing.edit ? null : doubt).then((why) => {
      setBusy(false);
      setAnswers((n) => n + 1);
      setRefusal(why);
    });
  };
  const choose = (id: string) => {
    setRefusal(null);
    setCited(false);
    setChosen(id);
  };
  // One choice across the passes. A guideline the finding saved citing
  // several cites is tagged so, in its name.
  const choice = (id: string, title: string, rule?: string) => ({
    value: id,
    label: (
      <>
        <span lang="en">
          <span className="datum-mono">{id}</span> {title}
        </span>
        {several?.includes(id) && <span className="datum-meta af-finding-cited"> · {t('reviewCitedTag')}</span>}
      </>
    ),
    description: rule === undefined ? undefined : <span lang="en">{rule}</span>,
  });
  // The passes with what the search finds, the one chosen kept in sight; what is outside the profile always shown.
  const picks = all.map((group) =>
    group.id === OUTSIDE
      ? { id: OUTSIDE, legend: group.name, choices: group.ids.map((id) => choice(id, byId.get(id)?.title ?? catalogue.retired.find((each) => each.id === id)?.title ?? '')) }
      : {
          id: group.id ?? 'all',
          legend: group.name && <span lang="en">{group.name}</span>,
          choices: group.ids
            .map((id) => byId.get(id))
            .filter((guideline): guideline is Guideline => !!guideline && (matches(guideline, query) || chosen === guideline.id))
            .map((guideline) => choice(guideline.id, guideline.title, guideline.shortRule)),
        },
  );
  // Nothing found, said also where the one chosen, or one outside the profile, keeps the list from being empty.
  const found = profile.guidelineIds.some((id) => {
    const guideline = byId.get(id);
    return guideline !== undefined && matches(guideline, query);
  });
  const nothingFound = found ? null : t('reviewNoGuideline', { text: query.trim() });
  const listed = picks.some((group) => group.choices.length > 0);
  // The published repair statements of the one chosen, each once.
  const repairs = [...new Set(chosen === null ? [] : (byId.get(chosen)?.repairs.map((each) => each.statement) ?? []))];
  // The refusal about the problem's text is the Problem field's error, under
  // it and its description; any other stays below the form, the field not
  // marked invalid by it (#991).
  const problemRefusal = refusal?.code === NO_PROBLEM ? refusal.text : null;
  const otherRefusal = refusal !== null && problemRefusal === null ? refusal.text : null;
  return (
    <Dialog
      title={filing.edit ? t('reviewEditTitle', { id: filing.edit, node: filing.name }) : t('reviewFileTitle', { node: filing.name })}
      open={open}
      onOpenChange={(next) => {
        if (!next) onCancel();
      }}
      className="af-finding-dialog"
      actions={(close) => (
        <>
          <Button onClick={close}>{t('cancel')}</Button>
          <Button
            variant="primary"
            unavailable={missing !== null}
            reason={missing !== null ? t(missing) : undefined}
            loading={busy}
            onClick={file}
            data-testid="finding-file"
          >
            {t(filing.edit ? 'reviewSave' : 'reviewFile')}
          </Button>
        </>
      )}
    >
      <div className="af-finding-form" data-testid="finding-dialog">
        <Field
          label={t('reviewFindGuideline')}
          value={query}
          autoComplete="off"
          onChange={(event) => setQuery(event.target.value)}
          data-testid="finding-search"
        />
        <div>
          {several && (
            <p className="af-finding-earlier" data-testid="finding-earlier">
              <span id={earlierId}>{t('reviewSeveralEarlier', { ids: several.join(t('listSeparator')) })}</span>
              <HelpTip label={t('reviewSeveralEarlierAbout')} text={t('reviewSeveralEarlierTip')} data-testid="finding-earlier-tip" />
            </p>
          )}
          <div data-testid="finding-picker">
            <RadioList
              className="af-finding-picker"
              label={t('reviewGuidelinesOf', { profile: profile.displayName })}
              groups={picks}
              value={chosen}
              onChange={choose}
              emptyLabel={nothingFound}
              hint={listed ? nothingFound : undefined}
              aria-describedby={several ? earlierId : undefined}
            />
            <SearchStatus text={nothingFound} />
          </div>
        </div>
        {/* A kind of doubt makes it a challenge (CR4); what each means is behind the (?). */}
        {!filing.edit && (
          <div className="af-finding-doubt" data-testid="finding-doubt">
            <Select<Doubt | 'none'>
              label={t('reviewDoubt')}
              options={[{ value: 'none', label: t('doubtNone') }, ...DOUBTS.map((value) => ({ value, label: t(DOUBT_LABELS[value]) }))]}
              value={doubt ?? 'none'}
              onChange={(value) => {
                const next = value === 'none' ? null : value;
                setDoubt(next);
                setRefusal(null);
                // A challenge cites SU.1 where nothing else is chosen yet and the profile has it;
                // backed out of, untouched since, it is taken back.
                if (next && chosen === null && profile.guidelineIds.includes(CHALLENGE_GUIDELINE)) {
                  setChosen(CHALLENGE_GUIDELINE);
                  setCited(true);
                } else if (!next && cited) {
                  setChosen(null);
                  setCited(false);
                }
              }}
              className="af-finding-doubt-select"
            />
            <HelpTip label={t('reviewDoubtAbout')} text={t('reviewDoubtTip')} data-testid="finding-doubt-tip" />
          </div>
        )}
        <Field
          multiline
          id={problemId}
          ref={problemField}
          label={t('reviewProblem')}
          // The Review tab lists a finding by its problem's first sentence (#1031).
          toggletip={<HelpTip label={t('reviewProblemAbout')} text={t('reviewProblemTip')} data-testid="finding-problem-tip" />}
          value={problem}
          error={problemRefusal ?? undefined}
          errorLabel={t('severityError')}
          onChange={(event) => {
            setProblem(event.target.value);
            setRefusal(null);
          }}
          data-testid="finding-problem"
        />
        <Field multiline id={repairId} label={t('reviewRepair')} rows={2} value={repair} onChange={(event) => setRepair(event.target.value)} data-testid="finding-repair" />
        {repairs.length > 0 && (
          <div className="af-finding-repairs" data-testid="finding-repairs">
            <p className="datum-meta">{t('reviewPublishedRepairs')}</p>
            <ul>
              {repairs.map((statement) => (
                <li key={statement}>
                  <span lang="en">{statement}</span>{' '}
                  <Button variant="ghost" onClick={() => setRepair(statement)}>
                    {t('reviewUseRepair')}
                  </Button>
                </li>
              ))}
            </ul>
          </div>
        )}
        {otherRefusal && (
          <p key={answers} className="af-finding-refusal" role="alert" data-testid="finding-refusal">
            {otherRefusal}
          </p>
        )}
        {!filing.edit && recorded}
      </div>
    </Dialog>
  );
}
