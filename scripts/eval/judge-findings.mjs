// The review eval's judges (L9's fourth PR, #1397, with #1429;
// docs/testing/review-eval.md, "The judging"): two blind Opus judges rule
// on every finding an eval's run filed on a seeded case, as judging.mjs
// says, and a third, with the same prompt, on each finding the two split
// on. Run after the run stage and before the report, which refuses to
// score while any finding on a keyed case lacks a record it needs.
//
//   node scripts/eval/judge-findings.mjs <out> --model <Opus full id>
//     [--concurrency 2] [--cases name,...] [--clean-only] [--budget-usd 1]
//     [--timeout-minutes 10] [--claude claude] [--estimate] [--batched]
//     [--dry-run]
//
// --dry-run judges a dry run's findings with a scripted judge
// (scriptedAnswer), no session: it checks the harness. Its records and
// manifest say so, and the scorer refuses them for a real run.
//
// --batched (decided on 19 December 2026, "a cheaper deciding eval"): one
// session per judge rules on every finding of one unit (one node's review
// on one side in one run), the case given once; see judging.mjs. Each
// finding is still recorded on its own. A batch answer that is malformed,
// or leaves a finding without a ruling in the form asked, is asked again
// once for those findings; what is still not judged then is recorded as no
// judgement, and the score fails closed on it. The mode is pinned in the
// judging's manifest: one folder is judged one way.
//
// It writes <out>/judging/manifest.json first (the model, the system
// prompt's and the kept catalogue's SHA-256), then one record per finding
// and judge in <out>/judging/findings/, each written whole. It goes on
// where it stopped: a finding judged on the same prompt, system prompt and
// model is never judged again; one whose inputs changed is. Judges 1 and 2
// run first; then the third on each split they left. --estimate
// says how many sessions are still to run, and starts none. --cases judges
// only those cases. --clean-only further limits the sample to findings
// on nodes the pinned keys say are clean. Neither limits the scorer.
//
// Each judge is one `claude -p` session on the Claude plan, never the API:
// the shared spawn code removes every variable that would bill the API, and
// a session whose init event reports another billing source than `none`,
// or another model, stops every session. It has no tool and no MCP server,
// and starts in an empty folder outside any project. No session starts
// between 01:30 and 03:00, when the nightly runs: a run reaching that hour
// stops, and goes on when started again.

import { existsSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { basename, join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { billingFailure, billingSourceLabel, claudeVersion, killTree, readTranscript, runClaude, summarizeTranscript } from '../lib/claude-session.mjs';
import { JUDGING_FOLDER, JUDGING_FORMAT, JUDGING_VERSION, TIE_BREAKER, batchAnswers, batchesOf, batchLabel, batchPrompt, inNightlyWindow, scriptedAnswer, isOpus, judgeAnswer, judgeRecord, judgeSystem, judgingItems, modeOf, pendingJobs, pinOf, recordName, validJudgingManifest } from './judging.mjs';
import { WRITTEN_PROFILES, repo, sha256 } from './keys.mjs';
import { readJsonSafe, readPlannedRecord, runPool, writeJsonAtomic, writeTextAtomic } from './scratch.mjs';
import { spotCheckHtml, spotCheckIndex, spotCheckPicks } from './spot-check.mjs';

export const USAGE = 'node scripts/eval/judge-findings.mjs <out> --model <Opus full id> [--concurrency 2] [--cases name,...] [--clean-only] [--budget-usd 1] [--timeout-minutes 10] [--claude claude] [--estimate] [--batched] [--dry-run]';

export function parseJudgeArguments(argv) {
  const options = { out: null, model: null, concurrency: 2, cases: null, cleanOnly: false, budgetUsd: 1, timeoutMinutes: 10, claude: 'claude', estimate: false, batched: false, dryRun: false };
  for (let at = 0; at < argv.length; at += 1) {
    const name = argv[at];
    if (name === '--clean-only') {
      options.cleanOnly = true;
      continue;
    }
    if (name === '--estimate' || name === '--batched' || name === '--dry-run') {
      options[name === '--dry-run' ? 'dryRun' : name.slice(2)] = true;
      continue;
    }
    if (!name.startsWith('--')) {
      if (options.out !== null) throw new Error(`a second output folder: ${name}`);
      options.out = name;
      continue;
    }
    const value = argv[at + 1];
    at += 1;
    if (value === undefined) throw new Error(`${name} needs a value`);
    if (name === '--model') options.model = value;
    else if (name === '--concurrency') options.concurrency = Number(value);
    else if (name === '--cases') options.cases = value.split(',').filter(Boolean);
    else if (name === '--budget-usd') options.budgetUsd = Number(value);
    else if (name === '--timeout-minutes') options.timeoutMinutes = Number(value);
    else if (name === '--claude') options.claude = value;
    else throw new Error(`unknown argument ${name}`);
  }
  if (options.out === null) throw new Error('no output folder');
  if (!isOpus(options.model)) throw new Error('--model takes an Opus model by its full id, never an alias');
  if (!Number.isInteger(options.concurrency) || options.concurrency < 1) throw new Error('--concurrency takes a whole number of at least 1');
  if (!(options.budgetUsd > 0) || !(options.timeoutMinutes > 0)) throw new Error('--budget-usd and --timeout-minutes take a positive number');
  return options;
}

// ===== an eval's output, as the judges read it =====

// What the judges are given of an eval's output: its manifest, the record
// of each planned unit there is, each pinned key as read now (refused when
// it is not the key the manifest pins) and each keyed case's frozen copy
// (refused when it is not the case the manifest pins).
export function loadEval(out, root = repo) {
  const manifest = JSON.parse(readFileSync(join(out, 'manifest.json'), 'utf8'));
  if (!Array.isArray(manifest.units)) throw new Error(`${join(out, 'manifest.json')} plans no unit: the run stage has not run`);
  const records = [];
  for (const unit of manifest.units) {
    const read = readPlannedRecord(out, manifest, unit);
    if (read.state === 'damaged') throw new Error(`${join(unit.dir, 'record.json')} is damaged (${read.why}): run the run stage again before judging`);
    if (read.state === 'ok') records.push({ unit, record: read.value });
  }
  const keys = (manifest.keys ?? []).map(({ path, sha256: pinned }) => {
    const bytes = readFileSync(join(root, path));
    if (sha256(bytes) !== pinned) throw new Error(`${path} is not the key the manifest pins`);
    return { path, sha256: pinned, key: JSON.parse(bytes.toString('utf8')) };
  });
  const cases = new Map();
  for (const { case: path } of manifest.keys ?? []) {
    const entry = manifest.cases.find((one) => one.path === path);
    if (!entry) throw new Error(`the manifest pins a key for ${path} and does not run that case`);
    const bytes = readFileSync(join(out, entry.copy, basename(entry.path)));
    if (sha256(bytes) !== entry.sha256) throw new Error(`the frozen copy of ${path} is not the case the manifest pins`);
    cases.set(path, { sha256: entry.sha256, xmi: bytes.toString('utf8') });
  }
  return { manifest, records, keys, cases };
}

// The judging of an eval's output: its manifest and each record by item id
// and judge; null when nothing was judged. A record that does not read is
// left out, so its finding is judged again, and the score counts it as not
// judged.
export function readJudging(out) {
  const folder = join(out, JUDGING_FOLDER);
  const manifest = readJsonSafe(join(folder, 'manifest.json'));
  if (manifest.state === 'missing') return null;
  if (manifest.state === 'damaged') return { manifest: null, records: new Map() };
  return { manifest: manifest.value, records: readJudgeRecords(folder) };
}

function readJudgeRecords(folder) {
  const records = new Map();
  const findings = join(folder, 'findings');
  if (!existsSync(findings)) return records;
  for (const name of readdirSync(findings)) {
    const match = /^([0-9a-f]+)\.judge(\d+)\.json$/.exec(name);
    if (!match) continue;
    const read = readJsonSafe(join(findings, name));
    if (read.state !== 'ok') continue;
    if (!records.has(match[1])) records.set(match[1], {});
    records.get(match[1])[Number(match[2])] = read.value;
  }
  return records;
}

// The judging's manifest: written first, then compared with each later
// start. A start with another model, system prompt or catalogue is refused.
export function judgingManifest({ model, system, claudeCode, dryRun = false, date = new Date().toISOString() }) {
  return { format: JUDGING_FORMAT, version: JUDGING_VERSION, date, model, mode: system.mode ?? 'per-finding', ...(dryRun ? { dryRun: true } : {}), judges: 2, tieBreaker: TIE_BREAKER, systemSha256: system.sha256, catalogueVersion: system.catalogueVersion, catalogueSha256: system.catalogueSha256, catalogue: WRITTEN_PROFILES, claudeCodeVersion: claudeCode };
}

export function manifestDifference(pinned, asked) {
  if (!validJudgingManifest(pinned)) return 'the judging manifest is damaged or of another version';
  if ((pinned.dryRun === true) !== (asked.dryRun === true)) return `the judging is ${pinned.dryRun ? 'a dry run' : 'real'}, and this start ${asked.dryRun ? 'a dry run' : 'real'}`;
  if (modeOf(pinned) !== modeOf(asked)) return `the judging pins the ${modeOf(pinned)} mode, and this start asks for ${modeOf(asked)}`;
  for (const field of ['model', 'systemSha256', 'catalogueSha256']) if (pinned[field] !== asked[field]) return `the judging pins ${field} ${pinned[field]}, and this start gives ${asked[field]}`;
  return null;
}

// The maintainer's spot-check pack (spot-check.mjs), written beside the
// judges' records: spot-check.html and spot-check.json. Returns the page's
// path. `keys` [{ key }] and `cases` a Map of case path to { xmi }.
export function writeSpotCheck(folder, { score, cases, keys, seed, note = '' }) {
  const picks = spotCheckPicks(score, { seed });
  const page = join(folder, 'spot-check.html');
  writeTextAtomic(page, spotCheckHtml({ picks, cases, keys: new Map(keys.map(({ key }) => [key.case, key])), title: 'Review eval: the spot check of the judges', note }));
  writeJsonAtomic(join(folder, 'spot-check.json'), { about: 'Which side, run and finding each item of spot-check.html is.', items: spotCheckIndex(picks) });
  return page;
}


// ===== batched judging =====

// One batch judged: `ask(items, attempt)` runs one session on the batch of
// `items` and gives { ran, summary, text, stopped }. Its answer is read
// whole (batchAnswers); the findings it leaves without a ruling in the
// form asked, all of them when it is malformed, are asked again once, in a
// batch of their own. Returns one record per finding, as judgeRecord makes
// them: judged, or no judgement with why (the score fails closed on it).
// `prompt(items)` is batchPrompt with the titles; `onPrompt(sha, text)`
// keeps each batch's prompt beside the records.
export async function judgeBatch({ batch, pin, catalogueVersion, ask, prompt, onPrompt = () => {}, retries = 1 }) {
  const records = new Map();
  let left = batch.items;
  let sessions = 0;
  for (let attempt = 1; attempt <= 1 + retries && left.length; attempt += 1) {
    const text = prompt(left);
    const sha = sha256(text);
    onPrompt(sha, text);
    const result = await ask(left, attempt, text);
    sessions += 1;
    const read = result.stopped ? { answers: new Map(), failed: left.map((item) => item.id), malformed: null } : batchAnswers(result.summary.final?.result ?? result.text ?? '', left);
    const last = attempt === 1 + retries || result.stopped;
    // A session that failed itself (timed out, did not start, exited in an
    // error) says so in judgeRecord's own words.
    const sessionFailed = result.ran.timedOut || result.ran.spawnError || result.ran.exitCode !== 0;
    const failedNow = [];
    left.forEach((item, at) => {
      const info = { sha256: sha, size: left.length, label: `F${at + 1}`, attempt };
      const answer = read.answers.get(item.id) ?? null;
      if (answer) records.set(item.id, judgeRecord({ item, judge: batch.judge, pin, catalogueVersion, summary: result.summary, ran: result.ran, answer, text: '', batch: info }));
      else {
        failedNow.push(item);
        if (last) {
          const why = result.stopped || sessionFailed ? null : read.malformed ? `the batch answer is malformed (${read.malformed})` : 'the batch answer gave no ruling in the form asked for it';
          records.set(item.id, judgeRecord({ item, judge: batch.judge, pin, catalogueVersion, summary: result.summary, ran: result.ran, answer: null, text: result.summary.final?.result ?? result.text ?? '', stopped: result.stopped, batch: info, reason: why && attempt > 1 ? `${why}, after ${attempt - 1} retry` : why }));
        }
      }
    });
    if (result.stopped) break;
    left = failedNow;
  }
  return { records: batch.items.map((item) => records.get(item.id)), sessions };
}

// ===== main =====

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  let options;
  try {
    options = parseJudgeArguments(process.argv.slice(2));
  } catch (error) {
    console.error(`${error.message}\n${USAGE}`);
    process.exit(2);
  }
  if (inNightlyWindow()) {
    console.error('refused: not between 01:30 and 03:00, when the nightly runs');
    process.exit(1);
  }
  const out = resolve(options.out);
  const folder = join(out, JUDGING_FOLDER);
  let loaded;
  try {
    loaded = loadEval(out);
  } catch (error) {
    console.error(`refused: ${error.message}`);
    process.exit(1);
  }
  const system = judgeSystem(readFileSync(join(repo, WRITTEN_PROFILES)), { mode: options.batched ? 'batched' : 'per-finding' });
  const wanted = (path) => !options.cases || options.cases.some((name) => path.includes(`/${name}/`));
  const items = judgingItems({ records: loaded.records, keys: loaded.keys.filter(({ key }) => wanted(key.case)), cases: loaded.cases, titles: system.titles, cleanOnly: options.cleanOnly });
  if ((loaded.manifest.pins?.dryRun === true) !== options.dryRun) {
    console.error(`refused: the eval is ${loaded.manifest.pins?.dryRun ? 'a dry run, judged only with --dry-run' : 'real, never judged with --dry-run'}`);
    process.exit(1);
  }
  const version = options.dryRun ? 'dry-run' : claudeVersion(options.claude);
  const asked = judgingManifest({ model: options.model, system, claudeCode: version, dryRun: options.dryRun });
  const existing = readJudging(out);
  if (existing) {
    const differ = manifestDifference(existing.manifest, asked);
    if (differ) {
      console.error(`refused: ${differ}; judge into another output folder`);
      process.exit(1);
    }
  }
  const pin = pinOf(asked);
  const jobsNow = () => {
    const records = readJudging(out)?.records ?? new Map();
    return pendingJobs(items, (id, judge) => records.get(id)?.[judge], pin);
  };
  const first = jobsNow();
  if (options.cleanOnly) console.log('Sample only: findings on nodes marked clean in the pinned keys. Scoring still requires all findings.');
  const byQuestion = {};
  for (const item of items) byQuestion[item.question] = (byQuestion[item.question] ?? 0) + 1;
  const third = first.filter(({ judge }) => judge === TIE_BREAKER).length;
  const units = new Set(items.map((item) => item.unitDir)).size;
  console.log(
    options.batched
      ? `${items.length} finding(s) to judge (${Object.entries(byQuestion).map(([question, count]) => `${count} ${question}`).join(', ')}) in ${units} unit(s), batched: ${units * 2} session(s) of judges 1 and 2 and one of the third per unit with a split; ${batchesOf(first.filter(({ judge }) => judge !== TIE_BREAKER)).length} batch(es) of judges 1 and 2 and ${batchesOf(first.filter(({ judge }) => judge === TIE_BREAKER)).length} of the third still to run, each asked again once at most for the findings it leaves unjudged`
      : `${items.length} finding(s) to judge (${Object.entries(byQuestion).map(([question, count]) => `${count} ${question}`).join(', ')}), ${items.length * 2} session(s) of judges 1 and 2 and one of the third per split; ${first.length - third} of judges 1 and 2 and ${third} of the third still to run, and a third for each split they leave`,
  );
  if (options.estimate) process.exit(0);
  if (!existing) writeJsonAtomic(join(folder, 'manifest.json'), asked);
  const promptFolder = mkdtempSync(join(tmpdir(), 'review-eval-judging-'));
  const promptFile = join(promptFolder, 'system-prompt.md');
  writeFileSync(promptFile, system.prompt);
  const live = new Set();
  let stopped = null;
  let done = 0;
  let sessions = 0;
  const started = Date.now();
  const outcomes = {};
  // One judge's session on one prompt: { ran, summary, text, stopped }.
  // A dry run's session: the scripted judge's answers to what was asked,
  // in the form asked, with no model.
  const scripted = (items, judge) => {
    const text = options.batched ? JSON.stringify({ rulings: items.map((item, at) => ({ finding: batchLabel(at), ...scriptedAnswer(item, judge) })) }) : JSON.stringify(scriptedAnswer(items[0], judge));
    sessions += 1;
    return { ran: { exitCode: 0, timedOut: false, spawnError: null, seconds: 0 }, summary: { model: options.model, claudeCodeVersion: 'dry-run', billingSource: 'none', turns: 0, costUsd: 0, final: { result: text } }, text, stopped: null };
  };
  const session = async (prompt) => {
    const work = mkdtempSync(join(tmpdir(), 'review-eval-judge-'));
    try {
      const transcriptPath = join(work, 'transcript.jsonl');
      const ran = await runClaude({
        claudeCommand: options.claude,
        args: ['-p', prompt, '--model', options.model, '--system-prompt-file', promptFile, '--tools', '', '--strict-mcp-config', '--disable-slash-commands', '--setting-sources', 'project', '--no-session-persistence', '--max-budget-usd', String(options.budgetUsd), '--output-format', 'stream-json', '--verbose'],
        prompt,
        cwd: work,
        transcriptPath,
        stderrPath: join(work, 'stderr.log'),
        timeoutMinutes: options.timeoutMinutes,
        onSpawn: (child) => live.add(child),
        onClose: (child) => live.delete(child),
        onInit: (init, child) => {
          const billing = billingFailure({ model: init.model ?? null, claudeCodeVersion: init.claude_code_version ?? null, billingSource: billingSourceLabel(init.apiKeySource) });
          const wrong = billing ?? (init.model !== options.model ? `a judge ran on ${init.model}, not ${options.model}` : null);
          if (wrong) {
            stopped = wrong;
            for (const one of live) killTree(one);
            killTree(child);
          }
        },
      });
      sessions += 1;
      const summary = summarizeTranscript(readTranscript(transcriptPath));
      return { ran, summary, text: summary.final?.result ?? '', stopped };
    } finally {
      rmSync(work, { recursive: true, force: true });
    }
  };
  const progress = (count) => {
    done += count;
    if (done % 20 < count || done === count) console.log(`${done} finding judgement(s) written, ${sessions} session(s), ${Math.round((Date.now() - started) / 60000)} min`);
  };
  // Judges 1 and 2, then the third on the splits they leave: a second round
  // of the jobs left, which also takes again a session that failed.
  for (let round = 1; round <= 2 && !stopped && !inNightlyWindow(); round += 1) {
    const jobs = round === 1 ? first : jobsNow();
    if (!jobs.length) break;
    if (round === 2) console.log(`${jobs.filter(({ judge }) => judge === TIE_BREAKER).length} split(s) for the third judge, ${jobs.filter(({ judge }) => judge !== TIE_BREAKER).length} judgement(s) of judges 1 and 2 again`);
    done = 0;
    const work = options.batched ? batchesOf(jobs) : jobs;
    const results = await runPool(
      work,
      options.concurrency,
      async (job) => {
        if (options.batched) {
          const judged = await judgeBatch({
            batch: job,
            pin,
            catalogueVersion: system.catalogueVersion,
            prompt: (items) => batchPrompt(items, { titles: system.titles }),
            onPrompt: (sha, text) => writeTextAtomic(join(folder, 'batches', `${sha}.txt`), text),
            ask: (items, _attempt, text) => (options.dryRun ? scripted(items, job.judge) : session(text)),
          });
          for (const record of judged.records) writeJsonAtomic(join(folder, 'findings', recordName(record.item, record.judge)), record);
          progress(judged.records.length);
          return judged.records.map((record) => record.outcome);
        }
        const { item, judge } = job;
        const result = options.dryRun ? scripted([item], judge) : await session(item.prompt);
        const answer = stopped ? null : judgeAnswer(result.text, item);
        const record = judgeRecord({ item, judge, pin, catalogueVersion: system.catalogueVersion, summary: result.summary, ran: result.ran, answer, text: result.text, stopped });
        writeJsonAtomic(join(folder, 'findings', recordName(item.id, judge)), record);
        progress(1);
        return [record.outcome];
      },
      () => stopped !== null || inNightlyWindow(),
    );
    for (const { value, error } of results) {
      for (const outcome of error ? [`error: ${error.message ?? error}`] : (value ?? [])) outcomes[outcome] = (outcomes[outcome] ?? 0) + 1;
    }
  }
  rmSync(promptFolder, { recursive: true, force: true });
  console.log(`judgements: ${JSON.stringify(outcomes)}; ${sessions} session(s), ${Math.round((Date.now() - started) / 60000)} min`);
  if (stopped) {
    console.error(`stopped: ${stopped}`);
    process.exit(1);
  }
  const left = jobsNow().length;
  if (left) {
    console.error(`${left} judge session(s) still to run${inNightlyWindow() ? ': stopped for the nightly; start again after 03:00' : ''}`);
    process.exit(1);
  }
  process.exit(0);
}
