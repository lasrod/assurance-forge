// The commands of the core rebuild as the gestures a user makes (step 2 of
// docs/roadmap/rebuild-testing.md): each command of the plan is a menu item,
// a click, a field typed in Element Properties, a dialog filled. The driver
// is given a command by the ids the core made; the interface runs the same
// core, so a gesture that makes an element of another id, or another number
// of undo steps, has issued something else than the command, and fails here.
//
// A command a case offers no gesture for is in NOT_IN_A_CASE with why: a case
// that needs it is not driven, and rebuild.spec.ts fails on a command with no
// gesture at all.

import { errors, expect, type Locator, type Page } from '@playwright/test';
import { clickable, middle, toPage, zoomInOn, type Point, type Rect } from './canvasPoint';
import { languageRadio, showLanguage } from './language-switch';
import { subItem } from './patterns';
import { wait } from './waits';

/** A command as it serializes: its kind, and what it holds. */
export type Command = { command: string } & Record<string, unknown>;

/** A step of the script `af-rebuild`'s example `gestures` answers (crates/af-rebuild/src/gestures.rs). */
export interface Step {
  construct: string;
  command: Command;
  outcome: { is: 'ran'; changed: boolean } | { is: 'refused'; code: string } | { is: 'blocked'; by: string };
  made: string | null;
}

export interface Script {
  pattern: boolean;
  second: string | null;
  /** The one module and the one Goal it starts with. */
  module: string;
  goal: string;
  steps: Step[];
  unplanned: string[];
  /** How many edits undo takes back at most. */
  history: number;
  started: string;
  rebuilt: string;
}

const PATTERN_ALONE = 'a case offers only to take it away (W65): it is made in a pattern file';

/** The commands of the plan the pattern editor alone has a gesture for, each with why. */
export const NOT_IN_A_CASE: Record<string, string> = {
  setMultiplicity: PATTERN_ALONE,
  setUninstantiated: PATTERN_ALONE,
};

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const revision = (page: Page) => page.evaluate(() => window.__assuranceForge?.revision ?? null);

/** The kinds a node's menu holds on its first level; the others are under Add ▸ (#1450). */
const FIRST = ['Goal', 'Strategy', 'Solution', 'Context'];

/** What has to be drawn at least this big, in CSS px each way, before it is pressed. */
const PRESSED = 6;

/** The commands that make what the Glossary tab lists, each with the kind of its row. */
const GLOSSARY: Record<string, 'p' | 't' | 'c'> = { addGlossary: 'p', addTerm: 't', declareParameter: 't', addCategory: 'c' };

export class Gestures {
  /** The module each node made is in, to show it before it is pressed. */
  private readonly moduleOf = new Map<string, string>();
  /** How many argument packages the case has: with one, it is drawn whole. */
  private modules = 1;
  /** The undo steps the gestures have made: one for each command that changed the case, and those a gesture says it takes more. */
  steps = 0;

  constructor(
    private readonly page: Page,
    private readonly script: Script,
  ) {}

  /** From the welcome page: the empty case or pattern the script starts from, its second language chosen. */
  async start(): Promise<void> {
    const { page } = this;
    await page.getByTestId('welcome').getByRole('button', { name: this.script.pattern ? 'New pattern…' : 'New case', exact: true }).click();
    // With the name, identifier and version the dialog is filled with; Pattern Properties sets the pattern's own.
    if (this.script.pattern) await this.dialog().getByTestId('pattern-confirm').click();
    // The first diagram waits for the measured faces.
    await page.waitForFunction(() => window.__assuranceForge?.diagram?.diagram.nodes.length === 1 && window.__assuranceForge.viewport !== null, undefined, { timeout: wait(15_000) });
    this.moduleOf.set(this.script.goal, this.script.module);
    if (this.script.second) await this.chooseSecond(this.script.second);
  }

  /** Makes the gesture of `step`, and holds it to what the command did: one undo step or none, and what it made drawn. */
  async do(step: Step): Promise<void> {
    const { command, outcome, construct } = step;
    if (outcome.is !== 'ran') throw new Error(`${construct}: not a step to make`);
    const gesture = this.gestures[command.command];
    if (!gesture) throw new Error(`${construct}: no gesture for ${command.command}`);
    const before = (await revision(this.page))!;
    const made = await gesture(command, outcome.changed).catch((error: unknown) => {
      throw new Error(`${construct} (${JSON.stringify(command)}): ${error instanceof Error ? error.message : String(error)}`, { cause: error });
    });
    const steps = made ?? (outcome.changed ? 1 : 0);
    if (steps > 0) await this.reached(before + steps, construct);
    expect(await revision(this.page), `${construct}: ${steps} undo steps`).toBe(before + steps);
    this.steps += steps;
    if (step.made) await this.made(step.made, command, construct);
  }

  /** Waits until the diagram shown is of `target`, or fails saying what the status line says. */
  private async reached(target: number, construct: string): Promise<void> {
    try {
      await this.page.waitForFunction((at) => (window.__assuranceForge?.revision ?? 0) >= at, target, { timeout: wait(5_000) });
    } catch {
      const said = await this.page.getByTestId('status').textContent();
      throw new Error(`${construct}: the gesture changed nothing; the status line says “${said ?? ''}”`);
    }
  }

