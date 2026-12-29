// Goal G8: one test per row of the plan's Interaction table. The viewport and
// the selection are read through the hook that only test builds have. The
// Theme row is in drawing.spec.ts ("switching the theme draws the canvas
// again in its colours").

import { expect, test, type Page } from '@playwright/test';

const SAMPLE = 'sacm_example_core_argument.sacm.xmi';

async function opened(page: Page, query = '') {
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto(`/?sample=${SAMPLE}${query}`);
  await expect.poll(() => page.evaluate(() => window.__assuranceForge?.drawn)).toEqual({ nodes: 8, edges: 7 });
}

const canvas = (page: Page) => page.locator('canvas.af-canvas');

async function hook(page: Page) {
  const state = await page.evaluate(() => window.__assuranceForge);
  if (!state?.viewport || !state.diagram) throw new Error('nothing drawn');
  return { viewport: state.viewport, diagram: state.diagram.diagram, selected: state.selected, hovered: state.hovered };
}

const viewport = async (page: Page) => (await hook(page)).viewport;

/** A node's centre, in page coordinates. */
async function nodeCentre(page: Page, id: string) {
  const { viewport: view, diagram } = await hook(page);
  const box = (await canvas(page).boundingBox())!;
  const node = diagram.nodes.find((candidate) => candidate.id === id)!;
  const { x, y, width, height } = node.shape.rect;
  return { x: box.x + (x + width / 2) * view.scale + view.offsetX, y: box.y + (y + height / 2) * view.scale + view.offsetY };
}

/** A point on empty canvas: inside the fit margin, near the top left corner. */
async function emptyPoint(page: Page) {
  const box = (await canvas(page).boundingBox())!;
  return { x: box.x + 6, y: box.y + 6 };
}

/** The diagram point at a canvas point (CSS px from the canvas's corner). */
async function diagramAt(page: Page, x: number, y: number) {
  const view = await viewport(page);
  return { x: (x - view.offsetX) / view.scale, y: (y - view.offsetY) / view.scale };
}

async function canvasCentre(page: Page) {
  const box = (await canvas(page).boundingBox())!;
  return { x: box.width / 2, y: box.height / 2 };
}

/** The viewport that fits the whole diagram, by the plan's rule (16 px margin, at most 100%). */
async function fitted(page: Page) {
  const { diagram } = await hook(page);
  const box = (await canvas(page).boundingBox())!;
  const b = diagram.bounds;
  const scale = Math.max(Math.min((box.width - 32) / b.width, (box.height - 32) / b.height, 1), 0.1);
  return { scale, offsetX: (box.width - b.width * scale) / 2 - b.x * scale, offsetY: (box.height - b.height * scale) / 2 - b.y * scale };
}

function expectViewport(actual: { scale: number; offsetX: number; offsetY: number }, expected: typeof actual) {
  expect(actual.scale).toBeCloseTo(expected.scale, 5);
  expect(actual.offsetX).toBeCloseTo(expected.offsetX, 3);
  expect(actual.offsetY).toBeCloseTo(expected.offsetY, 3);
}

