// The rule `af/boundaries` fires on what it is for, through the
// configuration `pnpm check` lints with, and holds no exception that is not
// needed (#1493).
import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { ESLint } from 'eslint';
import { exceptions } from './boundaries.js';

const ui = fileURLToPath(new URL('..', import.meta.url));
const src = join(ui, 'src');
const eslint = new ESLint({ cwd: ui });

/** What the rule says of `text` as the file `file` under src/. */
async function said(file, text) {
  const [result] = await eslint.lintText(text, { filePath: join(src, file) });
  const failed = result.messages.find((message) => message.fatal);
  assert.equal(failed, undefined, `setup: ${file} is read`);
  return result.messages.filter((message) => message.ruleId === 'af/boundaries').map((message) => message.message);
}

test('an import across a boundary is refused, and says what to do', async () => {
  for (const [file, text, says] of [
    ['panels/X.tsx', "import { Button } from '@assurance-forge/datum-react';", /only design\/ may/],
    ['panels/X.tsx', "import { X } from 'lucide-react';", /only design\/ may/],
    ['review/x.ts', "import { invoke } from '@tauri-apps/api/core';", /only core\/tauriCore\.ts may/],
    ['core/wasmCore.ts', "import { invoke } from '@tauri-apps/api/core';", /only core\/tauriCore\.ts may/],
    ['review/x.ts', "import axios from 'axios';", /not one the interface uses/],
    ['review/x.ts', "import init from '../wasm/af_wasm';", /loaded by core\/ alone/],
    ['review/x.ts', "import type { Core } from '../wasm/af_wasm';", /loaded by core\/ alone/],
    ['review/x.ts', "import { createWasmCore } from '../core/wasmCore';", /ask the core through Core\.ts/],
    ['review/x.ts', "const core = import('../core/wasmCore');", /ask the core through Core\.ts/],
    ['review/x.ts', "export { createTauriCore } from '../core/tauriCore';", /ask the core through Core\.ts/],
    ['review/x.ts', "import { useDocument } from '../useDocument';", /above every feature/],
    ['shared/x.ts', "import { a } from '../review/findings';", /shared\/ stands under the features/],
    ['core/x.ts', "import { t } from '../i18n/messages';", /imports no other folder/],
    ['canvas/x.ts', "export * from '../panels/terms';", /canvas\/ stands under the features/],
    ['viewer/x.ts', "import { Dialog } from '../design';", /viewer\/ stands under the features/],
    ['viewer/x.ts', "import { draw } from '../canvas/draw';", /viewer\/ stands under the features/],
  ]) {
    const messages = await said(file, text);
    assert.equal(messages.length, 1, `${file}: ${text}`);
    assert.match(messages[0], says);
  }
});

test('what is outside the page is used in core/ alone', async () => {
  for (const text of ["void fetch('/x');", "void window.fetch('/x');", "globalThis['fetch']('/x');", "new WebSocket('ws://x');", "indexedDB.open('x');", "new Worker('x');"]) {
    const messages = await said('review/x.ts', text);
    assert.equal(messages.length, 1, text);
    assert.match(messages[0], /reached through the core/);
    assert.deepEqual(await said('core/x.ts', text), [], text);
  }
});

test('what is within the boundaries passes', async () => {
  for (const [file, text] of [
    ['design/x.ts', "import { Button } from '@assurance-forge/datum-react';"],
    ['core/tauriCore.ts', "import { invoke } from '@tauri-apps/api/core';"],
    ['core/wasm.worker.ts', "import init from '../wasm/af_wasm';"],
    ['panels/x.ts', "import { a } from '../review/findings'; import { t } from '../i18n/messages';"],
    // A type is no code: a part may be handed the workspace's state.
    ['shared/x.ts', "import type { DocumentState } from '../useDocument';"],
    ['shared/x.ts', "import { type DocumentState } from '../useDocument';"],
    // A name of its own, not the browser's.
    ['review/x.ts', 'export function x(fetch: () => void) { fetch(); }'],
  ]) {
    assert.deepEqual(await said(file, text), [], `${file}: ${text}`);
  }
});

test('each exception is needed, and says why', async () => {
  const all = exceptions.splice(0);
  try {
    for (const { file, names, why } of all) {
      assert.notEqual(why, '', file);
      const messages = await said(file, readFileSync(join(src, file), 'utf8'));
      assert.ok(
        messages.some((message) => message.includes(`may not import ${names}:`) || message.includes(`may not use ${names}:`)),
        `${file} no longer needs its exception for ${names}: remove it`,
      );
    }
  } finally {
    exceptions.push(...all);
  }
});

test("DATUM's styles come in through design/ too", () => {
  const styles = readdirSync(src, { recursive: true }).map((file) => file.replaceAll('\\', '/')).filter((file) => file.endsWith('.css'));
  assert.ok(styles.includes('app.css'), 'setup: the styles are found');
  for (const file of styles.filter((file) => !file.startsWith('design/'))) {
    assert.doesNotMatch(readFileSync(join(src, file), 'utf8'), /@import[^;]*@assurance-forge\//, file);
  }
});