  /** What a step made is there by the id the core gave it. */
  private async made(id: string, command: Command, construct: string): Promise<void> {
    if (command.command.startsWith('addModule') && command.command !== 'addModuleReference') {
      this.modules += 1;
      await this.row(id).waitFor();
      await this.shown(id);
      return;
    }
    if (command.command === 'addContractModule') {
      await this.row(id).waitFor();
      await this.shown(id);
      return;
    }
    const listed = GLOSSARY[command.command];
    if (listed) return this.listed(listed, id).waitFor();
    const drawn = await this.page.evaluate((made) => {
      const { diagram } = window.__assuranceForge!.diagram!;
      return diagram.nodes.some((node) => node.id === made) || diagram.edges.some((edge) => edge.acps.some((acp) => acp.claim === made));
    }, id);
    // A case drawn whole names no package: one of one module, or one whose
    // module shown an undo took away. What is added goes where its parent is.
    if (drawn) this.moduleOf.set(id, (await hook(this.page)).diagram!.package ?? this.moduleOf.get(String(command.parent)) ?? this.script.module);
    // An interface, a Resource or an Artifact is not drawn: the file saved is compared.
    else if (!['setPublic', 'setEvidenceLocation', 'setEvidenceArtifact'].includes(command.command)) {
      throw new Error(`${construct}: the core made ${id}, which the diagram does not draw after the gesture: it draws ${(await hook(this.page)).diagram!.diagram.nodes.map((node) => node.id).join(', ')}`);
    }
  }

  // --- What is shown -------------------------------------------------------

  private row(id: string): Locator {
    return this.page.locator(`.af-explorer [role="treeitem"][data-value="${id}"]`);
  }

  /** Waits until the diagram of the package `id` is the one drawn. */
  private async shown(id: string): Promise<void> {
    await this.page.waitForFunction((at) => window.__assuranceForge?.diagram?.package === at && window.__assuranceForge.viewport !== null, id, { timeout: wait(5_000) });
  }

  /** Shows the package `id` from its row in the Case Explorer. */
  private async show(id: string): Promise<void> {
    const at = (await hook(this.page)).diagram;
    if (at?.package === id && !at.architecture) return;
    await this.row(id).click();
    await this.shown(id);
  }

  /** Whether the diagram shown draws `id`, a node or an ACP's description. */
  private drawnHere(id: string): Promise<boolean> {
    return this.page.evaluate((at) => {
      const diagram = window.__assuranceForge!.diagram!.diagram;
      return diagram.nodes.some((node) => node.id === at) || diagram.edges.some((edge) => edge.relationship === at || edge.acps.some((acp) => acp.claim === at));
    }, id);
  }

  /** Shows a diagram that draws `id`: the one shown, or its module's. */
  private async showNode(id: string): Promise<void> {
    if (await this.drawnHere(id)) return;
    const module = this.moduleOf.get(id);
    // A line is in no list of what was made: it is looked for in each module.
    for (const each of module ? [module] : this.modules > 1 ? new Set([this.script.module, ...this.moduleOf.values()]) : []) {
      await this.show(each);
      if (await this.drawnHere(id)) return;
    }
    throw new Error(`${id} is not drawn in ${module ?? 'any module'}`);
  }

  /** The row in the Glossary tab of a glossary (`p`), a term (`t`, its first) or a category (`c`). */
  private listed(kind: 'p' | 't' | 'c', id: string): Locator {
    return this.page.getByTestId('glossary-list').locator(`[role="treeitem"]:is([data-value="${kind}:${id}"], [data-value^="${kind}:${id} "])`).first();
  }

  /** The Glossary tab open. */
  private async glossary(): Promise<Locator> {
    const panel = this.page.getByTestId('glossary-panel');
    if (!(await panel.isVisible())) await this.page.getByRole('button', { name: 'Glossary', exact: true }).click();
    return panel;
  }

  /** Selects a row of the Glossary tab, so that its fields are beside the list. */
  private async selectListed(kind: 'p' | 't' | 'c', id: string): Promise<void> {
    await this.glossary();
    const row = this.listed(kind, id);
    if ((await row.getAttribute('aria-selected')) !== 'true') await row.click();
    await expect(row).toHaveAttribute('aria-selected', 'true');
  }

  // --- The canvas ----------------------------------------------------------

  /** The point of `points`, in the diagram, that a press reaches: on the canvas, under nothing else. */
  private async reachable(points: Point[]): Promise<Point | null> {
    for (const point of points) {
      const at = await toPage(this.page, point);
      const free = await this.page.evaluate(({ x, y }) => document.elementFromPoint(x, y)?.matches('canvas.af-canvas, .af-canvas-host') ?? false, at);
      if (free) return at;
    }
    return null;
  }

  /** Brings `rect` in view, big enough to press, and answers a point of `points` to press, as a user zooms and fits. */
  private async pressable(rect: Rect, points: Point[], what: string): Promise<Point> {
    const { page } = this;
    // A popup said at a node goes with the next press; Escape would clear the selection too.
    const big = async () => {
      const { scale } = (await hook(page)).viewport!;
      return Math.max(rect.width, rect.height) * scale >= PRESSED;
    };
    if (await big()) {
      const at = await this.reachable(points);
      if (at) return at;
    }
    await page.locator('.af-canvas-host').focus();
    await page.keyboard.press('Shift+Digit1');
    await page.waitForTimeout(50);
    if (!(await big())) await zoomInOn(page, { ...rect, width: Math.max(rect.width, rect.height), height: Math.max(rect.width, rect.height) }, PRESSED);
    const at = await this.reachable(points);
    if (!at) throw new Error(`${what}: no point of it can be pressed`);
    return at;
  }

