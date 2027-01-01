import assert from 'node:assert/strict';
import { test } from 'node:test';
import { CORE_LIMIT, coreSize } from './wasm-size.mjs';

test('a core over the limit by one byte is over it, and is told what to do (#2026)', () => {
  assert.equal(coreSize(CORE_LIMIT).within, true);
  const over = coreSize(CORE_LIMIT + 1);
  assert.equal(over.within, false);
  assert.match(over.text, /CORE_LIMIT/);
});
