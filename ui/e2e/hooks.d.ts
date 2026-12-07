// The hooks an e2e build puts on `window` (src/testHook.ts, and
// src/core/fakeAgents.ts for the agents' link), as the specs read them in
// `page.evaluate`: importing the two modules brings in their `declare global`.
import type {} from '../src/testHook';
import type {} from '../src/core/fakeAgents';