  private async nodePoint(id: string): Promise<Point> {
    await this.showNode(id);
    // The shape: a choice's bounds hold its label too, beside the diamond.
    const bounds = (await hook(this.page)).diagram!.diagram.nodes.find((node) => node.id === id)?.shape.rect;
    if (!bounds) throw new Error(`${id} is not a node drawn`);
    const at = middle(bounds);
    const points = [at, { x: bounds.x + bounds.width / 4, y: at.y }, { x: bounds.x + (3 * bounds.width) / 4, y: at.y }, { x: at.x, y: bounds.y + bounds.height / 4 }];
    const point = await this.pressable(bounds, points, id).catch(async (error: unknown) => {
      // Wider than the canvas fits at its smallest zoom: shown from its row in the Argument Navigator.
      const row = this.page.getByRole('tree', { name: 'Argument Navigator' }).locator(`[role="treeitem"][data-value="${id}"]`);
      if ((await row.count()) === 0) throw error;
      await row.click();
      await expect.poll(() => this.reachable(points), { message: `${id} shown from the Argument Navigator` }).not.toBeNull();
      return this.pressable(bounds, points, id);
    });
    await clickable(this.page, bounds, id);
    return point;
  }

  /** A point on the line `relationship` draws from `from` to `to`, clear of its ACPs and of the nodes and lines beside it. */
  private async linePoint(relationship: string, from?: string, to?: string): Promise<Point> {
    if (!(await this.drawnHere(relationship))) await this.showNode(from ?? relationship);
    const { diagram } = (await hook(this.page)).diagram!;
    const edge = diagram.edges.find((each) => each.relationship === relationship && (from === undefined || each.from === from) && (to === undefined || each.to === to));
    if (!edge) throw new Error(`the line ${relationship} ${from ?? ''}>${to ?? ''} is not drawn`);
    const points: { at: Point; clear: number }[] = [];
    const segments = (each: typeof edge) => each.points.slice(1).map((end, index) => [each.points[index]!, end] as const);
    const squares = diagram.edges.flatMap((each) => each.acps.map((acp) => acp.square));
    for (const [a, b] of segments(edge)) {
      for (const part of [0.2, 0.35, 0.5, 0.65, 0.8]) {
        const at = { x: a.x + (b.x - a.x) * part, y: a.y + (b.y - a.y) * part };
        // How far it is from what else a press would find.
        const boxes = [...diagram.nodes.map((node) => node.bounds), ...squares].map((box) =>
          Math.hypot(Math.max(box.x - at.x, 0, at.x - box.x - box.width), Math.max(box.y - at.y, 0, at.y - box.y - box.height)),
        );
        const lines = diagram.edges.filter((each) => each !== edge).flatMap((each) => segments(each).map(([c, d]) => toSegment(at, c, d)));
        points.push({ at, clear: Math.min(1_000, ...boxes, ...lines) });
      }
    }
    points.sort((a, b) => b.clear - a.clear);
    const best = points[0]!;
    // Big enough on screen that the press is on this line, not the one beside it.
    const around = Math.max(1, Math.min(best.clear, 20));
    const rect = { x: best.at.x - around, y: best.at.y - around, width: 2 * around, height: 2 * around };
    return this.pressable(rect, [best.at], `the line ${relationship}`);
  }

  /** Opens the menu at `at` by a right-click. */
  private async menuAt(at: Point): Promise<Locator> {
    await this.page.mouse.click(at.x, at.y, { button: 'right' });
    const menu = this.page.getByRole('menu').first();
    await menu.waitFor();
    return menu;
  }

  private async nodeMenu(id: string): Promise<Locator> {
    return this.menuAt(await this.nodePoint(id));
  }

  private async lineMenu(relationship: string, from: string, to: string): Promise<Locator> {
    const menu = await this.menuAt(await this.linePoint(relationship, from, to));
    await expect.poll(async () => (await hook(this.page)).selected, { message: `the line pressed is ${relationship} ${from}>${to}` }).toBe(`${relationship} ${from} ${to}`);
    return menu;
  }

  /** Shows Element Properties or Pattern Properties, tabs of one panel in a pattern file. */
  private async tab(name: 'Element' | 'Pattern'): Promise<void> {
    if (!this.script.pattern) return;
    const tab = this.page.getByRole('tab', { name, exact: true });
    if ((await tab.getAttribute('aria-selected')) !== 'true') await tab.click();
  }

  /** Selects the node, the ACP's description or the line `id`, so that Element Properties shows it. */
  private async select(id: string): Promise<void> {
    await this.tab('Element');
    const { page } = this;
    const selected = async () => (await hook(page)).selected?.split(' ')[0] === id;
    if (await selected()) return;
    await this.showNode(id);
    if (await selected()) return;
    const { diagram } = (await hook(page)).diagram!;
    const acp = diagram.edges.flatMap((edge) => edge.acps).find((each) => each.claim === id);
    const point = diagram.nodes.some((node) => node.id === id)
      ? await this.nodePoint(id)
      : acp
        ? await this.pressable(acp.square, [middle(acp.square)], id)
        : await this.linePoint(id);
    await page.mouse.click(point.x, point.y);
    await page.waitForFunction((at) => window.__assuranceForge?.selected?.split(' ')[0] === at, id, { timeout: wait(5_000) });
  }

  // --- Fields --------------------------------------------------------------

  /** Opens the section `name` of Element Properties, closed as a line's own in the file is at first. */
  private async openSection(name: string): Promise<void> {
    const heading = this.page.getByRole('heading', { name, exact: true }).getByRole('button', { name, exact: true });
    await heading.waitFor();
    if ((await heading.getAttribute('aria-expanded')) !== 'true') await heading.click();
  }

