// @vitest-environment happy-dom
//
// The mark drawn inline is assets/brand/shield.svg, element for element and
// attribute for attribute, but its ids (#563): the brand's file is the
// source, so a change to it fails here until the component follows. Two
// copies on one page each refer to their own clip and gradients. The
// favicon is the flat file as it is (`pnpm --dir ui icons`).

import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { BrandMark } from './BrandMark';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const brand = resolve(__dirname, '../../../assets/brand');

/** Each element as `tag attr=value ...`, its attributes sorted, `ids` renamed and `skip` left out. */
function shape(element: Element, rename: (value: string) => string, skip: Set<string>): string[] {
  const attributes = Array.from(element.attributes)
    .filter((attribute) => !skip.has(attribute.name))
    .map((attribute) => `${attribute.name}=${rename(attribute.value)}`)
    .sort();
  const own = `${element.tagName.toLowerCase()} ${attributes.join(' ')}`;
  return [own, ...Array.from(element.children).flatMap((child) => shape(child, rename, skip))];
}

/** The id prefix one rendered copy uses, from its clip. */
function prefixOf(svg: Element): string {
  const clip = svg.querySelector('clipPath')?.getAttribute('id') ?? '';
  expect(clip.endsWith('-shield')).toBe(true);
  return clip.slice(0, -'-shield'.length);
}

describe('BrandMark', () => {
  let host: HTMLDivElement;
  let root: Root;
  beforeEach(() => {
    host = document.createElement('div');
    document.body.append(host);
    root = createRoot(host);
  });
  afterEach(() => {
    act(() => root.unmount());
    host.remove();
  });

  it('draws shield.svg, but its title and ids', () => {
    act(() => root.render(<BrandMark />));
    const drawn = host.querySelector('svg')!;
    const prefix = prefixOf(drawn);
    const rename = (value: string) => value.split(`${prefix}-`).join('af-');
    const source = new DOMParser().parseFromString(readFileSync(resolve(brand, 'shield.svg'), 'utf8'), 'image/svg+xml').documentElement;
    source.querySelector('title')?.remove();
    const ours = new Set(['class', 'data-testid', 'focusable', 'aria-hidden', 'role', 'aria-label']);
    expect(shape(drawn, rename, ours)).toEqual(shape(source, (value) => value, new Set()));
  });

  it('gives each copy ids of its own, each found in it', () => {
    act(() =>
      root.render(
        <>
          <BrandMark />
          <BrandMark label="Assurance Forge" />
        </>,
      ),
    );
    const [one, two] = Array.from(host.querySelectorAll('svg'));
    expect(prefixOf(one)).not.toBe(prefixOf(two));
    for (const svg of [one, two]) {
      const ids = new Set(Array.from(svg.querySelectorAll('[id]')).map((element) => element.id));
      expect(ids.size).toBe(4);
      for (const id of ids) expect(document.querySelectorAll(`[id="${id}"]`)).toHaveLength(1);
      const refs = Array.from(svg.querySelectorAll('[fill^="url("], [clip-path^="url("]')).map((element) =>
        /^url\(#(.+)\)$/.exec(element.getAttribute('fill') ?? element.getAttribute('clip-path') ?? '')?.[1],
      );
      expect(refs).toHaveLength(4);
      for (const ref of refs) expect(ids.has(ref!)).toBe(true);
      expect(refs.every((ref) => /^[A-Za-z0-9-]+$/.test(ref!))).toBe(true);
    }
  });

  it('is hidden beside a name, and named alone', () => {
    act(() =>
      root.render(
        <>
          <BrandMark />
          <BrandMark label="Assurance Forge" />
        </>,
      ),
    );
    const [hidden, named] = Array.from(host.querySelectorAll('svg'));
    expect(hidden.getAttribute('aria-hidden')).toBe('true');
    expect(hidden.hasAttribute('role')).toBe(false);
    expect(named.getAttribute('role')).toBe('img');
    expect(named.getAttribute('aria-label')).toBe('Assurance Forge');
    expect(named.hasAttribute('aria-hidden')).toBe(false);
  });

  it('has the flat mark as the favicon, as it is', () => {
    expect(readFileSync(resolve(__dirname, '../../public/favicon.svg'), 'utf8')).toBe(readFileSync(resolve(brand, 'shield-flat.svg'), 'utf8'));
  });
});
