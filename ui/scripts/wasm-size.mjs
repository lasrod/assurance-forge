// The most the core's WebAssembly may weigh (#2026): it is most of what a
// first visit downloads, and it had grown from 9.85 MB in 0.10.0 to 10.83 MB
// on 1 January 2027, seen by no one. `pnpm wasm` (scripts/wasm.mjs)
// checks it: in CI a core over the limit fails, elsewhere it is said.
//
// A change that needs more raises CORE_LIMIT in its own pull request, where
// it is seen: to the new size and some 3% above it, so the next small change
// does not have to.

/** In bytes, as the file is, before any compression. */
export const CORE_LIMIT = 9_200_000;

const MB = (bytes) => `${(bytes / 1e6).toFixed(2)} MB`;

/** What to say of a core of `size` bytes, and whether it is within the limit. */
export function coreSize(size, limit = CORE_LIMIT) {
  if (size <= limit) return { within: true, text: `the core is ${MB(size)}, within its limit of ${MB(limit)}` };
  return { within: false, text: `the core is ${MB(size)} (${size} bytes), over its limit of ${MB(limit)}: make it smaller, or raise CORE_LIMIT in ui/scripts/wasm-size.mjs and say why` };
}