  /** Whether `language` is the case's second, not English. */
  private isSecond(language: unknown): boolean {
    const primary = (tag: string) => tag.toLowerCase().split('-')[0];
    return typeof language === 'string' && language !== '' && primary(language) !== 'en' && this.script.second !== null && primary(language) === primary(this.script.second);
  }

  /** Shows the texts of the panel in `language`, where they are in two. */
  private async inLanguage(language: unknown): Promise<'' | '-second'> {
    if (this.script.second === null) return '';
    const second = this.isSecond(language);
    const code = (second ? this.script.second : 'en').split('-')[0]!.toUpperCase();
    // One choice, on a switch in each panel: Element Properties', or in a pattern whose other tab is shown, that tab's or the Glossary's.
    if (!this.script.pattern) {
      if (!(await languageRadio(this.page, code).isChecked())) await showLanguage(this.page, code);
      return second ? '-second' : '';
    }
    const radio = this.page.locator('[data-testid$="language-switch"]:visible').first().getByRole('radio', { name: new RegExp(`^${code}\\b`) });
    if (!(await radio.isChecked())) await radio.check();
    return second ? '-second' : '';
  }

  /** Types `text` over what `field` holds and applies it with its key. */
  private async type(field: Locator, text: string, changed: boolean): Promise<void> {
    await field.fill(text);
    await field.press((await field.evaluate((at) => at.tagName)) === 'TEXTAREA' ? 'Control+Enter' : 'Enter');
    // Nothing to wait for but the field, which keeps what it held.
    if (!changed) await expect(field).toHaveValue(text);
  }

  /** The text `testId` in Element Properties, in `language`. */
  private async typeIn(testId: string, text: unknown, language: unknown, changed: boolean): Promise<void> {
    const side = await this.inLanguage(language);
    await this.type(this.page.getByTestId(`${testId}${side}`), String(text), changed);
  }

  /** A name holds one language: in another than the one shown, it is replaced (LG6). */
  private async typeName(testId: string, text: unknown, language: unknown, changed: boolean): Promise<void> {
    await this.inLanguage(language);
    const field = this.page.getByTestId(testId);
    const replace = this.page.getByTestId(`${testId}-replace`);
    await field.or(replace).first().waitFor();
    if ((await field.count()) === 0) await replace.click();
    await this.type(field, String(text), changed);
  }

  /** Chooses the option `name` of the DATUM select in `box`. */
  private async option(box: Locator, name: string | RegExp): Promise<void> {
    await box.locator('button.datum-select').click();
    const listbox = this.page.getByRole('listbox').last();
    await listbox.getByRole('option', { name }).first().click();
    await expect(listbox).toBeHidden();
  }

  private readonly dialog = () => this.page.getByRole('dialog');

  private async fileItem(name: string): Promise<void> {
    await this.page.getByRole('menuitem', { name: 'File', exact: true }).click();
    await this.page.getByRole('menu', { name: 'File' }).getByRole('menuitem', { name, exact: true }).click();
  }

  private async chooseSecond(tag: string): Promise<void> {
    await this.fileItem('Add a second language…');
    const name = new Intl.DisplayNames(['en'], { type: 'language' }).of(tag)!;
    await this.option(this.page.getByTestId('second-language-choice'), new RegExp(`^${name}`));
    await this.page.getByTestId('second-language-confirm').click();
    await expect(this.dialog()).toBeHidden();
    // Element Properties shows the switch with a node; a pattern opens with none selected.
    if (!this.script.pattern) await expect(this.page.getByTestId('language-switch')).toBeVisible();
  }

  /** An item of the menu of `row` in the Case Explorer. */
  private async rowItem(row: Locator, name: string): Promise<void> {
    await row.click({ button: 'right' });
    await this.page.getByRole('menu').first().getByRole('menuitem', { name, exact: true }).click();
  }

  /** The dialog that names a module or the case. */
  private async named(name: unknown, language?: unknown): Promise<void> {
    if (language !== undefined && language !== null && this.script.second !== null) {
      const code = (this.isSecond(language) ? this.script.second : 'en') as string;
      const radio = this.dialog().getByRole('radio', { name: new Intl.DisplayNames(['en'], { type: 'language' }).of(code)! });
      if (!(await radio.isChecked())) await radio.check({ force: true });
    }
    await this.dialog().getByTestId('module-name').fill(String(name));
    await this.dialog().getByTestId('module-confirm').click();
    await expect(this.dialog()).toBeHidden();
  }

  /** Whether the join of an away element or a module reference is context, chosen where it can be. */
  private async joined(box: Locator, asContext: unknown): Promise<void> {
    if ((await box.count()) === 0) return;
    const radio = box.getByRole('radio', { name: asContext ? 'As context' : 'In support' });
    if (!(await radio.isChecked())) await radio.check({ force: true });
  }

  // --- The gestures --------------------------------------------------------

