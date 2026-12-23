import { useEffect, useState } from 'react';
import { Button, CodeBlock, Dialog, ExternalLink, PropertyGrid, PropertyRow, Section } from '../design';
import { BUILD, buildLine, type BuildName } from './build';
import type { MessageKey } from '../i18n/messages';
import { siteUpdate } from './useSiteUpdate';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** Where the application's source is, which About links to. */
export const SOURCE = 'https://github.com/lasrod/assurance-forge';

/** One component, as `/licences.json` lists it (scripts/licences.mjs): its text an index into `texts`, or −1. */
export interface Component {
  name: string;
  version: string;
  licence: string;
  source: string;
  text: number;
}

/** What `/licences.json` holds. */
export interface Licences {
  application: string;
  notices: string;
  texts: string[];
  interface: Component[];
  desktop: Component[];
}

/** Whether `value` is what `/licences.json` holds, in its shape. */
export function isLicences(value: unknown): value is Licences {
  if (typeof value !== 'object' || value === null) return false;
  const given = value as Record<string, unknown>;
  const list = (each: unknown) => Array.isArray(each) && each.every((item) => typeof item === 'object' && item !== null && typeof (item as Component).name === 'string' && typeof (item as Component).text === 'number');
  return typeof given.application === 'string' && typeof given.notices === 'string' && Array.isArray(given.texts) && list(given.interface) && list(given.desktop);
}

type Read = { kind: 'reading' } | { kind: 'read'; licences: Licences } | { kind: 'failed'; updated: boolean };

/**
 * Help ▸ About Assurance Forge… (#1453, MB7 of docs/architecture/menu-bar.md):
 * the version, the build, who made it, its source and its licence, and the
 * licences of what it is made of, as the build listed them
 * (`/licences.json`, read as the dialog opens). In the desktop application
 * also the crates only it and af-mcp are built from.
 */
export function AboutDialog({
  open,
  t,
  desktop,
  build = BUILD,
  openSource,
  onClose,
}: {
  open: boolean;
  t: T;
  /** Whether this is the desktop application, whose own crates are listed too. */
  desktop: boolean;
  build?: BuildName;
  /** How the source link opens: the desktop's shell, or a new tab. */
  openSource: Partial<Parameters<typeof ExternalLink>[0]>;
  onClose: () => void;
}) {
  const [read, setRead] = useState<Read>({ kind: 'reading' });
  useEffect(() => {
    if (!open || read.kind === 'read') return;
    let current = true;
    setRead({ kind: 'reading' });
    fetch(new URL('licences.json', document.baseURI))
      .then((response) => (response.ok ? response.json() : Promise.reject(new Error(String(response.status)))))
      .then(
        (value: unknown) => {
          if (current) setRead(isLicences(value) ? { kind: 'read', licences: value } : { kind: 'failed', updated: false });
        },
        async () => {
          // Gone with the build before, or not to be had (#1568).
          const updated = await siteUpdate.ask();
          if (current) setRead({ kind: 'failed', updated });
        },
      );
    return () => {
      current = false;
    };
    // Read once a session: the build's list does not change.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [open]);
  const list = (components: Component[], licences: Licences) => (
    <ul className="af-about-components">
      {components.map((component) => (
        <li key={`${component.name} ${component.version}`}>
          {/* DATUM's native disclosure form (panel-and-section.css). */}
          <details className="datum-section">
            <summary className="datum-section-header">
              {component.name} {component.version} · {component.licence || t('aboutNoLicence')}
            </summary>
            <div className="datum-section-body af-about-component">
              {component.source !== '' && <p className="datum-meta af-about-source">{component.source}</p>}
              <CodeBlock label={component.name} hideLabel>
                {component.text >= 0 ? licences.texts[component.text] : t('aboutNoText')}
              </CodeBlock>
            </div>
          </details>
        </li>
      ))}
    </ul>
  );
  return (
    <Dialog
      title={t('aboutTitle')}
      className="af-about-dialog"
      open={open}
      onOpenChange={(next) => {
        if (!next) onClose();
      }}
      actions={(close) => (
        <Button variant="primary" onClick={close} data-testid="about-close">
          {t('close')}
        </Button>
      )}
    >
      <div className="af-about" data-testid="about">
        <PropertyGrid data-values="text">
          <PropertyRow label={t('aboutVersion')} value={build.version} mono />
          <PropertyRow label={t('aboutBuild')} value={buildLine(t, { ...build, version: '' })} mono />
          <PropertyRow label={t('aboutMadeBy')} value="Jesper Brännström" />
          <PropertyRow label={t('aboutSource')}>
            <ExternalLink href={SOURCE} mono {...openSource} />
          </PropertyRow>
          <PropertyRow label={t('aboutLicence')} value="MIT" />
        </PropertyGrid>
        {/* One region for both, so a list that does not come is said. */}
        <div role="status">
          {read.kind === 'reading' && <p className="datum-meta">{t('aboutReading')}</p>}
          {read.kind === 'failed' && <p className="datum-meta">{read.updated ? t('updatedMeanwhile', { failed: t('aboutFailed') }) : t('aboutFailed')}</p>}
        </div>
        {read.kind === 'read' && (
          <>
            <Section title={t('aboutApplicationLicence')} defaultOpen={false}>
              <CodeBlock label={t('aboutApplicationLicence')} hideLabel>
                {read.licences.application}
              </CodeBlock>
            </Section>
            <Section title={t('aboutNotices')} defaultOpen={false}>
              <CodeBlock label={t('aboutNotices')} hideLabel>
                {read.licences.notices}
              </CodeBlock>
            </Section>
            <Section title={t('aboutComponents')} defaultOpen={false}>
              {list(read.licences.interface, read.licences)}
            </Section>
            {desktop && (
              <Section title={t('aboutDesktopComponents')} defaultOpen={false}>
                {list(read.licences.desktop, read.licences)}
              </Section>
            )}
          </>
        )}
      </div>
    </Dialog>
  );
}