test('Pan: a drag on empty canvas, a middle-button drag and the wheel move the view, and select nothing; a drag on a node does not pan', async ({ page }) => {
  await opened(page);
  const start = await viewport(page);
  const from = await emptyPoint(page);
  await page.mouse.move(from.x, from.y);
  await page.mouse.down();
  await page.mouse.move(from.x + 60, from.y + 40, { steps: 5 });
  await page.mouse.up();
  const dragged = await viewport(page);
  expect(dragged.offsetX - start.offsetX).toBeCloseTo(60, 3);
  expect(dragged.offsetY - start.offsetY).toBeCloseTo(40, 3);
  expect(dragged.scale).toBe(start.scale);
  expect((await hook(page)).selected).toBeNull();

  // A drag that starts on a node does not pan: it moves the node
  // (drag.spec.ts). Dropped on nothing, it changes nothing.
  const node = await nodeCentre(page, 'cl_top');
  await page.mouse.move(node.x, node.y);
  await page.mouse.down();
  await page.mouse.move(node.x - 30, node.y + 20, { steps: 5 });
  await page.mouse.up();
  expectViewport(await viewport(page), dragged);
  // The node dragged is selected, as one clicked is.
  await expect.poll(async () => (await hook(page)).selected).toBe('cl_top');
  await page.keyboard.press('Escape');
  await expect.poll(async () => (await hook(page)).selected).toBeNull();

  // The middle button pans from the first move.
  const middle = await viewport(page);
  await page.mouse.move(from.x, from.y);
  await page.mouse.down({ button: 'middle' });
  await page.mouse.move(from.x + 2, from.y - 3);
  await page.mouse.up({ button: 'middle' });
  expect((await viewport(page)).offsetX - middle.offsetX).toBeCloseTo(2, 3);
  expect((await viewport(page)).offsetY - middle.offsetY).toBeCloseTo(-3, 3);

  // A touchpad's scroll pans on both axes (#1303).
  const wheeled = await viewport(page);
  await page.mouse.wheel(25, 50);
  await expect.poll(async () => (await viewport(page)).offsetY).toBeCloseTo(wheeled.offsetY - 50, 3);
  expect((await viewport(page)).offsetX).toBeCloseTo(wheeled.offsetX - 25, 3);
  expect((await hook(page)).selected).toBeNull();
});

test('Zoom: Ctrl and the wheel zoom about the pointer, + and − about the centre, from 10% to 400%, shown in the status bar', async ({ page }) => {
  await opened(page);
  const box = (await canvas(page).boundingBox())!;
  const pointer = { x: 200, y: 150 };
  const under = await diagramAt(page, pointer.x, pointer.y);
  const before = await viewport(page);
  await page.mouse.move(box.x + pointer.x, box.y + pointer.y);
  await page.keyboard.down('Control');
  await page.mouse.wheel(0, -40);
  await page.keyboard.up('Control');
  await expect.poll(async () => (await viewport(page)).scale).toBeGreaterThan(before.scale);
  const after = await diagramAt(page, pointer.x, pointer.y);
  expect(after.x).toBeCloseTo(under.x, 3);
  expect(after.y).toBeCloseTo(under.y, 3);

  // + and − zoom about the centre, a step of 1.25.
  await page.locator('.af-canvas-host').focus();
  const centre = await canvasCentre(page);
  const middle = await diagramAt(page, centre.x, centre.y);
  const stepped = (await viewport(page)).scale;
  await page.keyboard.press('+');
  expect((await viewport(page)).scale).toBeCloseTo(stepped * 1.25, 5);
  const still = await diagramAt(page, centre.x, centre.y);
  expect(still.x).toBeCloseTo(middle.x, 3);
  expect(still.y).toBeCloseTo(middle.y, 3);
  await page.keyboard.press('-');
  expect((await viewport(page)).scale).toBeCloseTo(stepped, 5);

  // The range, and the status bar.
  for (let press = 0; press < 12; press += 1) await page.keyboard.press('+');
  expect((await viewport(page)).scale).toBe(4);
  await expect(page.getByTestId('zoom')).toHaveText('Zoom 400%');
  const zoomIn = page.getByRole('button', { name: 'Zoom in' });
  const zoomOut = page.getByRole('button', { name: 'Zoom out' });
  await expect(zoomIn).toBeDisabled();
  await expect(zoomIn).toHaveAccessibleDescription('Maximum zoom is 400%.');
  await expect(zoomOut).toBeEnabled();
  for (let press = 0; press < 25; press += 1) await page.keyboard.press('-');
  expect((await viewport(page)).scale).toBeCloseTo(0.1, 5);
  await expect(page.getByTestId('zoom')).toHaveText('Zoom 10%');

  // The zoom bar's buttons do the same as the keys.
  await expect(zoomOut).toBeDisabled();
  await expect(zoomOut).toHaveAccessibleDescription('Minimum zoom is 10%.');
  await zoomIn.click();
  expect((await viewport(page)).scale).toBeCloseTo(0.125, 5);
  await expect(zoomOut).toBeEnabled();
  await zoomOut.press('Enter');
  await expect(zoomOut).toBeFocused();
  await expect(zoomOut).toBeDisabled();
  expect((await viewport(page)).scale).toBeCloseTo(0.1, 5);
});

