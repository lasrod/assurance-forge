import { describe, expect, it } from 'vitest';
import type { ReviewFinding } from '../core/Core';
import { translate, type MessageKey } from '../i18n/messages';
import { csvCell, findingsCsv, findingsMarkdown, type FindingsInput } from './findingsExport';
import { findingsName } from '../core/reviewFile';
import { markdownText } from '../shared/markdownText';

const finding = (id: string, node: string, more: Partial<ReviewFinding> = {}): ReviewFinding =>
  ({
    id,
    node: { id: node, identifier: node, kind: 'goal' },
    guidelines: ['SU.1'],
    pass: null,
    problem: 'The claim may not hold in rain.',
    repair: 'Show the test in rain.',
    reviewer: null,
    client: null,
    filedAt: Date.UTC(2026, 11, 10, 9, 30),
    editedAt: null,
    sccgVersion: '0.11.0',
    filedAgainst: { role: 'claim', identifier: node, statement: [{ lang: null, text: 'Was the statement.' }] },
    profile: 'claim_review',
    status: { status: 'open' },
    state: { state: 'current' },
    amended: [],
    stillApplies: null,
    noLongerApplies: null,
    ...more,
  }) as ReviewFinding;

const input = (findings: ReviewFinding[], language: 'en' | 'ja' = 'en'): FindingsInput => ({
  caseName: 'brake.sacm',
  findings,
  shown: ['Listed: Challenges 2', 'By element'],
  nodeText: (id) => (id === 'G1' ? 'The brake is safe.' : null),
  guidelineTitle: (id) => (id === 'SU.1' ? 'Identify and address plausible challenges' : null),
  identifierOf: (id) => ({ cg_1: 'CG1', cg_2: 'CG2' })[id] ?? null,
  time: (at) => new Date(at).toISOString(),
  t: (key: MessageKey, values?: Record<string, string | number>) => translate(language, key, values),
});

const resolved = (outcome: 'fixed' | 'refuted' | 'recorded' | 'noLongerApplies', more = {}) =>
  ({ status: { status: 'resolved', at: 2, by: 'Ada', note: null, outcome, ...more } }) as Partial<ReviewFinding>;

/** The CSV's rows, each its cells, as a spreadsheet reads RFC 4180. */
function parsed(csv: string): string[][] {
  expect(csv.startsWith('\uFEFF')).toBe(true);
  const rows: string[][] = [[]];
  let cell = '';
  let quoted = false;
  for (let index = 1; index < csv.length; index += 1) {
    const char = csv[index];
    if (quoted) {
      if (char === '"' && csv[index + 1] === '"') {
        cell += '"';
        index += 1;
      } else if (char === '"') quoted = false;
      else cell += char;
    } else if (char === '"') quoted = true;
    else if (char === ',') {
      rows[rows.length - 1].push(cell);
      cell = '';
    } else if (char === '\r' && csv[index + 1] === '\n') {
      rows[rows.length - 1].push(cell);
      cell = '';
      rows.push([]);
      index += 1;
    } else cell += char;
  }
  rows.pop();
  return rows;
}

