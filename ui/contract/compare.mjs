// Compares what the two runtimes said (run.mjs), and fails naming the first
// calls they answered differently:
//
//   node ui/contract/compare.mjs <web.json> <desktop.json>
//
// Where they differ on purpose is in differences.mjs, with why; one that no
// longer differs fails too.

import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
import { MEMBERS, NOT_ASKED } from './differences.mjs';

const SHOWN = 12;
const short = (value) => {
  const text = value === undefined ? '(nothing)' : JSON.stringify(value);
  return text.length > 300 ? `${text.slice(0, 300)}…` : text;
};

/** The same place on the diagram: the last digits of a drawn curve come from
 *  each target's own maths library, and one may land on a whole number. Two
 *  whole numbers, revisions or counts, are the same or not. */
const alike = (a, b) => typeof a === 'number' && typeof b === 'number' && !(Number.isInteger(a) && Number.isInteger(b)) && Math.abs(a - b) < 0.001;

/** Where `a` and `b` first differ, as a path, or null. */
export function firstDifference(a, b, path = '') {
  if (Object.is(a, b) || alike(a, b)) return null;
  const nested = (value) => value !== null && typeof value === 'object';
  if (!nested(a) || !nested(b) || Array.isArray(a) !== Array.isArray(b)) return { path, a, b };
  for (const key of new Set([...Object.keys(a), ...Object.keys(b)])) {
    const found = firstDifference(a[key], b[key], `${path}/${key}`);
    if (found) return found;
  }
  return null;
}

/** What is wrong between the two, a line each. */
export function compare(web, desktop, { members = MEMBERS, notAsked = NOT_ASKED } = {}) {
  const wrong = [];

  // How each serves each member of the core.
  const unusedMembers = new Set(Object.keys(members));
  for (const name of new Set([...Object.keys(web.members), ...Object.keys(desktop.members)])) {
    const [inWeb, inDesktop] = [web.members[name], desktop.members[name]];
    if (inWeb === inDesktop) continue;
    unusedMembers.delete(name);
    const known = members[name];
    if (!known) wrong.push(`core.${name}: ${inWeb} in the browser, ${inDesktop} on the desktop`);
    else if (known.web !== inWeb || known.desktop !== inDesktop) wrong.push(`core.${name}: ${inWeb} in the browser, ${inDesktop} on the desktop, not as differences.mjs says`);
  }
  for (const name of unusedMembers) wrong.push(`core.${name}: the same on both, or gone, yet in MEMBERS of differences.mjs`);

  // Every answer, call by call.
  for (let at = 0; at < Math.max(web.said.length, desktop.said.length); at += 1) {
    const [a, b] = [web.said[at], desktop.said[at]];
    const { part, call, asked } = a ?? b;
    const which = `call ${at + 1}, ${part}: ${call}(${asked.map(short).join(', ')})`;
    if (firstDifference(a && { call: a.call, asked: a.asked }, b && { call: b.call, asked: b.asked })) {
      wrong.push(`${which}
    asked otherwise from here on, as an answer before it differed`);
      break;
    }
    const found = firstDifference(a.answer, b.answer);
    if (found) wrong.push(`${which}
    at ${found.path || 'the answer'}
    browser: ${short(found.a)}
    desktop: ${short(found.b)}`);
  }

  // What each save left, byte for byte.
  const file = firstDifference(web.files, desktop.files);
  if (file) wrong.push(`the files saved, at ${file.path}\n    browser: ${short(file.a)}\n    desktop: ${short(file.b)}`);

  // Every call the core has was made, or is known not to be.
  const called = new Set(web.said.map((each) => each.call));
  const unusedNotAsked = new Set(Object.keys(notAsked));
  for (const [name, kind] of Object.entries(web.members)) {
    if (kind !== 'function' || desktop.members[name] !== 'function') continue;
    if (called.has(name)) continue;
    if (unusedNotAsked.delete(name)) continue;
    wrong.push(`core.${name}: served by both and never asked: add it to steps.ts, or to NOT_ASKED of differences.mjs with why`);
  }
  for (const name of unusedNotAsked) wrong.push(`core.${name}: asked, or gone, yet in NOT_ASKED of differences.mjs`);
  return wrong;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const [web, desktop] = process.argv.slice(2).map((path) => JSON.parse(readFileSync(path, 'utf8')));
  const wrong = compare(web, desktop);
  for (const each of wrong.slice(0, SHOWN)) console.error(`- ${each}`);
  if (wrong.length > SHOWN) console.error(`… and ${wrong.length - SHOWN} more`);
  if (wrong.length > 0) process.exit(1);
  console.log(`${web.said.length} calls answered alike, ${Object.keys(web.files).length} files saved alike`);
}