test('Wheel: a mouse wheel zooms about the pointer, in pixels and in lines, and a touchpad scroll pans (#1303)', async ({ page }) => {
  await opened(page);
  const box = (await canvas(page).boundingBox())!;
  const pointer = { x: 260, y: 180 };
  await page.mouse.move(box.x + pointer.x, box.y + pointer.y);

  // A notch of a mouse's wheel in Chromium: 100 px on the vertical axis alone.
  const under = await diagramAt(page, pointer.x, pointer.y);
  const before = await viewport(page);
  await page.mouse.wheel(0, -100);
  await expect.poll(async () => (await viewport(page)).scale).toBeCloseTo(before.scale * Math.exp(0.5), 5);
  const after = await diagramAt(page, pointer.x, pointer.y);
  expect(after.x).toBeCloseTo(under.x, 3);
  expect(after.y).toBeCloseTo(under.y, 3);
  expect((await hook(page)).selected).toBeNull();

  // A notch in Firefox: three lines; turned towards the user, it zooms out.
  // Apart from the last by more than one gesture's gap.
  await page.waitForTimeout(300);
  const zoomed = await viewport(page);
  await canvas(page).dispatchEvent('wheel', { deltaY: 3, deltaMode: 1, clientX: box.x + pointer.x, clientY: box.y + pointer.y });
  await expect.poll(async () => (await viewport(page)).scale).toBeCloseTo(zoomed.scale * Math.exp(-0.48), 5);
  const out = await diagramAt(page, pointer.x, pointer.y);
  expect(out.x).toBeCloseTo(under.x, 3);
  expect(out.y).toBeCloseTo(under.y, 3);

  // A touchpad's scroll: small steps, on both axes or on one, pan.
  await page.waitForTimeout(300);
  const panned = await viewport(page);
  await page.mouse.wheel(12, 30);
  await page.mouse.wheel(0, 20);
  await expect.poll(async () => (await viewport(page)).offsetY).toBeCloseTo(panned.offsetY - 50, 3);
  expect((await viewport(page)).offsetX).toBeCloseTo(panned.offsetX - 12, 3);
  expect((await viewport(page)).scale).toBe(panned.scale);

  // Shift and a mouse's wheel pans sideways, without a drag.
  await page.waitForTimeout(300);
  const sideways = await viewport(page);
  await page.keyboard.down('Shift');
  await page.mouse.wheel(0, 100);
  await page.keyboard.up('Shift');
  await expect.poll(async () => (await viewport(page)).offsetX).toBeCloseTo(sideways.offsetX - 100, 3);
  expect((await viewport(page)).scale).toBe(sideways.scale);

  // A wheel turned while a press pans: the press goes on from the zoomed view.
  await page.waitForTimeout(300);
  await page.mouse.move(box.x + pointer.x, box.y + pointer.y);
  await page.mouse.down({ button: 'middle' });
  await page.mouse.move(box.x + pointer.x + 10, box.y + pointer.y);
  const pressed = await viewport(page);
  await page.mouse.wheel(0, 100);
  await expect.poll(async () => (await viewport(page)).scale).toBeCloseTo(pressed.scale * Math.exp(-0.5), 5);
  const wheeled = await viewport(page);
  await page.mouse.move(box.x + pointer.x + 13, box.y + pointer.y);
  await page.mouse.up({ button: 'middle' });
  expect((await viewport(page)).scale).toBeCloseTo(wheeled.scale, 5);
  expect((await viewport(page)).offsetX).toBeCloseTo(wheeled.offsetX + 3, 3);
});