  /** Each command of the plan as its gesture, which answers its undo steps when they are not the command's. */
  readonly gestures: Record<string, (command: Command, changed: boolean) => Promise<void | number>> = {
    setText: async ({ element, field, text, language }, changed) => {
      await this.select(String(element));
      if (field === 'Identifier') await this.typeIn('element-identifier', text, 'none', changed);
      else if (field === 'Name') await this.typeName('element-name', text, language, changed);
      else if (field === 'Statement') {
        const line = (await hook(this.page)).selected?.includes(' ') ?? false;
        if (line) await this.openSection('SACM relationship');
        const choice = (await hook(this.page)).diagram!.diagram.nodes.some((node) => node.id === element && node.kind === 'choice');
        await this.typeIn(line ? 'line-description' : choice ? 'element-choice-label' : 'element-statement', text, language, changed);
      } else if (field === 'MultiplicityLabel') await this.typeIn('element-multiplicity-label', text, language, changed);
      else if (field === 'Participant') await this.typeIn('element-participant', text, language, changed);
      else throw new Error(`no gesture for a text of ${String(field)}`);
    },

    add: async ({ parent, kind, package: into }) => {
      const label = String(kind);
      if (parent === null) {
        if (into !== null && this.modules > 1) await this.show(String(into));
        const menu = await this.menuAt(await this.emptyPoint());
        await menu.getByRole('menuitem').first().waitFor();
        const item = menu.getByRole('menuitem', { name: `Add ${label}`, exact: true });
        if ((await item.count()) === 0) throw new Error(`the empty canvas offers no ${label} in a module with a top goal already`);
        await item.click();
        return;
      }
      const menu = await this.nodeMenu(String(parent));
      if (FIRST.includes(label)) await menu.getByRole('menuitem', { name: `Add ${label}`, exact: true }).click();
      else await (await subItem(menu, 'Add', label)).click();
    },

    remove: async ({ element }) => {
      const menu = await this.nodeMenu(String(element));
      await menu.getByRole('menuitem', { name: 'Remove', exact: true }).click();
    },

    connect: async ({ element, to, asContext }) => {
      const menu = await this.nodeMenu(String(element));
      await menu.getByRole('menuitem', { name: /^Connect to (another parent|Parent)…$/ }).click();
      await expect(this.page.locator('.af-move-banner')).toBeVisible();
      const point = await this.nodePoint(String(to));
      await this.page.mouse.click(point.x, point.y);
      // Asked where GSN allows either line (#1324); where one alone is allowed, that one is made.
      const question = this.page.getByRole('menu', { name: /^Join / });
      const banner = this.page.locator('.af-move-banner');
      await expect.poll(async () => (await question.isVisible()) || !(await banner.isVisible()), { message: 'the parent chosen' }).toBe(true);
      if (await question.isVisible()) await question.getByRole('menuitem', { name: asContext ? 'As context' : 'In support', exact: true }).click();
    },

    move: async ({ element, to }) => {
      if (to !== null) throw new Error('no gesture for a move under another node');
      const menu = await this.nodeMenu(String(element));
      await menu.getByRole('menuitem', { name: 'Move…', exact: true }).click();
      await this.page.locator('.af-move-banner').getByRole('button', { name: /to the top level$/ }).click();
    },

    addModule: async ({ name, beside }) => {
      if (beside !== null) throw new Error('no gesture for a module beside one named');
      // The file's New Module… goes beside the module shown (W57): with none
      // named, that is the first, which a module of modules may hold others beside.
      if (this.modules > 1) await this.show(this.script.module);
      await this.rowItem(this.page.locator('.af-explorer [role="treeitem"]').first(), 'New Module…');
      await this.named(name);
    },
    addModuleInside: async ({ inside, name }) => {
      const row = this.row(String(inside));
      await row.click({ button: 'right' });
      // On a module of modules, New Module… adds inside it (MX21 a).
      const menu = this.page.getByRole('menu').first();
      const within = menu.getByRole('menuitem', { name: 'New Module Inside…', exact: true });
      await ((await within.count()) > 0 ? within : menu.getByRole('menuitem', { name: 'New Module…', exact: true })).click();
      await this.named(name);
    },
    renameModule: async ({ element, name }) => {
      await this.rowItem(this.row(String(element)), 'Rename Module…');
      await this.named(name);
    },
    setCaseName: async ({ element, name, language }) => {
      await this.rowItem(this.row(String(element)), 'Rename Case…');
      await this.named(name, language);
    },
    setPackageDescription: async ({ element, text, language }, changed) => {
      const { page } = this;
      await this.row(String(element)).click();
      const type = page.getByTestId('package-properties');
      if (!(await type.isVisible())) {
        await page.locator('.af-canvas-host').focus();
        await page.keyboard.press('Escape');
      }
      await type.waitFor();
      await this.typeIn('package-description', text, language, changed);
    },

    setPublic: async ({ element, public: on, module }) => {
      if (on !== true) throw new Error('no gesture for clearing a public mark');
      const id = String(element);
      if (module === undefined || module === null || module === this.moduleOf.get(id)) {
        const menu = await this.nodeMenu(id);
        await menu.getByRole('menuitem', { name: 'Make public', exact: true }).click();
        return;
      }
      // Promoted by a module around its own (W107): Public in, in Element Properties.
      await this.select(id);
      await this.page.getByTestId(`element-public-in-${String(module)}`).check({ force: true });
    },

    addContractModule: async ({ name, participants }) => {
      await this.rowItem(this.page.locator('.af-explorer [role="treeitem"]').first(), 'New Contract Module…');
      await this.dialog().getByTestId('contract-module-name').fill(String(name));
      for (const participant of participants as string[]) await this.dialog().getByTestId(`contract-module-participant-${participant}`).check({ force: true });
      await this.dialog().getByTestId('contract-module-confirm').click();
      await expect(this.dialog()).toBeHidden();
    },

    addAway: async ({ parent, kind, cites, asContext, module }) => {
      const id = String(parent);
      const label = String(kind);
      if ((await this.row(id).count()) > 0) {
        // The top away goal of a contract module, from its empty canvas (W72).
        await this.show(id);
        const menu = await this.menuAt(await this.emptyPoint());
        await menu.getByRole('menuitem', { name: `Add Away ${label}…`, exact: true }).click();
      } else {
        await (await subItem(await this.nodeMenu(id), 'Add', `Away ${label}…`)).click();
      }
      const dialog = this.dialog();
      const table = dialog.getByTestId('away-elements');
      // Where two participants publish it, the later one's row has its module's id too.
      const row = table.locator(`tr[data-id="${String(cites)}"]${module ? `, tr[data-id="${String(cites)} ${String(module)}"]` : ''}`);
      await dialog.getByTestId('away-filter').waitFor();
      // A contract's participant, whose interface is cited (W72): its rows alone.
      if (module) await this.option(dialog.getByTestId('away-module'), await this.packageName(String(module)));
      else if ((await row.count()) === 0) await this.option(dialog.getByTestId('away-module'), /^All modules/);
      await row.click();
      await this.joined(dialog.getByTestId('away-join'), asContext);
      await dialog.getByTestId('away-confirm').click();
      await expect(dialog).toBeHidden();
    },

    addModuleReference: async ({ parent, module, asContext }) => {
      await (await subItem(await this.nodeMenu(String(parent)), 'Add', 'Module Reference…')).click();
      const name = await this.packageName(String(module));
      await this.option(this.dialog().getByTestId('reference-module'), new RegExp(`^${escaped(name)}`));
      await this.joined(this.dialog().getByTestId('reference-join'), asContext);
      await this.dialog().getByTestId('reference-confirm').click();
      await expect(this.dialog()).toBeHidden();
    },

    moveToModule: async ({ element, module }) => {
      const id = String(element);
      const item = (await this.nodeMenu(id)).getByRole('menuitem', { name: 'Move to Module…' });
      await expect(item).not.toHaveAttribute('aria-disabled', 'true');
      const name = await this.packageName(String(module));
      await item.click();
      await this.option(this.dialog().getByTestId('move-module-select'), new RegExp(`^${escaped(name)}`));
      await this.dialog().getByTestId('move-module-confirm').click();
      await expect(this.dialog()).toBeHidden();
      this.moduleOf.set(id, String(module));
    },

    setUndeveloped: async ({ element, undeveloped }) => {
      const menu = await this.nodeMenu(String(element));
      await menu.getByRole('menuitem', { name: undeveloped ? 'Mark as undeveloped' : /^Clear .*undeveloped/i }).click();
    },
    setSupportedByContract: async ({ element, supportedByContract }) => {
      if (supportedByContract !== true) throw new Error('no gesture for clearing the contract mark');
      const menu = await this.nodeMenu(String(element));
      await menu.getByRole('menuitem', { name: 'Mark as to be supported by contract', exact: true }).click();
    },

    challenge: async ({ at, line, kind }) => {
      const words = kind === 'Solution' ? 'Counter Evidence' : 'Counter Goal';
      if (line) {
        const [from, to] = line as [string, string];
        const menu = await this.lineMenu(String(at), from, to);
        await menu.getByRole('menuitem', { name: `Add ${words}`, exact: true }).click();
      } else await (await subItem(await this.nodeMenu(String(at)), 'Challenge', words)).click();
    },
    setDefeated: async ({ at, line, defeated }) => {
      if (defeated !== true) throw new Error('no gesture for clearing a defeat');
      if (line) {
        const [from, to] = line as [string, string];
        const menu = await this.lineMenu(String(at), from, to);
        await menu.getByRole('menuitem', { name: 'Mark Defeated', exact: true }).click();
      } else await (await subItem(await this.nodeMenu(String(at)), 'Challenge', 'Mark Defeated')).click();
    },

    addAcp: async ({ relationship, from, to, kind }) => {
      const words: Record<string, string> = { Description: 'Description', LocalGoal: 'Goal in This Module', Argument: 'Confidence Argument' };
      const menu = await this.lineMenu(String(relationship), String(from), String(to));
      await menu.getByRole('menuitem', { name: `Add ACP with ${words[String(kind)]!}`, exact: true }).click();
    },
    linkAcp: async ({ relationship, from, to, claim }) => {
      const menu = await this.lineMenu(String(relationship), String(from), String(to));
      await menu.getByRole('menuitem', { name: 'Link ACP to', exact: true }).click();
      const sub = this.page.getByRole('menu', { name: 'Link ACP to', exact: true });
      await sub.locator(`[data-key$="${String(claim)}"], [data-id$="${String(claim)}"], [id$="${String(claim)}"]`).first().click();
    },

    addDescription: async ({ element, text, language }, changed) => {
      await this.select(String(element));
      // In the first set's field of its language: the switch is moved before the set is made.
      const side = await this.inLanguage(language);
      await this.page.getByTestId('element-description-add').click();
      const field = this.page.getByTestId('element-description-new').locator(`textarea[data-testid^="element-description-"]${side ? '[data-testid$="-second"]' : ':not([data-testid$="-second"])'}`);
      await this.type(field, String(text), changed);
    },
    setDescriptionText: async ({ element, index, text, language }, changed) => {
      await this.select(String(element));
      await this.typeIn(`element-description-${Number(index) + 1}`, text, language, changed);
    },

    setEvidenceLocation: async ({ evidence, resource, text, language }, changed) => {
      await this.select(String(evidence));
      const side = await this.inLanguage(language);
      const field = this.page.getByTestId(`element-location${side}`);
      if ((await field.count()) > 1) throw new Error(`no gesture for one location of several (${String(resource)})`);
      await this.type(field, String(text), changed);
    },
    setEvidenceArtifact: async ({ evidence, artifact, field, text, language }, changed) => {
      await this.select(String(evidence));
      const which = String(field).toLowerCase();
      const testId = `element-${which === 'name' ? 'artifact-name' : which}`;
      await this.page.getByTestId('element-evidence').waitFor();
      if ((await this.page.getByTestId('element-version').count()) > 1) throw new Error(`no gesture for one Artifact of several (${String(artifact)})`);
      if (which === 'name') await this.typeName(testId, text, language, changed);
      else await this.type(this.page.getByTestId(testId), String(text), changed);
    },
    citeEvidence: async ({ evidence, element }) => {
      await this.select(String(evidence));
      await this.page.getByTestId('cite-existing').click();
      const row = this.dialog().getByTestId('cite-elements').locator(`tbody tr[data-id="${String(element)}"]`);
      await row.click();
      await this.dialog().getByTestId('cite-confirm').click();
      await expect(this.dialog()).toBeHidden();
    },

    setUninstantiated: async ({ element, uninstantiated }) => {
      const menu = await this.nodeMenu(String(element));
      await menu.getByRole('menuitem', { name: uninstantiated ? 'Mark as uninstantiated' : 'Clear the uninstantiated mark', exact: true }).click();
    },
    setMultiplicity: async ({ relationship, from, to, multiplicity }) => {
      const words: Record<string, string> = { many: 'Many (solid ball)', optional: 'Optional (hollow ball)' };
      const menu = await this.lineMenu(String(relationship), String(from), String(to));
      await menu.getByRole('menuitem', { name: 'Multiplicity', exact: true }).click();
      await this.page.getByRole('menuitemradio', { name: words[String(multiplicity)] ?? 'None', exact: true }).click();
    },
    addChoice: async ({ element }) => {
      const menu = await this.nodeMenu(String(element));
      await menu.getByRole('menuitem', { name: 'Add choice', exact: true }).click();
    },
    setPatternText: async ({ topic, text, language }, changed) => {
      await this.tab('Pattern');
      const name = String(topic);
      const testId = `pattern-topic-${name.charAt(0).toLowerCase()}${name.slice(1)}`;
      if (name === 'Name') await this.typeName(testId, text, language, changed);
      // An identifier and a version are in no language.
      else if (name === 'Identifier' || name === 'Version') await this.type(this.page.getByTestId(testId), String(text), changed);
      else await this.typeIn(testId, text, language, changed);
    },
    // Offered once a text uses the token (W79): the plan by hand declares it after them.
    declareParameter: async ({ token }) => {
      await this.tab('Pattern');
      const row = this.page.getByTestId('pattern-parameters').locator('[data-testid^="pattern-parameter-row-"]').filter({ has: this.page.getByText(String(token), { exact: true }) });
      await row.getByRole('button', { name: 'Declare', exact: true }).click();
    },

    addGlossary: async ({ name }) => {
      await this.rowItem(this.page.locator('.af-explorer [role="treeitem"]').first(), 'New Glossary…');
      await this.named(name);
    },
    setGlossaryName: async ({ element, name, language }, changed) => {
      await this.selectListed('p', String(element));
      await this.typeName('glossary-package-name', name, language, changed);
    },
    addTerm: async ({ package: into, text }) => {
      if (into !== null) await this.selectListed('p', String(into));
      const panel = await this.glossary();
      // Not with a category selected, which the term would go in, as a second edit (#1657).
      if ((await panel.locator('[role="treeitem"][data-value^="c:"][aria-selected="true"]').count()) > 0) await panel.locator('[role="treeitem"][data-value^="p:"]').first().click();
      await panel.getByTestId('glossary-add').click();
      await this.dialog().getByTestId('add-term-text').fill(String(text));
      await this.dialog().getByTestId('add-term-confirm').click();
      await expect(this.dialog()).toBeHidden();
    },
    setTermText: async ({ element, field, text, language }, changed) => {
      await this.selectListed('t', String(element));
      if (field === 'Name') await this.typeName('glossary-name', text, language, changed);
      else if (field === 'Definition') await this.typeIn('glossary-definition', text, language, changed);
      else if (field === 'Text' || field === 'Source') await this.typeIn(`glossary-${field.toLowerCase()}`, text, 'none', changed);
      else throw new Error(`no gesture for a term's ${String(field)}`);
    },
    // The interface adds a category under a name of its own, to be typed over: two undo steps.
    addCategory: async ({ package: into, name, language }) => {
      const panel = await this.glossary();
      const before = (await revision(this.page))!;
      if (into !== null) await this.selectListed('p', String(into));
      await panel.getByTestId('glossary-add-category').click();
      await this.reached(before + 1, 'the category added');
      await expect(panel.locator('[role="treeitem"][data-value^="c:"][aria-selected="true"]')).toBeVisible();
      await this.typeName('glossary-category-name', name, language ?? 'en', true);
      return 2;
    },
    setCategoryName: async ({ element, name, language }, changed) => {
      await this.selectListed('c', String(element));
      await this.typeName('glossary-category-name', name, language, changed);
    },
    setTermCategories: async ({ element, categories }) => {
      await this.selectListed('t', String(element));
      // One of the menu's items is one edit: a term given several takes as many.
      let steps = 0;
      for (const category of categories as string[]) {
        const before = (await revision(this.page))!;
        await this.page.getByTestId('glossary-categories-menu').click();
        await this.page.getByRole('menuitemcheckbox', { name: this.categoryName(category), exact: true }).click();
        await this.reached(before + 1, 'the category chosen');
        steps += 1;
        await this.page.keyboard.press('Escape');
        await expect(this.page.getByRole('menuitemcheckbox')).toHaveCount(0);
      }
      return steps;
    },
    addTermContext: async ({ node, term }) => {
      await this.select(String(node));
      const add = this.page.locator(`[data-term="${String(term)}"]`).getByTestId('term-add-context');
      // The terms listed are those of the description in the language shown (#1690), and a command
      // does not say in which it uses the term: English is shown, then the second. A row of the
      // language left may stand a moment more, so the click itself says whether the term is there.
      if (this.script.second !== null) {
        await this.inLanguage('en');
        try {
          await add.click({ timeout: wait(3_000) });
          return;
        } catch (error) {
          if (!(error instanceof errors.TimeoutError)) throw error;
        }
        await this.inLanguage(this.script.second);
      }
      await add.click();
    },
    setCovers: async ({ artifact, key, name, version, language }) => {
      const evidence = this.citing.get(String(artifact));
      if (!evidence) throw new Error(`no evidence cites ${String(artifact)} yet`);
      await this.select(evidence);
      if (this.isSecond(language)) throw new Error('no gesture for an item named in the second language');
      await this.page.getByTestId('covers-add').click();
      const dialog = this.dialog();
      const held = dialog.getByTestId('covered-table').locator(`tbody tr[data-id="${String(key)}"]`);
      await dialog.getByTestId('covered-table').or(dialog.getByTestId('covered-name')).first().waitFor();
      if (name === undefined || name === null) await held.click();
      else {
        const fresh = dialog.getByRole('radio', { name: 'New', exact: true });
        if ((await fresh.count()) > 0 && !(await fresh.isChecked())) await fresh.check({ force: true });
        await dialog.getByTestId('covered-name').fill(String(name));
        await dialog.getByTestId('covered-key').fill(String(key));
      }
      await dialog.getByTestId('covered-new-version').fill(String(version));
      await dialog.getByTestId('covered-confirm').click();
      await expect(dialog).toBeHidden();
    },
  };

