// @vitest-environment happy-dom
// Evidence locations in an export (X7 of docs/roadmap/diagram-export.md,
// DX15): a link only for an `https:`, `http:` or `mailto:` address as written,
// by the URL parser that resolves it; every other location text, a path or an
// address that runs or embeds something among them. The page itself is tried
// in the browsers (e2e/reader-evidence.spec.ts).

import { describe, expect, it } from 'vitest';

import { linkOf, locationElement } from './locations';

describe('a location', () => {
  it('is a link when it is a web or mail address as written', () => {
    expect(linkOf('https://example.org/reports/brake-0412.pdf')).toBe('https://example.org/reports/brake-0412.pdf');
    expect(linkOf('http://example.org/fta/esc')).toBe('http://example.org/fta/esc');
    expect(linkOf('mailto:safety@example.org')).toBe('mailto:safety@example.org');
    expect(linkOf('https://例え.jp/報告')).toBe('https://xn--r8jz45g.jp/%E5%A0%B1%E5%91%8A');
    expect(linkOf('https://example.org:8443/a?b=c#d')).toBe('https://example.org:8443/a?b=c#d');
  });

  it('is text when its scheme runs or embeds something, or is not one of the three', () => {
    for (const text of [
      'javascript:alert(document.domain)',
      'javascript://example.org/%0Aalert(1)',
      'data:text/html,<script>alert(1)</script>',
      'vbscript:msgbox(1)',
      'file:///C:/Users/author/hil.pdf',
      'file://server/share/a.pdf',
      'ftp://example.org/a.pdf',
      'blob:https://example.org/1',
      'about:blank',
      'tel:+15550100',
      'chrome://settings',
    ]) {
      expect(linkOf(text), text).toBeNull();
    }
  });

  it('is text when it is a path: relative, Windows, UNC or rooted', () => {
    for (const text of [
      'reports/hil/run-0412.pdf',
      './a.pdf',
      '../a.pdf',
      '/home/author/a.pdf',
      'C:\\Users\\author\\Documents\\brake-report.docx',
      'C:/Users/author/report.pdf',
      'c:report.pdf',
      '\\\\fileserver\\safety\\hil-runs.xlsx',
      '//fileserver/share/a.pdf',
      '~/a.pdf',
      'example.org/a.pdf',
    ]) {
      expect(linkOf(text), text).toBeNull();
    }
  });

  it('is text when its scheme is in another case, padded, or hidden among characters the parser drops', () => {
    for (const text of [
      'JaVaScRiPt:alert(1)',
      'JAVASCRIPT:alert(1)',
      'HTTPS://example.org/a',
      'Https://example.org/a',
      'MAILTO:safety@example.org',
      ' https://example.org/padded',
      'https://example.org/padded ',
      '\thttps://example.org/a',
      'https://example.org/a\n',
      'java\tscript:alert(1)',
      'java\nscript:alert(1)',
      'jav&#x09;ascript:alert(1)',
      '\u0000javascript:alert(1)',
      '\u200bhttps://example.org/a',
      '\ufeffhttps://example.org/a',
      'https://example.org/a b',
      '',
    ]) {
      expect(linkOf(text), JSON.stringify(text)).toBeNull();
    }
  });

  it('is text when it is a web address without a host, or with a user or a backslash that can make it read as another', () => {
    for (const text of [
      'https:example.org/a',
      'https:/example.org/a',
      'https:\\\\example.org\\a',
      'https://user:secret@example.org/a',
      'https://trusted.example@evil.example/a',
      'https://evil.example\\@trusted.example',
      'https://',
      'mailto:',
    ]) {
      expect(linkOf(text), text).toBeNull();
    }
  });

  it('is shown as a link apart from the diagram, telling the site nothing, or as text', () => {
    const link = locationElement(document, 'https://example.org/a.pdf');
    expect(link.tagName).toBe('A');
    expect(link.getAttribute('href')).toBe('https://example.org/a.pdf');
    expect(link.getAttribute('rel')).toBe('noopener noreferrer');
    expect(link.getAttribute('target')).toBe('_blank');
    expect(link.textContent).toBe('https://example.org/a.pdf');
    const mail = locationElement(document, 'mailto:safety@example.org');
    expect(mail.getAttribute('rel')).toBe('noopener noreferrer');
    expect(mail.hasAttribute('target')).toBe(false);
    for (const text of ['javascript:alert(1)', 'C:\\Users\\author\\a.docx', '<img src=x onerror=alert(1)>']) {
      const shown = locationElement(document, text);
      expect(shown.tagName, text).toBe('SPAN');
      expect(shown.hasAttribute('href'), text).toBe(false);
      expect(shown.textContent, text).toBe(text);
      expect(shown.children.length, text).toBe(0);
    }
  });
});
