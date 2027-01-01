import { beforeEach, expect, it, vi } from 'vitest';

const invoke = vi.hoisted(() => vi.fn(async () => ({ result: 'cancelled' })));
vi.mock('@tauri-apps/api/core', () => ({ invoke, isTauri: () => true }));
vi.mock('@tauri-apps/api/event', () => ({ listen: async () => () => undefined }));

import { createTauriCore } from './tauriCore';

beforeEach(() => invoke.mockClear());

it('tells the desktop which revision of the case an export was made of (#1823)', async () => {
  const none = new Uint8Array();
  const core = await createTauriCore({ sansRegular: none, sansSemiBold: none, japaneseRegular: none, japaneseSemiBold: none, monoRegular: none }, 'en');
  await core.saveReviewMarkdown('case.sacm', 7, 'review');
  await core.saveFindings('case.sacm', 8, 'findings', 'csv');
  await core.saveClaimsEvidence('case.sacm', 9, 'claims');
  expect(invoke.mock.calls.slice(-3)).toEqual([
    ['save_review_markdown', { text: 'review', revision: 7 }],
    ['save_findings', { text: 'findings', revision: 8, format: 'csv' }],
    ['save_claims_evidence', { text: 'claims', revision: 9 }],
  ]);
});