test('Pinch: two fingers on a touchscreen zoom about the pinch, and the zoom stays once a finger lifts (#1303)', async ({ page, browserName }) => {
  test.skip(browserName !== 'chromium', 'touch input is driven over CDP');
  await opened(page);
  const box = (await canvas(page).boundingBox())!;
  const client = await page.context().newCDPSession(page);
  type Point = { x: number; y: number };
  const touch = async (type: 'touchStart' | 'touchMove' | 'touchEnd', points: { id: number; at: Point }[]) =>
    client.send('Input.dispatchTouchEvent', {
      type,
      touchPoints: points.map(({ id, at }) => ({ x: Math.round(box.x + at.x), y: Math.round(box.y + at.y), id })),
    });
  // About a point left of the middle. The pointers' ids, to lift one finger
  // alone, which the protocol cannot: it lifts all.
  const centre = { x: 300, y: 300 };
  await page.evaluate(() => {
    const ids: number[] = [];
    (window as unknown as { pointerIds: number[] }).pointerIds = ids;
    document.querySelector('canvas')!.addEventListener('pointerdown', (event) => ids.push(event.pointerId));
  });
  const under = await diagramAt(page, centre.x, centre.y);
  const before = await viewport(page);
  await touch('touchStart', [{ id: 0, at: { x: centre.x - 40, y: centre.y } }]);
  await touch('touchStart', [{ id: 0, at: { x: centre.x - 40, y: centre.y } }, { id: 1, at: { x: centre.x + 40, y: centre.y } }]);
  for (let step = 1; step <= 5; step += 1) {
    await touch('touchMove', [{ id: 0, at: { x: centre.x - 40 - step * 8, y: centre.y } }, { id: 1, at: { x: centre.x + 40 + step * 8, y: centre.y } }]);
  }
  // The fingers twice as far apart: twice the zoom, the point between them still between them.
  await expect.poll(async () => (await viewport(page)).scale).toBeCloseTo(before.scale * 2, 5);
  const between = await diagramAt(page, centre.x, centre.y);
  expect(between.x).toBeCloseTo(under.x, 3);
  expect(between.y).toBeCloseTo(under.y, 3);
  const pinched = await viewport(page);

  // One finger lifts and the other goes on: it pans the zoomed view, which it does not undo.
  const lifted = { x: box.x + centre.x - 80, y: box.y + centre.y };
  await page.evaluate(({ x, y }) => {
    const pointerId = (window as unknown as { pointerIds: number[] }).pointerIds[0];
    const init = { pointerId, pointerType: 'touch', isPrimary: true, clientX: x, clientY: y, bubbles: true, cancelable: true };
    document.querySelector('canvas')!.dispatchEvent(new PointerEvent('pointerup', init));
  }, lifted);
  // The lifted finger's point stays as it was, so the protocol sends no event of it.
  const still = { id: 0, at: { x: centre.x - 80, y: centre.y } };
  for (let step = 1; step <= 4; step += 1) await touch('touchMove', [still, { id: 1, at: { x: centre.x + 80 + step * 5, y: centre.y + step * 5 } }]);
  await expect.poll(async () => (await viewport(page)).offsetX).toBeCloseTo(pinched.offsetX + 20, 3);
  expect((await viewport(page)).offsetY).toBeCloseTo(pinched.offsetY + 20, 3);
  expect((await viewport(page)).scale).toBeCloseTo(pinched.scale, 5);
  await touch('touchEnd', []);
  expect((await viewport(page)).scale).toBeCloseTo(pinched.scale, 5);
  expect((await hook(page)).selected).toBeNull();
});

test('Fit: the diagram is fitted on open, and again by Shift+1 and by the toolbar', async ({ page }) => {
  await opened(page);
  expectViewport(await viewport(page), await fitted(page));

  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('+');
  await page.mouse.wheel(40, 40);
  await page.keyboard.press('Shift+Digit1');
  expectViewport(await viewport(page), await fitted(page));

  await page.keyboard.press('+');
  await page.getByRole('button', { name: 'Fit to view' }).click();
  expectViewport(await viewport(page), await fitted(page));
});

test('Fit selection: Shift+2 fits the selected node, and does nothing with nothing selected', async ({ page }) => {
  await opened(page);
  await page.locator('.af-canvas-host').focus();
  // Away from the fit, so a Shift+2 that fitted all would show.
  await page.keyboard.press('+');
  await page.mouse.wheel(30, 30);
  await expect.poll(async () => (await viewport(page)).offsetX).not.toBeCloseTo((await fitted(page)).offsetX, 0);
  const before = await viewport(page);
  await page.keyboard.press('Shift+Digit2');
  expectViewport(await viewport(page), before);

  const node = await nodeCentre(page, 'ar_1');
  await page.mouse.click(node.x, node.y);
  await page.keyboard.press('Shift+Digit2');
  const { diagram, viewport: view } = await hook(page);
  const bounds = diagram.nodes.find((candidate) => candidate.id === 'ar_1')!.bounds;
  const centre = await canvasCentre(page);
  // Centred, at the largest zoom that fits, which is at most 100%.
  expect(view.scale).toBe(1);
  expect((bounds.x + bounds.width / 2) * view.scale + view.offsetX).toBeCloseTo(centre.x, 3);
  expect((bounds.y + bounds.height / 2) * view.scale + view.offsetY).toBeCloseTo(centre.y, 3);
});

