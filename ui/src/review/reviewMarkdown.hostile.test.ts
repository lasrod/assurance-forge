import { readFileSync } from 'node:fs';
import { marked, type Token, type Tokens } from 'marked';
import { describe, expect, it } from 'vitest';
import type { KeptDecision, KeptSuggestion, ProposalChange, Review, ReviewAssessment, ReviewFinding, ReviewMark, ReviewProposal } from '../core/Core';
import { translate, type MessageKey } from '../i18n/messages';
import { findingsMarkdown } from './findingsExport';
import { reviewMarkdown, type MarkdownInput } from './reviewMarkdown';

// EX4 of docs/security/threat-model.md: nothing a case or a report says acts
// as Markdown in the review exported. Every string of a review is made hostile,
// not a chosen few, and the file is read by a renderer of GitHub's Markdown.

/** A type with every field there and not null: one the core adds to a type checked with it below is a type error here until it has a text. */
type Whole<T> = T extends string | number | boolean ? T : T extends (infer U)[] ? Whole<U>[] : { [K in keyof T]-?: Whole<NonNullable<T[K]>> };

/** Free text of the case or a report, by a word of its own: `make` puts the hostile text around it. */
const TEXT = 't:';
/** What is no text but one of the core's own codes, which the interface words. */
const CODES = new Set([
  'open', 'resolved', 'withdrawn', 'rejected', 'accepted', 'fixed', 'current', 'stale', 'orphaned', 'role', 'guideline', 'profile', 'rebutting',
  'goal', 'cannot_judge', 'no_finding', 'case', 'active', 'review', 'stillValid', 'outOfDate', 'add', 'statement', 'name', 'version', 'many',
]);

const node = (id: string, word: string) => ({ id: `${TEXT}${id}`, identifier: `${TEXT}${word}`, kind: 'goal' }) as const;
const G1 = node('idOne', 'identifierOne');

const finding = {
  id: 't:findingId',
  node: G1,
  guidelines: ['t:guidelineOne', 't:guidelineTwo'],
  pass: 't:findingPass',
  problem: 't:problem',
  repair: 't:repair',
  reviewer: 't:reviewer',
  client: 't:client',
  filedAt: 1,
  editedAt: 2,
  sccgVersion: 't:findingVersion',
  filedAgainst: { role: 't:role', identifier: 't:filedIdentifier', statement: [{ lang: 't:lang', text: 't:filedText' }] },
  profile: 't:findingProfile',
  status: { status: 'open' },
  state: { state: 'current' },
  stillApplies: { at: 3, by: 't:stillBy', client: 't:stillClient' },
  noLongerApplies: { at: 4, by: 't:noLongerBy', client: 't:noLongerClient', reason: 't:noLongerReason', against: 't:noLongerAgainst', standing: 'outOfDate' },
  doubt: 'rebutting',
  recordedGone: false,
  amended: [{ at: 5, client: 't:amendedClient', guidelines: ['t:amendedGuideline'], problem: 't:amendedProblem', repair: 't:amendedRepair' }],
} satisfies Whole<ReviewFinding>;

const mark = {
  node: G1,
  pass: 't:markPass',
  by: 't:markBy',
  client: 't:markClient',
  at: 1,
  sccgVersion: 't:markVersion',
  state: { state: 'current' },
  profile: 't:markProfile',
} satisfies Whole<ReviewMark>;

const assessment = {
  node: G1,
  pass: 't:assessedPass',
  guideline: 't:assessedGuideline',
  code: 'cannot_judge',
  package: 't:package',
  packageState: 't:packageState',
  reason: 't:assessedReason',
  by: 't:assessedBy',
  client: 't:assessedClient',
  at: 1,
  sccgVersion: 't:assessedVersion',
  state: { state: 'current' },
  profile: 't:assessedProfile',
} satisfies Whole<ReviewAssessment>;