describe('a CSV cell (OWASP, CSV injection)', () => {
  it('writes a cell a spreadsheet would run as a formula as text', () => {
    for (const formula of ['=HYPERLINK("http://x","y")', '+1+1', '-2+3', '@SUM(A1)', '\tx', '\rx']) {
      expect(csvCell(formula).replace(/^"/, '').startsWith("'")).toBe(true);
    }
    expect(csvCell('=1+1')).toBe("'=1+1");
    // The rest are kept as written.
    expect(csvCell('G1 fails in rain')).toBe('G1 fails in rain');
    expect(csvCell('a = b')).toBe('a = b');
  });

  it('quotes a comma, a quote or a line break, its quotes doubled', () => {
    expect(csvCell('a, b')).toBe('"a, b"');
    expect(csvCell('say "no"')).toBe('"say ""no"""');
    expect(csvCell('one\ntwo')).toBe('"one\ntwo"');
    // A spreadsheet that splits on a semicolon or a tab finds no cell, and so no formula, inside it.
    expect(csvCell('ok;=1+1')).toBe('"ok;=1+1"');
    expect(csvCell('ok;=HYPERLINK("http://x","y")')).toBe('"ok;=HYPERLINK(""http://x"",""y"")"');
    expect(csvCell('ok\t=1+1')).toBe('"ok\t=1+1"');
    expect(csvCell('=A1,"x"')).toBe('"\'=A1,""x"""');
  });
});

describe('Markdown text from a reviewer', () => {
  it('starts no Markdown of its own, and stays on its line and in its cell', () => {
    expect(markdownText('**bold** | `code` <b>x</b> [link](http://x) # h')).toBe('\\*\\*bold\\*\\* \\| \\`code\\` \\<b\\>x\\</b\\> \\[link\\](`http://x`) \\# h');
    expect(markdownText('one\r\ntwo\nthree')).toBe('one two three');
    expect(markdownText('![image](x) & ~strike~')).toBe('\\!\\[image\\](x) \\& \\~strike\\~');
  });

  it('puts what a renderer looks for in the words in a code span, to be copied as it is', () => {
    for (const [text, made] of [
      ['See https://x.example/a_b?c=d&e. Then', 'See `https://x.example/a_b?c=d&e`. Then'],
      ['(www.x.example/a_(b))', '(`www.x.example/a_(b))`'],
      ['requirement #12, and (#13).', 'requirement `#12`, and (`#13`).'],
      ['owner/name#12 and GH-12', 'owner/name`#12` and `GH-12`'],
      ['at 12041669, not 120416', 'at `12041669`, not 120416'],
      ['CVE-2021-44228: GHSA-8pc4-5vmj-c8c6', '`CVE-2021-44228`: `GHSA-8pc4-5vmj-c8c6`'],
      ['#1a22ef9bad, #12:smile:', '\\#`1a22ef9bad`, `#12:smile:`'],
      ['#12abc and #1CVE-2021-44228', '\\#12abc and `#1CVE-2021-44228`'],
      ['owner/nameGH-12, owner/GH-12GH-13', 'owner/name`GH-12`, owner/`GH-12GH-13`'],
      ['feedface://example.org', '`feedface://example.org`'],
      ['owner/name/issues/12', 'owner/name`/issues/12`'],
      ['C# and #1 of high-12', 'C\\# and `#1` of high-12'],
      ['mail me@x.example, or @some-one.', 'mail `me@x.example`, or `@some-one`.'],
      // The fence is longer than any run of backticks within, and a backtick at an end has a space beside it.
      ['http://x/a``b`c', '```http://x/a``b`c```'],
      ['http://x/a`', '`` http://x/a` ``'],
      // A cell is read before the code in it, so the pipe is outside.
      ['http://x/a|b@c', '`http://x/a`\\|`b@c`'],
      ['$x$ and :smile:', '`$`x`$` and `:smile:`'],
      ['//x.example/a and a//b', '`//x.example/a` and a//b'],
      ['[ ] do [x] it', '`[ ]` do \\[x\\] it'],
      ['$`x`$', '`` $` ``x`` `$ ``'],
    ]) {
      expect(markdownText(text)).toBe(made);
    }
  });

  it('keeps an address in another script whole, and ends it where the sentence goes on', () => {
    for (const [text, made] of [
      ['https://example.org/安全性/試験', '`https://example.org/安全性/試験`'],
      ['https://例え.jp/試験?対象=制動#結果', '`https://例え.jp/試験?対象=制動#結果`'],
      ['https://www.例え.テスト/ひらがな', '`https://www.例え.テスト/ひらがな`'],
      ['https://bücher.example/straße', '`https://bücher.example/straße`'],
      ['https://\u043f\u0440\u0438\u043c\u0435\u0440.\u0440\u0444/\u043f\u0443\u0442\u044c', '`https://\u043f\u0440\u0438\u043c\u0435\u0440.\u0440\u0444/\u043f\u0443\u0442\u044c`'],
      ['「https://example.org/を参照」', '「`https://example.org/`を参照」'],
      ['詳細はhttps://example.orgを参照。', '詳細は`https://example.org`を参照。'],
      ['https://example.org/index.htmlに記載', '`https://example.org/index.html`に記載'],
      ['https://example.org/試験。次', '`https://example.org/試験`。次'],
      ['（www.example.org/a）', '（`www.example.org/a`）'],
      // Nothing says where this one ends: all of it, rather than too little.
      ['https://example.org/試験を参照', '`https://example.org/試験を参照`'],
      ['連絡先はme@example.orgまで', '連絡先は`me@example.org`まで'],
      ['山田@例え.jp、担当', '`山田@例え.jp`、担当'],
      ['jürgen@bücher.example', '`jürgen@bücher.example`'],
      ['me@東京2.jp', '`me@東京2.jp`'],
      ['me@例え-test.jpまで', '`me@例え-test.jp`まで'],
      ['https://東京2駅3.jp/試験', '`https://東京2駅3.jp/試験`'],
      ['https://www.a試験.jp/', '`https://www.a試験.jp/`'],
      ['https://example.org/試験・その2—次。', '`https://example.org/試験・その2—次`。'],
      ['https://[2001:db8::1]', '`https://[2001:db8::1]`'],
      ['(see https://[2001:db8::1]).', '(see `https://[2001:db8::1]`).'],
      ['[https://example.org]', '\\[`https://example.org`\\]'],
    ]) {
      expect(markdownText(text)).toBe(made);
      expect(made.replace(/[`\\]/g, '')).toBe(text);
    }
  });

  it('exports a very long text of a case or a review, and soon', () => {
    const n = 200_000;
    const [ticks, marks, digits, script] = ['a`'.repeat(n), '!'.repeat(n), '1'.repeat(n), '試'.repeat(n)];
    const said = '\\!'.repeat(n);
    // Each with the whole of what the file says of it.
    const texts = [
      [`https://example.org/${ticks}`, `\`\` https://example.org/${ticks} \`\``],
      [`https://example.org/${marks}a`, `\`https://example.org/${marks}a\``],
      [`https://example.org/${marks}`, `\`https://example.org/\`${said}`],
      [`https://example.org/${script}a`, `\`https://example.org/${script}a\``],
      [`https://example.org/${digits}`, `\`https://example.org/${digits}\``],
      [`https://${ticks}`, `\`\` https://${ticks} \`\``],
      [`https://${marks}`, `\`https://\`${said}`],
      [`https://${script}2a`, `\`https://${script}2a\``],
      [`https://${'試1'.repeat(n)}`, `\`https://${'試1'.repeat(n)}\``],
      [`https://[${digits}]`, `\`https://[${digits}]\``],
      [`me@${marks}`, `me@${said}`],
      [`me@${script}2a`, `me@${script}2a`],
      [`me@${script}.jp`, `\`me@${script}.jp\``],
      [ticks, 'a\\`'.repeat(n)],
      [`${marks}a`, `${said}a`],
      [script, script],
      [digits, digits],
      [`${digits}x`, `${digits}x`],
      [`${digits}.`, `${digits}\\.`],
    ];
    const from = performance.now();
    for (const [problem, made] of texts) {
      const md = findingsMarkdown(input([finding('F1', 'G1', { problem })]));
      // Compared here, as a difference shown would be as long.
      expect(md.split('\n').includes(`- **Problem**: ${made}`), problem.slice(0, 30)).toBe(true);
    }
    // Some milliseconds each; one read again from each of its characters takes many seconds.
    expect(performance.now() - from).toBeLessThan(10_000);
  }, 120_000);

  it('puts nothing in a text that is no markup', () => {
    for (const text of ['at 3:2:1', 'std::vector::x', 'urn:uuid:1', '12:30:45', 'US$5 and $6', 'a $ b', '5 @ 3', 'and/or', 'x.example', '0.0000001 per hour', '3.1415926', '1.0000000E-9', '123456 km', 'x1204166', 'high-12', '::smile:']) {
      expect(markdownText(text)).toBe(text.split('$').join('\\$'));
    }
  });
});

describe('Export Findings… (CR9)', () => {
  const findings = [
    finding('F1', 'G1', { doubt: 'rebutting', client: 'Claude Code' }),
    finding('F2', 'G2', { doubt: 'undermining', reviewer: 'Ada', ...resolved('refuted', { note: 'Covered by T7.' }) }),
    finding('F3', 'G3', { doubt: 'undercutting', ...resolved('recorded', { counterGoal: 'cg_1' }) }),
    finding('F4', 'G1', { doubt: 'rebutting', ...resolved('recorded', { counterGoal: 'cg_9' }), recordedGone: true }),
    finding('F5', 'G1', { guidelines: ['CL.1'], doubt: undefined, problem: '=cmd|"/c calc"!A1', repair: null }),
  ];

  it('writes a CSV of the columns asked for, a row each in the order given', () => {
    const rows = parsed(findingsCsv(input(findings)));
    expect(rows[0]).toEqual(['ID', 'Element', 'Statement', 'Kind of doubt', 'Guidelines', 'Summary', 'Problem', 'What would settle it', 'Outcome', 'Note', 'Filed by', 'Filed']);
    expect(rows.slice(1).map((row) => row[0])).toEqual(['F1', 'F2', 'F3', 'F4', 'F5']);
    expect(rows[1]).toEqual(['F1', 'G1', 'The brake is safe.', 'rebutting', 'SU.1', 'The claim may not hold in rain.', 'The claim may not hold in rain.', 'Show the test in rain.', 'open', '', 'the agent Claude Code', '2026-12-10T09:30:00.000Z']);
    expect(rows[2].slice(8, 11)).toEqual(['refuted', 'Covered by T7.', 'Ada']);
    expect(rows[3][8]).toBe('recorded as CG1');
    expect(rows[4][8]).toBe('open again');
    // An agent's text a spreadsheet would run is written as text, in its summary too.
    expect(rows[5][6]).toBe('\'=cmd|"/c calc"!A1');
    expect(rows[5][5]).toBe('\'=cmd|"/c calc"!');
    expect(rows[5][3]).toBe('');
    // Lines end CRLF.
    expect(findingsCsv(input(findings)).split('\r\n')).toHaveLength(7);
  });

  it('writes Markdown: what is shown, a table, then each finding in full', () => {
    const md = findingsMarkdown(input(findings));
    const lines = md.split('\n');
    expect(lines[0]).toBe('# Findings: brake.sacm');
    expect(lines[2]).toBe('Listed: Challenges 2 · By element');
    expect(lines[4]).toBe('| ID | Element | Statement | Kind of doubt | Guidelines | Summary | What would settle it | Outcome | Note | Filed by | Filed |');
    expect(lines[6]).toContain('| F1 | G1 | The brake is safe. | rebutting | SU.1 |');
    // A pipe in the problem stays in its cell.
    expect(lines.find((line) => line.startsWith('| F5 '))).toContain('| \\=cmd\\|"/c calc"\\! |');
    expect(md).toContain('## F2 · G2');
    expect(md).toContain('- **Note**: Covered by T7.');
    expect(md).toContain('  - SU.1 Identify and address plausible challenges');
  });

  it('lists each finding by its summary, as the Review tab does, and gives its problem whole below and in the CSV (#1031)', () => {
    const long = finding('F6', 'G1', { problem: 'The claim is vague, e.g. it names no hazard. Nor does its context.\nSee the plan.' });
    const md = findingsMarkdown(input([long]));
    const row = md.split('\n').find((line) => line.startsWith('| F6 '))!;
    expect(row).toContain('| The claim is vague, e.g. it names no hazard. |');
    expect(row).not.toContain('Nor does');
    expect(md).toContain('- **Problem**: The claim is vague, e.g. it names no hazard. Nor does its context. See the plan.');
    const csv = parsed(findingsCsv(input([long])));
    expect(csv[1][5]).toBe('The claim is vague, e.g. it names no hazard.');
    expect(csv[1][6]).toBe('The claim is vague, e.g. it names no hazard. Nor does its context.\nSee the plan.');
  });

  it('keeps an amended finding’s earlier text, and says withdrawn (#1005)', () => {
    const amended = finding('F1', 'G1', {
      client: 'Claude Code',
      amended: [{ at: Date.UTC(2026, 11, 10, 9, 0), client: 'Claude Code', guidelines: ['CL.1'], problem: 'Cites G17.', repair: 'Cite G7.' }],
    });
    const withdrawn = finding('F2', 'G1', { client: 'Claude Code', status: { status: 'withdrawn', at: 3 } });
    const rows = parsed(findingsCsv(input([amended, withdrawn])));
    expect(rows[1][8]).toBe('open, amended');
    expect(rows[1][9]).toBe('Until the agent Claude Code amended it, 2026-12-10T09:00:00.000Z: Cites G17.\nWhat would settle it: Cite G7.\nGuidelines: CL.1');
    expect(rows[2][8]).toBe('withdrawn');
    const md = findingsMarkdown(input([amended]));
    expect(md).toContain('- **Until the agent Claude Code amended it, 2026-12-10T09:00:00.000Z**: Cites G17.\n  - What would settle it: Cite G7.\n  - Guidelines: CL.1');
  });

  it('tags what the list tags: changed since, cited again; and recorded with no counter goal named', () => {
    const stale = finding('F1', 'G1', { state: { state: 'stale', changes: [{ change: 'statement' }] } } as Partial<ReviewFinding>);
    const cited = finding('F2', 'G1', { stillApplies: { at: 5, by: 'Ada', client: null } });
    const recorded = finding('F3', 'G1', { doubt: 'rebutting', ...resolved('recorded') });
    const rows = parsed(findingsCsv(input([stale, cited, recorded])));
    expect(rows.slice(1).map((row) => row[8])).toEqual(['open, element changed since filed', 'open, cited again', 'recorded']);
  });

  it('names the counter goals of a refutation also recorded in the case (CR8)', () => {
    const refuted = finding('F1', 'G1', { doubt: 'rebutting', ...resolved('refuted', { note: 'Tested.', counterGoal: 'cg_1', counteredBy: 'cg_2' }) });
    const rows = parsed(findingsCsv(input([refuted])));
    expect(rows[1].slice(8, 10)).toEqual(['refuted, in the case as CG1 countered by CG2', 'Tested.']);
    // Undone or deleted: the export does not say it is in the case, as the Review tab does not.
    const undone = finding('F1', 'G1', { doubt: 'rebutting', ...resolved('refuted', { note: 'Tested.', counterGoal: 'cg_1', counteredBy: 'cg_9' }) });
    expect(parsed(findingsCsv(input([undone])))[1][8]).toBe('refuted, recorded in the case, no longer all there');
    // Refuted alone, as before.
    expect(parsed(findingsCsv(input([findings[1]])))[1][8]).toBe('refuted');
  });

  it('names the element filed against once it is gone', () => {
    const gone = finding('F1', 'G9', { state: { state: 'orphaned' }, filedAgainst: { role: 'claim', identifier: 'G9', statement: [{ lang: null, text: 'Gone.' }] } });
    const rows = parsed(findingsCsv(input([gone])));
    expect(rows[1].slice(1, 3)).toEqual(['G9', 'When filed: Gone.']);
    expect(rows[1][8]).toBe('open, element removed');
  });

  it('says a statement is the one filed where the element has none now (#1929)', () => {
    // Said no longer to apply since, so not tagged as changed: the statement alone says it.
    const emptied = finding('F1', 'G2', {
      state: { state: 'stale', changes: [{ change: 'statement' }] },
      noLongerApplies: { at: 2, by: null, client: 'codex', reason: 'It says nothing now.', against: null, standing: 'current' },
    } as Partial<ReviewFinding>);
    const none = finding('F2', 'G2', { filedAgainst: { role: 'claim', identifier: 'G2', statement: [] } });
    const rows = parsed(findingsCsv(input([emptied, none])));
    expect(rows[1]![2]).toBe('When filed: Was the statement.');
    expect(rows[2]![2]).toBe('');
    const markdown = findingsMarkdown(input([emptied]));
    expect(markdown).toContain('| When filed: Was the statement. |');
    expect(markdown).toContain('- **Statement**: When filed: Was the statement.');
  });

  it('in Japanese, and named for the case', () => {
    const rows = parsed(findingsCsv(input([findings[1]], 'ja')));
    expect(rows[0][3]).toBe('疑いの種類');
    expect(rows[1][3]).toBe('掘り崩し');
    expect(findingsMarkdown(input([findings[0]], 'ja')).split('\n')[0]).toBe('# 指摘: brake.sacm');
    expect(findingsName('brake.sacm.xmi', 'csv')).toBe('brake.findings.csv');
    expect(findingsName('brake.sacm', 'md')).toBe('brake.findings.md');
  });
});

it('keeps the finding and its neighbours when one filing time is outside the calendar', () => {
  const findings = [finding('F1', 'G1', { filedAt: Number.MAX_SAFE_INTEGER }), finding('F2', 'G2')];
  for (const [language, unknown] of [['en', 'Date unavailable'], ['ja', '日付不明']] as const) {
    const data = input(findings, language);
    const rows = parsed(findingsCsv(data));
    expect(rows[1].at(-1)).toBe(unknown);
    expect(rows[2].at(-1)).toBe('2026-12-10T09:30:00.000Z');
    expect(findingsMarkdown(data)).toContain(unknown);
  }
});

describe('a finding confirmed as no longer applying (#1929)', () => {
  const noLongerApplies = { at: 1, by: null, client: 'Claude Code', reason: 'G1 names the test.', against: null, standing: 'current' as const };
  it('is an outcome of its own, with the agent’s reason said as the agent’s, in both formats and languages', () => {
    const confirmed = finding('F1', 'G1', { ...resolved('noLongerApplies'), noLongerApplies });
    const row = parsed(findingsCsv(input([confirmed])))[1]!;
    expect(row).toContain('confirmed as no longer applying');
    expect(row.find((cell) => cell.endsWith(': G1 names the test.'))).toMatch(/^No longer applies, said by the agent Claude Code, /);
    expect(findingsMarkdown(input([confirmed]))).toContain('**Outcome**: confirmed as no longer applying');
    expect(findingsMarkdown(input([confirmed], 'ja'))).toContain('該当しないことを確認済み');
  });
  it('keeps the reason of a challenge confirmed so, told from one fixed, and says when the element has changed since', () => {
    const word = { ...noLongerApplies, standing: 'outOfDate' as const };
    const confirmed = finding('F1', 'G1', { doubt: 'undermining', ...resolved('fixed', { confirmed: true }), noLongerApplies: word });
    const fixed = finding('F2', 'G1', { doubt: 'undermining', ...resolved('fixed', { note: 'Reworded.' }), noLongerApplies: word });
    const [, one, other] = parsed(findingsCsv(input([confirmed, fixed])));
    expect(one[8]).toBe('fixed, confirmed as no longer applying');
    expect(one[9]).toMatch(/: G1 names the test\. \(The element has changed since this was said\.\)$/);
    expect(other.slice(8, 10)).toEqual(['fixed', 'Reworded.']);
  });
  it('is tagged by whether the word is out of date while it is open', () => {
    const row = (standing: 'current' | 'outOfDate' | 'unknown') => parsed(findingsCsv(input([finding('F1', 'G1', { noLongerApplies: { ...noLongerApplies, standing } })])))[1]!;
    expect(row('outOfDate')).toContain('open, note out of date');
    expect(row('unknown')).toContain('open, said no longer to apply');
  });
});
