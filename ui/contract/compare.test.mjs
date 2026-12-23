// The comparison notices a runtime that answers otherwise.
import assert from 'node:assert/strict';
import test from 'node:test';
import { compare } from './compare.mjs';

const said = (call, asked, answer) => ({ part: 'edits', call, asked, answer });
const transcript = (over = {}) => ({
  members: { add: 'function', undo: 'function', saveAs: 'null' },
  said: [said('add', ['G1', 'goal', 3], { result: 'applied', revision: 4, element: 'G2' }), said('undo', [], { result: 'applied', revision: 5 })],
  files: { 'case.sacm.xmi': '<case/>' },
  ...over,
});
const none = { members: {}, notAsked: {} };

test('two runtimes that answer alike pass', () => {
  assert.deepEqual(compare(transcript(), transcript(), none), []);
});

test('an answer that differs is named by its call, what was asked and where', () => {
  const other = transcript();
  other.said[0].answer.element = null;
  const [wrong, ...rest] = compare(transcript(), other, none);
  assert.deepEqual(rest, []);
  assert.match(wrong, /^call 1, edits: add\("G1", "goal", 3\)\n {4}at \/element\n {4}browser: "G2"\n {4}desktop: null$/);
});

test('a value missing on one side, a call asked otherwise and a call too few each fail', () => {
  const missing = transcript();
  delete missing.said[0].answer.element;
  assert.match(compare(transcript(), missing, none)[0], /desktop: \(nothing\)/);
  const otherwise = transcript();
  otherwise.said[1].asked = [1];
  assert.match(compare(transcript(), otherwise, none)[0], /asked otherwise from here on/);
  const few = transcript();
  few.said.pop();
  assert.match(compare(transcript(), few, none)[0], /call 2/);
});

test('a place differs by a thousandth of a pixel or more, two whole numbers by anything', () => {
  const at = (height) => transcript({ members: { diagram: 'function' }, said: [said('diagram', [], { height })] });
  assert.deepEqual(compare(at(98.67961), at(98.67963), none), []);
  assert.equal(compare(at(98.671), at(98.673), none).length, 1);
  assert.deepEqual(compare(at(120), at(119.99999999999999), none), []);
  assert.equal(compare(at(98), at(99), none).length, 1);
});

test('a file saved otherwise fails', () => {
  assert.match(compare(transcript(), transcript({ files: { 'case.sacm.xmi': '<other/>' } }), none)[0], /the files saved, at \/case\.sacm\.xmi/);
});

test('a member served by one alone fails until it is listed, and one listed fails once they agree', () => {
  const other = transcript({ members: { add: 'function', undo: 'function', saveAs: 'function' } });
  assert.match(compare(transcript(), other, none)[0], /core\.saveAs: null in the browser, function on the desktop/);
  const listed = { members: { saveAs: { web: 'null', desktop: 'function' } }, notAsked: {} };
  assert.deepEqual(compare(transcript(), other, listed), []);
  assert.match(compare(transcript(), transcript(), listed)[0], /yet in MEMBERS/);
});

test('a call both serve and none asked fails until it is listed', () => {
  const members = { add: 'function', undo: 'function', saveAs: 'null', redo: 'function' };
  const [a, b] = [transcript({ members }), transcript({ members })];
  assert.match(compare(a, b, none)[0], /core\.redo: served by both and never asked/);
  assert.deepEqual(compare(a, b, { members: {}, notAsked: { redo: 'why' } }), []);
  assert.match(compare(transcript(), transcript(), { members: {}, notAsked: { undo: 'why' } })[0], /yet in NOT_ASKED/);
});