const change = {
  command: 'add',
  kind: 'goal',
  field: 'statement',
  patternTopic: 'name',
  artifactField: 'version',
  multiplicity: 'many',
  asContext: false,
  theCase: false,
  texts: ['t:textOne', 't:textTwo', 't:textThree'],
  textLanguages: ['t:textLanguage'],
  replaced: 't:replaced',
  elements: [G1, node('idTwo', 'identifierTwo'), node('idThree', 'identifierThree'), node('idFour', 'identifierFour')],
  created: ['t:created'],
  patternValues: [{ token: 't:token', value: 't:value' }],
  patternInstances: [[{ token: 't:instanceToken', value: 't:instanceValue' }]],
} satisfies Whole<ProposalChange>;

/** Every command the words of a change are made for, from the source itself. */
const commands = [...readFileSync('src/review/proposalWords.ts', 'utf8').matchAll(/case '([a-z]\w+)':/g)].map((found) => found[1]);

const proposal = {
  id: 't:proposalId',
  answers: ['t:answers'],
  changes: [
    ...commands.flatMap((command) => [
      { ...change, command },
      { ...change, command, elements: [{ ...G1, identifier: null }], replaced: null, field: 'name' as const },
    ]),
    { ...change, command: 't:command' },
  ] as Whole<ProposalChange>[],
  by: 't:proposalBy',
  client: 't:proposalClient',
  madeAt: 1,
  editedAt: 2,
  status: { status: 'open' },
  reopens: false,
  state: 'current',
  checking: false,
  held: { code: 't:heldCode', arguments: ['t:heldArgument'] },
  renamed: [{ was: 't:was', is: 't:is', wasIdentifier: 't:wasIdentifier', isIdentifier: 't:isIdentifier' }],
  after: 't:after',
  chain: ['t:chain'],
  builtOnIt: ['t:builtOnIt'],
  pattern: { name: 't:patternName', identifier: 't:patternIdentifier', version: 't:patternVersion', intent: 't:patternIntent', nameLanguage: 't:nameLanguage', intentLanguage: 't:intentLanguage' },
  why: 't:why',
} satisfies Whole<ReviewProposal>;

const about = (word: string) => [{ key: `t:${word}Key`, name: `t:${word}Input`, examined: [`t:${word}Examined`, `t:${word}ExaminedToo`], now: `t:${word}Now` }];
const decision = {
  report: 't:report',
  name: 't:reportName',
  change: 't:change',
  about: about('decided'),
  decision: { verdict: 'stillValid', reason: 't:decidedReason', by: 't:decidedBy', at: 1, suggestedBy: 't:suggestedBy' },
} satisfies Whole<KeptDecision>;
const suggestion = {
  report: 't:suggestedReport',
  name: 't:suggestedName',
  change: 't:suggestedChange',
  about: about('suggested'),
  question: 't:question',
  suggestion: { verdict: 'stillValid', reason: 't:suggestedReason', client: 't:suggestedClient', at: 1 },
} satisfies Whole<KeptSuggestion>;