test('Actual size: Shift+0 returns to 100% about the centre', async ({ page }) => {
  await opened(page);
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('-');
  const centre = await canvasCentre(page);
  const middle = await diagramAt(page, centre.x, centre.y);
  expect((await viewport(page)).scale).toBeLessThan(1);
  await page.keyboard.press('Shift+Digit0');
  expect((await viewport(page)).scale).toBe(1);
  await expect(page.getByTestId('zoom')).toHaveText('Zoom 100%');
  const still = await diagramAt(page, centre.x, centre.y);
  expect(still.x).toBeCloseTo(middle.x, 3);
  expect(still.y).toBeCloseTo(middle.y, 3);
});

/** The canvas pixel at a page point, as r + g + b. */
async function pixel(page: Page, at: { x: number; y: number }) {
  return canvas(page).evaluate((element: HTMLCanvasElement, point) => {
    const rect = element.getBoundingClientRect();
    const scale = element.width / rect.width;
    const data = element.getContext('2d')!.getImageData(Math.round((point.x - rect.x) * scale), Math.round((point.y - rect.y) * scale), 1, 1).data;
    return data[0] + data[1] + data[2];
  }, at);
}

test('Select: a click outlines the node, and Element Properties shows what it is', async ({ page }) => {
  await opened(page, '&lang=en&theme=light');
  const properties = page.getByRole('region', { name: 'Element Properties' });
  // Nothing selected: the case open, its kind and description (#1358).
  await expect(properties.getByTestId('package-type')).toHaveText('Assurance case');
  const node = await nodeCentre(page, 'cl_sub_2');
  // A point inside the node, clear of its text: just inside its top left corner.
  const { diagram, viewport: view } = await hook(page);
  const rect = diagram.nodes.find((candidate) => candidate.id === 'cl_sub_2')!.shape.rect;
  const box = (await canvas(page).boundingBox())!;
  const inside = { x: box.x + (rect.x + 3) * view.scale + view.offsetX, y: box.y + (rect.y + 3) * view.scale + view.offsetY };
  const unselected = await pixel(page, inside);

  await page.mouse.click(node.x, node.y);
  await expect.poll(async () => (await hook(page)).selected).toBe('cl_sub_2');
  // Off the node, so what shows is the selection and not the hover.
  const empty = await emptyPoint(page);
  await page.mouse.move(empty.x, empty.y);
  await expect.poll(async () => (await hook(page)).hovered).toBeNull();
  await expect.poll(() => pixel(page, inside)).not.toBe(unselected);

  const grid = page.getByTestId('element-properties');
  await expect(grid).toContainText('Goal, undeveloped');
  // In the order an element reads: its identifier, its name, what it says;
  // then, for a Goal, its Support (this one supported, so its undeveloped
  // mark is out of date and By contract is unavailable, saying why).
  await expect(grid.locator('label')).toHaveText(['ID', 'Name', 'Description', 'None', 'Undeveloped', /^By contract/]);
  await expect(page.getByTestId('element-identifier')).toHaveValue('cl_sub_2');
  await expect(page.getByTestId('element-name')).toHaveValue('SubClaim_Verification');
  await expect(page.getByTestId('element-statement')).toHaveValue('Verification activities demonstrate braking requirements are satisfied.');
  // The file's own id is not shown.
  await expect(grid).not.toContainText('SACM ID');

  // The panel's words follow the language.
  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  await page.getByRole('menuitem', { name: 'Appearance' }).click();
  await page.getByRole('menuitem', { name: 'Language' }).click();
  await page.getByRole('menuitemradio', { name: '日本語' }).click();
  await expect(grid).toContainText('ゴール（未展開）');
  expect((await hook(page)).selected).toBe('cl_sub_2');
});

