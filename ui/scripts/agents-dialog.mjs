// The Agents dialog, opened from its menu as the user would: for the scripts
// that drive the real desktop application (#1922). ui/e2e/agents.spec.ts
// opens it with this too, in CI, so the test fails when the item moves.

/** Opens Review ▸ Agents… in `page`, and answers its dialog. */
export async function openAgentsDialog(page) {
  await page.getByRole('menuitem', { name: 'Review', exact: true }).click();
  await page.getByRole('menu', { name: 'Review' }).getByRole('menuitem', { name: 'Agents…' }).click();
  return page.getByRole('dialog', { name: 'Agents (MCP)' });
}

/** The dialog's checkbox that turns agents on: by its name, as the desktop's dialog has another. */
export const agentsBox = (dialog) => dialog.getByRole('checkbox', { name: 'Let my agents reach this case' });