const elsewhere = node('idElsewhere', 'identifierElsewhere');
const gone = node('idGone', 'identifierGone');
const review = {
  revision: 1,
  sccgVersion: 't:sccgVersion',
  findings: [
    finding,
    { ...finding, id: 't:findingElsewhere', node: elsewhere, status: { status: 'resolved', at: 1, by: 't:resolvedBy', note: 't:resolvedNote', outcome: 'fixed', counterGoal: 't:counterGoal', counteredBy: 't:counteredBy' } },
    { ...finding, id: 't:findingGone', node: gone, state: { state: 'orphaned' } },
    { ...finding, id: 't:findingStale', state: { state: 'stale', changes: [{ change: 'guideline', id: 't:changedId', replacedBy: ['t:replacedBy'] }] } },
  ],
  proposals: [
    proposal,
    { ...proposal, id: 't:proposalElsewhere', changes: [{ ...change, elements: [node('idNowhere', 'identifierNowhere')] }], pattern: { ...proposal.pattern, name: null }, status: { status: 'rejected', at: 1, by: 't:rejectedBy', note: 't:rejectedNote' } },
    { ...proposal, id: 't:proposalUnnamed', pattern: { ...proposal.pattern, name: null, identifier: null }, status: { status: 'accepted', at: 1, by: 't:acceptedBy', revision: 1 } },
  ],
  open: 't:open',
  marks: [mark, { ...mark, node: elsewhere, pass: 't:markPassElsewhere' }, { ...mark, node: gone, pass: 't:markPassGone', state: { state: 'orphaned' } }],
  requests: [{ id: 't:requestId', scope: 'case', nodes: ['t:requestNode'], by: 't:requestBy', at: 1, status: { status: 'active' }, kind: 'review' }] satisfies Whole<NonNullable<Review['requests']>>,
  requestNodes: [{ id: 't:requestNodeId', profile: 't:requestProfile', passes: ['t:requestPass'], challenged: false }] satisfies Whole<NonNullable<Review['requestNodes']>>,
  nextRequest: 't:nextRequest',
  challenged: [mark],
  assessments: [
    assessment,
    { ...assessment, node: elsewhere, guideline: 't:assessedElsewhere', package: 't:packageNamed' },
    { ...assessment, node: gone, guideline: 't:assessedGone', state: { state: 'orphaned' } },
    { ...assessment, guideline: 't:assessedClean', code: 'no_finding' },
  ],
  coverage: [
    { node: 't:idOne', profile: 't:coverageProfile', passes: [{ pass: 't:assessedPass', guidelines: [{ guideline: 't:coverageGuideline', assessed: 'no_finding' }], completed: true, clean: true }], differentData: true },
    { node: 't:idElsewhere', profile: 't:coverageProfile', passes: [], differentData: true },
  ] satisfies Whole<NonNullable<Review['coverage']>>,
  snapshots: [
    { node: 't:snapshotNode', sccgVersion: 't:snapshotVersion', packages: [{ id: 't:suppliedId', state: 't:suppliedState', omitted: { 't:omitted': 2 } }], notPerformed: 't:notPerformed', passes: ['t:snapshotPass'] },
    { node: 't:snapshotNode', sccgVersion: 't:snapshotVersion', packages: [], notPerformed: 't:notPerformed', passes: [] },
  ] satisfies Whole<NonNullable<Review['snapshots']>>,
  decisions: [decision, { ...decision, name: null, about: [{ ...about('decided')[0], name: null }] }],
  suggestions: [suggestion],
} as const;
// Each kind of thing in it is checked above to have all its fields; here, that
// each list of the review is there. A field that only another form of a union
// has, such as another status, is not asked for.
review satisfies { readonly [K in keyof Required<Review>]: unknown };

/** `value` with each text made by `make`, a key too; one that is neither a text nor a code is told. */
function made<V>(value: V, make: (word: string) => string): V {
  const string = (each: string) => {
    if (each.startsWith(TEXT)) return make(each.slice(TEXT.length));
    if (!CODES.has(each) && !commands.includes(each)) throw new Error(`${each} is neither a text nor a code of the core's`);
    return each;
  };
  const walk = (each: unknown): unknown => {
    if (typeof each === 'string') return string(each);
    if (Array.isArray(each)) return each.map(walk);
    if (each === null || typeof each !== 'object') return each;
    return Object.fromEntries(Object.entries(each).map(([key, inner]) => [key.startsWith(TEXT) ? string(key) : key, walk(inner)]));
  };
  return walk(value) as V;
}

const markdown = (language: 'en' | 'ja', make: (word: string) => string) =>
  reviewMarkdown({
    caseName: make('caseName'),
    review: made(review, make) as unknown as Review,
    order: [make('idOne')],
    nodeText: (id) => (id === make('idOne') ? make('nodeText') : null),
    guidelineTitle: (id) => (id === make('guidelineOne') || id === make('assessedGuideline') ? make('guidelineTitle') : null),
    // As the application says one the catalogue does not have.
    passName: (_, pass) => pass ?? make('onePass'),
    packages: [{ id: make('packageNamed'), displayName: make('packageName') }],
    termName: () => ({ name: make('termName'), language: null }),
    identifierOf: (id) => id,
    time: () => make('time'),
    t: (key: MessageKey, values) => translate(language, key, values),
  } satisfies Required<MarkdownInput>);

