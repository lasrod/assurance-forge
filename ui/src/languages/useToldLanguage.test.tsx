// @vitest-environment happy-dom
//
// When the core is told the language the case is read in (#1690): also when
// what it was last told could not be drawn, and never of a file opening.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, expect, it } from 'vitest';
import { useToldLanguage } from './useCaseLanguages';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

type Now = { wanted: string | null; reads: string | undefined; opened: number; busy: boolean };
let root: Root;
let told: string[];
const tell = (language: string) => void told.push(language);
function Told(now: Now) {
  useToldLanguage({ ...now, tell });
  return null;
}
const draw = (now: Partial<Now>) => act(async () => root.render(<Told wanted="en" reads="en" opened={1} busy={false} {...now} />));

beforeEach(() => {
  told = [];
  root = createRoot(document.createElement('div'));
});
afterEach(() => act(() => root.unmount()));

it('tells each file’s once, and again only for another wanted or read', async () => {
  await draw({});
  await draw({});
  expect(told).toEqual(['en']);
  await draw({ wanted: 'ja' });
  await draw({ wanted: 'ja', reads: 'ja' });
  expect(told).toEqual(['en', 'ja']);
  // A copy restored starts by the core's own rule.
  await draw({ wanted: 'ja', reads: 'en' });
  expect(told).toEqual(['en', 'ja', 'ja']);
  await draw({ opened: 2, wanted: null });
  await draw({ opened: 2 });
  expect(told).toEqual(['en', 'ja', 'ja', 'en']);
});

it('tells it back where the other language was asked for and not yet, or never, drawn', async () => {
  await draw({});
  await draw({ wanted: 'ja' });
  // What is drawn is still the English: the core is not.
  await draw({ wanted: 'en' });
  expect(told).toEqual(['en', 'ja', 'en']);
});

it('waits while another file is opening, and then tells the case still open', async () => {
  await draw({});
  await draw({ busy: true, wanted: 'ja' });
  expect(told).toEqual(['en']);
  await draw({ wanted: 'ja' });
  expect(told).toEqual(['en', 'ja']);
});