  /** The evidence that cites each Artifact, as the script made it. */
  private get citing(): Map<string, string> {
    const citing = new Map<string, string>();
    for (const { command, made } of this.script.steps) {
      if (command.command === 'setEvidenceArtifact') {
        const artifact = made ?? command.artifact;
        if (artifact && !citing.has(String(artifact))) citing.set(String(artifact), String(command.evidence));
      }
    }
    return citing;
  }

  /** The name the script gives the category `id`. */
  private categoryName(id: string): string {
    return String(this.script.steps.find(({ made, command }) => made === id && command.command === 'addCategory')?.command.name);
  }

  /** A place of the canvas with no node or line under it. */
  private async emptyPoint(): Promise<Point> {
    const { page } = this;
    const box = (await page.locator('canvas.af-canvas').boundingBox())!;
    const state = await hook(page);
    const drawn = [
      ...state.diagram!.diagram.nodes.map((node) => node.bounds),
      ...state.diagram!.diagram.edges.flatMap((edge) => edge.points.slice(1).map((end, index) => around(edge.points[index]!, end))),
    ];
    const view = state.viewport ?? { scale: 1, offsetX: 0, offsetY: 0 };
    for (const [x, y] of [[0.5, 0.5], [0.05, 0.95], [0.95, 0.95], [0.05, 0.05], [0.95, 0.05], [0.05, 0.5], [0.95, 0.5], [0.5, 0.95]] as const) {
      const at = { x: Math.round(box.x + box.width * x), y: Math.round(box.y + box.height * y) };
      const inDiagram = { x: (at.x - box.x - view.offsetX) / view.scale, y: (at.y - box.y - view.offsetY) / view.scale };
      const margin = 12 / view.scale;
      const taken = drawn.some((rect) => inDiagram.x > rect.x - margin && inDiagram.x < rect.x + rect.width + margin && inDiagram.y > rect.y - margin && inDiagram.y < rect.y + rect.height + margin);
      if (!taken && (await page.evaluate(({ x, y }) => document.elementFromPoint(x, y)?.matches('canvas.af-canvas, .af-canvas-host') ?? false, at))) return at;
    }
    throw new Error('no empty place on the canvas');
  }

