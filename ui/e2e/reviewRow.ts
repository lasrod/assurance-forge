// A row of the Review tab's list by its item's id (#1031). A proposal's row
// is named by its id and summary, as shown; a finding's by its id, heard
// and not shown, then its problem's first sentence (#1104); its id leads
// the marks of its second line, shown but not heard there again (#1117).

import { expect, type Locator, type Page } from '@playwright/test';

/** The option of the item `id` (`F1`, `P2`) in `scope`. */
export function reviewRow(scope: Page | Locator, id: string): Locator {
  return scope.getByRole('option', { name: new RegExp(`^${id}(?: · |: ?|： ?)`) });
}

/** What a row says, for a list's order: a finding's id and marks, a proposal's label. */
export function rowMarks(rows: Locator): Promise<string[]> {
  return rows.evaluateAll((options) =>
    options.map((option) => {
      const described = option.getAttribute('aria-describedby');
      const description = described ? document.getElementById(described)?.textContent : null;
      return description ?? option.textContent ?? '';
    }),
  );
}

/**
 * The banner follows history, which can run ahead of both the diagram
 * and Review (#1744). Even matching revisions can both be the old one.
 * Wait for the selected proposal's own heading before using its actions.
 */
export async function reviewReady(page: Page, id: string) {
  const title = page.getByTestId('review-proposal').getByRole('heading', { level: 3 });
  await expect(title).toContainText(new RegExp(`^(?:Proposal ${id} previewing|提案 ${id} プレビュー中)`));
}