test('Clear: a click on empty canvas or Esc clears the selection', async ({ page }) => {
  await opened(page);
  const properties = page.getByRole('region', { name: 'Element Properties' });
  const node = await nodeCentre(page, 'cl_top');
  await page.mouse.click(node.x, node.y);
  await expect(page.getByTestId('element-identifier')).toHaveValue('cl_top');

  const empty = await emptyPoint(page);
  await page.mouse.click(empty.x, empty.y);
  await expect.poll(async () => (await hook(page)).selected).toBeNull();
  // Nothing selected: the case open, its kind and description (#1358).
  await expect(properties.getByTestId('package-type')).toHaveText('Assurance case');

  await page.mouse.click(node.x, node.y);
  await expect.poll(async () => (await hook(page)).selected).toBe('cl_top');
  await page.keyboard.press('Escape');
  await expect.poll(async () => (await hook(page)).selected).toBeNull();
  // Nothing selected: the case open, its kind and description (#1358).
  await expect(properties.getByTestId('package-type')).toHaveText('Assurance case');
});

test('Hover: the node under the pointer is highlighted and the cursor changes', async ({ page }) => {
  await opened(page, '&theme=light');
  const node = await nodeCentre(page, 'ev_1');
  const { diagram, viewport: view } = await hook(page);
  const rect = diagram.nodes.find((candidate) => candidate.id === 'ev_1')!.shape.rect;
  const box = (await canvas(page).boundingBox())!;
  // Inside the circle, clear of its text: a little below its top.
  const inside = { x: box.x + (rect.x + rect.width / 2) * view.scale + view.offsetX, y: box.y + (rect.y + 4) * view.scale + view.offsetY };
  const plain = await pixel(page, inside);

  await page.mouse.move(node.x, node.y);
  await expect.poll(async () => (await hook(page)).hovered).toBe('ev_1');
  await expect(canvas(page)).toHaveCSS('cursor', 'pointer');
  await expect.poll(() => pixel(page, inside)).not.toBe(plain);
  // Hovering selects nothing.
  expect((await hook(page)).selected).toBeNull();

  const empty = await emptyPoint(page);
  await page.mouse.move(empty.x, empty.y);
  await expect.poll(async () => (await hook(page)).hovered).toBeNull();
  await expect(canvas(page)).toHaveCSS('cursor', 'default');
  await expect.poll(() => pixel(page, inside)).toBe(plain);
});

test('Resize: when a panel closes and reopens, the canvas keeps its view centre', async ({ page }) => {
  await opened(page);
  const centreBefore = await canvasCentre(page);
  const middle = await diagramAt(page, centreBefore.x, centreBefore.y);

  await page.getByRole('button', { name: 'Hide element properties', exact: true }).click();
  await expect.poll(async () => (await canvasCentre(page)).x).toBeGreaterThan(centreBefore.x);
  await expect
    .poll(async () => {
      const centre = await canvasCentre(page);
      return (await diagramAt(page, centre.x, centre.y)).x;
    })
    .toBeCloseTo(middle.x, 3);

  await page.getByRole('button', { name: 'Element', exact: true }).click();
  await expect.poll(async () => (await canvasCentre(page)).x).toBeCloseTo(centreBefore.x, 0);
  const centre = await canvasCentre(page);
  const still = await diagramAt(page, centre.x, centre.y);
  expect(still.x).toBeCloseTo(middle.x, 3);
  expect(still.y).toBeCloseTo(middle.y, 3);
});

test('Keys: a click gives the canvas focus without a ring, so its keys work; Tab shows the ring', async ({ page }) => {
  await opened(page);
  const node = await nodeCentre(page, 'cl_top');
  await page.mouse.click(node.x, node.y);
  const focus = () => page.locator('.af-canvas-host').evaluate((element) => ({ focused: document.activeElement === element, ring: element.matches(':focus-visible') }));
  expect(await focus()).toEqual({ focused: true, ring: false });

  await page.keyboard.press('Shift+Tab');
  await page.keyboard.press('Tab');
  expect(await focus()).toEqual({ focused: true, ring: true });
});