  /** The name of the package `id`, as its row shows it. */
  private async packageName(id: string): Promise<string> {
    const found = this.names.get(id);
    if (!found) throw new Error(`the package ${id} was not named by the script`);
    return found;
  }

  private get names(): Map<string, string> {
    const names = new Map<string, string>();
    for (const { command, made } of this.script.steps) {
      if (command.command === 'renameModule') names.set(String(command.element), String(command.name));
      else if (made && ['addModule', 'addModuleInside', 'addContractModule'].includes(command.command)) names.set(made, String(command.name));
    }
    return names;
  }
}

const escaped = (text: string) => text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');

const around = (a: Point, b: Point): Rect => ({ x: Math.min(a.x, b.x), y: Math.min(a.y, b.y), width: Math.abs(a.x - b.x), height: Math.abs(a.y - b.y) });

/** How far `at` is from the segment from `a` to `b`. */
function toSegment(at: Point, a: Point, b: Point): number {
  const length = (b.x - a.x) ** 2 + (b.y - a.y) ** 2;
  const part = length === 0 ? 0 : Math.max(0, Math.min(1, ((at.x - a.x) * (b.x - a.x) + (at.y - a.y) * (b.y - a.y)) / length));
  return Math.hypot(at.x - a.x - part * (b.x - a.x), at.y - a.y - part * (b.y - a.y));
}