/**
 * What a renderer makes of the file: each block and inline by its kind, runs of
 * text as one, the words a reader sees, and those of them that are in no code
 * span, with a mark where each was. A span is text, but for one with nothing
 * in it that a renderer looks for in the words: its backticks came from a text.
 */
function rendered(text: string): { kinds: string[]; words: string; loose: string } {
  const kinds: string[] = [];
  let words = '';
  let loose = '';
  const say = (said: string, code = false) => {
    words += said;
    loose += code ? '\u0000' : said;
  };
  const walk = (tokens: readonly Token[]) => {
    for (const token of tokens) {
      const list = token.type === 'list' ? (token as Tokens.List) : null;
      const inner = list?.items ?? ('tokens' in token ? token.tokens : undefined);
      // An escaped character is text: its own token, and no element of the page.
      const kind = token.type === 'escape' || token.type === 'space' || (token.type === 'codespan' && /[@$]|\/\/|www\.|:.+:|\[.\]|#\d|gh-\d|ghsa-|cve-|\/(?:issues|pull|discussions)\/\d|`[\da-f]{7,40}`/i.test(token.raw)) ? 'text' : token.type;
      if (kind !== 'text' || inner) kinds.push(list ? `list ${String(list.ordered)} ${list.items.length}` : kind);
      if (inner) {
        walk(inner);
        if (kind !== 'strong') say('\n');
      } else if (kind === 'br') say('\n');
      else if (kind === 'text') say('text' in token ? (token.text as string) : ' ', token.type === 'codespan');
    }
  };
  walk(marked.lexer(text));
  return { kinds, words, loose };
}

/**
 * The first of what GitHub looks for in the words themselves that is in no code
 * span of `loose`: an address, a mention, mathematics, a picture, a box to tick,
 * and the number of an issue, a commit or a vulnerability. What is in a span
 * ends the words before it, so what follows it is read afresh.
 */
const read = (loose: string) =>
  /.{0,9}(?:[a-z][a-z\d+.-]*:\/\/|www\.|@[\w-]|(?<![\p{L}\p{N}:]):[\w+-]+:|\$(?!\d)|(?<=\n)\[[ x]\]\s|#\d+(?!\w)|(?:\b|(?<=\/[\w.-]*))gh-\d+(?!\w)|ghsa(?:-[\da-z]{4}){3}|cve-\d{4}-\d{4}|(?<![\w-]|(?<!\.)\.)[\da-f]{7,40}\b|\/(?:issues|pull|discussions)\/\d).{0,9}/iu.exec(loose)?.[0];

/** As a reader sees it: a run of spaces as one. */
const seen = (text: string) => text.replace(/\s+/g, ' ').trim();

const HOSTILE = [
  '<script>alert(1)</script>', '<img src=x onerror=alert(1)>', '</p><div>', '<!-- ', '<https://x.example/>', '<me@x.example>',
  '# ', '#', '- ', '+ ', '* ', '1. ', '12) ', '> ', '---', '===', '***', '```\n', '~~~\n', '    ', '\t', '[ ] ', '[x] ', '| a | b |\n|---|---|\n', '[^1]: ', '> [!NOTE]\n',
  '**b** ', '*i* ', '_u_ ', '__u__ ', '~~s~~ ', '~s~ ', '`c` ', '``', '[a](javascript:alert(1)) ', '![a](https://x.example/i.png) ', '[a]: https://x.example\n', '[^1] ',
  '&copy; ', '&#60;b&#62; ', '&lt;b&gt;', '\\', '\\\\', '\\*x\\*', '  \n', '\r\r# h\r', '\n\n- item\n\n', '\u2028# h',
  ' http://x.example/a?b=c ', ' https://x.example/ ', ' HTTPS://X.example ', ' ftp://x.example ', ' www.x.example ', ' WWW.x.example ', ' me@x.example ', ' me@_x.example ', ' mailto:me@x.example ', ' xmpp:me@x.example/r ',
  ' //x.example ', ' javascript:alert(1) ', ' @someone ', ' :smile: ', ' :stuck_out_tongue: ', ' $x$ ', ' $$x$$ ', ' $`x`$ ',
  ' `me@x.example` ', ' http://x.example/a`b``c ', ' http://x.example/` ', ' https://x.example/a|b@c ', ' $me@x.example$ ', ' me@x.example@y ', ' :a::b: ', ' (see www.x.example/a_(b)). ', ' https://x.example/安全性/試験 ', ' https://例え.jp/ ', '「https://x.example/を参照」',
  ' #12 ', '(#12)', ' #12#13 ', '安全#12', ' GH-12 ', ' gh-12 ', ' owner#12 ', ' owner/name#12 ', ' 1204166 ', ' 12041669593dbfcbbaa5ede8cc4eb9672b1e4d44 ', ' owner/name@12041669 ', ' 1204166...ddfb0de ', ' GHSA-8pc4-5vmj-c8c6 ', ' CVE-2021-44228 ', ' cve-2021-44228 ',
  // Joined to letters, to one another and to a picture.
  '#1a22ef9bad', '#12GH-13', '#1GH-12', 'GH-12GH-13', '#1CVE-2021-44228', '#1https://x.example/', '1204166https://x.example/', 'GH-12me@x.example', 'xGHSA-8pc4-5vmj-c8c6x', '_CVE-2021-44228_', 'CVE-2021-44228a22ef9bad', '#12:smile:', '1204166:smile:', '@someone:smile:', 'me@x.example:smile:',
  ' owner/name/issues/12 ', '(/pull/12)', ' x.example/owner/name/discussions/12 ', ' owner/name@12041669:smile: ', 'owner/nameGH-12', '/pull/12GH-13', 'owner/GH-12GH-13', 'owner/abcdef0GH-12', 'feedface://example.org/',
];

describe('hostile text in the review exported as Markdown', () => {
  it('puts each text of a review and of its case in the file, but for those listed', () => {
    const words = new Set<string>();
    made(review, (word) => (words.add(word), word));
    const { words: file } = rendered(markdown('en', (word) => `<${word}>`));
    // What the file does not say. A text that comes to be said is taken out
    // of here, and is then held by the test below as the others are.
    // `packageState` is an assessment's, which is worded by the interface or, when
    // it is unknown, left unsaid; `suppliedState`, a package's own, is written.
    expect([...words].filter((word) => !file.includes(`<${word}>`)).sort()).toEqual(
      [
        'after', 'assessedClean', 'assessedProfile', 'assessedVersion', 'builtOnIt', 'chain', 'changedId', 'command', 'counterGoal', 'counteredBy',
        'coverageGuideline', 'coverageProfile', 'created', 'filedText', 'findingProfile', 'findingVersion', 'heldArgument', 'heldCode',
        'idElsewhere', 'idFour', 'idGone', 'idNowhere', 'idThree', 'instanceToken', 'instanceValue', 'intentLanguage', 'is', 'isIdentifier',
        'lang', 'markProfile', 'markVersion', 'nameLanguage', 'nextRequest', 'noLongerAgainst', 'open', 'packageNamed', 'packageState', 'patternIntent', 'question',
        'replacedBy', 'requestNodeId', 'requestPass', 'requestProfile', 'role', 'suggestedKey', 'suggestedReport', 'textLanguage', 'token',
        'value', 'was', 'wasIdentifier',
      ].sort(),
    );
  });

  it('is text to the renderer and its reader, whatever it is and wherever it stands', () => {
    for (const language of ['en', 'ja'] as const) {
      const plain = rendered(markdown(language, (word) => word));
      // The renderer reads the file's own marks.
      expect(new Set(plain.kinds.map((kind) => kind.split(' ')[0]))).toEqual(new Set(['heading', 'paragraph', 'list', 'list_item', 'strong', 'br', 'text']));
      for (const hostile of HOSTILE) {
        for (const make of [(word: string) => `${hostile}${word}`, (word: string) => `${word}${hostile}`, (word: string) => `${hostile}${word}${hostile}`]) {
          const file = markdown(language, make);
          const { kinds, words, loose } = rendered(file);
          expect(kinds, `${JSON.stringify(hostile)}\n${file}`).toEqual(plain.kinds);
          // As it is written, to its reader.
          for (const word of ['caseName', 'nodeText', 'problem', 'assessedReason', 'suppliedState', 'time', 'findingPass', 'requestNode']) {
            expect(seen(words), `${word}: ${JSON.stringify(hostile)}`).toContain(seen(make(word)));
          }
          // No character that is not in the text, so that a copy is exact.
          expect(file).not.toMatch(/[\u200b-\u200d\u2060\ufeff]/);
          // GitHub makes links of what is an address in the words themselves,
          // once the backslashes are read (GFM 6.9), and mathematics,
          // pictures and mentions of these, which this renderer does not. It
          // looks for none in a code span. A box to tick is one too, first in
          // a list's item. In an issue or a comment it makes links of the
          // numbers of issues, commits and vulnerabilities too (#1988).
          expect(read(loose), JSON.stringify(hostile)).toBeUndefined();
        }
      }
    }
  }, 120_000);

  // Export Findings makes another file of the same review.
  it('is text in the findings exported as Markdown too', () => {
    const file = (language: 'en' | 'ja', make: (word: string) => string) =>
      findingsMarkdown({
        caseName: make('caseName'),
        findings: made(review.findings, make) as unknown as ReviewFinding[],
        shown: [make('shown')],
        nodeText: () => make('nodeText'),
        guidelineTitle: () => make('guidelineTitle'),
        identifierOf: make,
        time: () => make('time'),
        t: (key: MessageKey, values) => translate(language, key, values),
      });
    const table = (text: string) =>
      marked.lexer(text).flatMap((token) => (token.type === 'table' ? [(token as Tokens.Table).header, ...(token as Tokens.Table).rows] : [])).map((cells) => cells.map((cell) => rendered(cell.text)));
    const kindsOf = (rows: ReturnType<typeof table>) => rows.map((cells) => cells.map((cell) => cell.kinds));
    for (const language of ['en', 'ja'] as const) {
      const plain = file(language, (word) => word);
      expect(table(plain)).toHaveLength(1 + review.findings.length);
      for (const hostile of HOSTILE) {
        for (const make of [(word: string) => `${hostile}${word}`, (word: string) => `${word}${hostile}`, (word: string) => `${hostile}${word}${hostile}`]) {
          const text = file(language, make);
          const { kinds, words, loose } = rendered(text);
          const rows = table(text);
          expect(kinds, JSON.stringify(hostile)).toEqual(rendered(plain).kinds);
          expect(kindsOf(rows), JSON.stringify(hostile)).toEqual(kindsOf(table(plain)));
          for (const each of [loose, ...rows.flat().map((cell) => cell.loose)]) expect(read(each), JSON.stringify(hostile)).toBeUndefined();
          for (const word of ['caseName', 'problem', 'nodeText', 'filedText']) expect(seen(words), `${word}: ${JSON.stringify(hostile)}`).toContain(seen(make(word)));
          // A finding's id and its element's text, whole in its row; a long problem is cut there.
          for (const word of ['findingId', 'nodeText']) expect(rows[1].map((cell) => seen(cell.words)).join('\n'), `${word}: ${JSON.stringify(hostile)}`).toContain(seen(make(word)));
          expect(text).not.toMatch(/[\u200b-\u200d\u2060\ufeff]/);
        }
      }
    }
  }, 120_000);
});
