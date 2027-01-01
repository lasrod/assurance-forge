import { Fragment, useEffect, useRef, useState } from 'react';
import { Button, Dialog, ExternalLink, Section } from '../design';
import type { MessageKey } from '../i18n/messages';
import { siteUpdate } from './useSiteUpdate';
import { changelog, type Changelog, type Group, type Part, type Release } from './whatsNew';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;
type Opens = Partial<Parameters<typeof ExternalLink>[0]>;

const GROUP_WORDS: Record<Group, MessageKey> = {
  Upgrading: 'whatsNewUpgrading',
  Added: 'whatsNewAdded',
  Changed: 'whatsNewChanged',
  Deprecated: 'whatsNewDeprecated',
  Removed: 'whatsNewRemoved',
  Fixed: 'whatsNewFixed',
  Security: 'whatsNewSecurity',
};

type Read = { kind: 'reading' } | { kind: 'read'; changelog: Changelog } | { kind: 'failed'; updated: boolean };

/** An entry's parts, the changelog's own words marked English, inside a link too: its name also says where it opens, in the interface's language. An issue's number is of no language. */
function Parts({ parts, link }: { parts: readonly Part[]; link: (href: string) => Opens }) {
  return parts.map((part, at) => {
    switch (part.type) {
      case 'strong':
        return (
          <strong key={at}>
            <Parts parts={part.parts} link={link} />
          </strong>
        );
      case 'emphasis':
        return (
          <em key={at}>
            <Parts parts={part.parts} link={link} />
          </em>
        );
      case 'link':
        return (
          <ExternalLink key={at} href={part.href} textLanguage={/#\d+$/.test(part.text) ? undefined : 'en'} {...link(part.href)}>
            {part.text}
          </ExternalLink>
        );
      case 'code':
        return (
          <code key={at} lang="en" className="datum-mono">
            {part.text}
          </code>
        );
      default:
        return (
          <span key={at} lang="en">
            {part.text}
          </span>
        );
    }
  });
}

/** What the release brings: what it says first, then its groups. */
function Notes({ release, t, link }: { release: Release; t: T; link: (href: string) => Opens }) {
  return (
    <div className="af-whats-new-release">
      {release.about.map((paragraph, at) => (
        <p key={at}>
          <Parts parts={paragraph} link={link} />
        </p>
      ))}
      {release.groups.map((group) => (
        <Fragment key={group.name}>
          <h4 className="datum-subheading">
            {t(GROUP_WORDS[group.name])} · {group.entries.length}
          </h4>
          <ul>
            {group.entries.map((entry, at) => (
              <li key={at}>
                <Parts parts={entry} link={link} />
              </li>
            ))}
          </ul>
        </Fragment>
      ))}
    </div>
  );
}

/**
 * Help ▸ What's New…, and the version in the menu bar (#1577): the changelog
 * of the build, in English in either language (decided by the user, 23
 * December 2026), its newest release open and those before it closed. What
 * is not yet released comes first, in a build that has some.
 */
export function WhatsNewDialog({
  open,
  t,
  link,
  ask = changelog,
  onClose,
}: {
  open: boolean;
  t: T;
  /** How a link opens: the desktop's shell, or a new tab. */
  link: (href: string) => Opens;
  /** Reads the changelog. */
  ask?: () => Promise<Changelog>;
  onClose: () => void;
}) {
  const [read, setRead] = useState<Read>({ kind: 'reading' });
  const text = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!open || read.kind === 'read') return;
    let current = true;
    setRead({ kind: 'reading' });
    ask().then(
      (value) => {
        if (current) setRead({ kind: 'read', changelog: value });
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
    // Read once a session: the build's changelog does not change.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [open]);
  return (
    <Dialog
      title={t('whatsNewTitle')}
      className="af-whats-new-dialog"
      open={open}
      initialFocus={text}
      onOpenChange={(next) => {
        if (!next) onClose();
      }}
      actions={(close) => (
        <Button variant="primary" onClick={close} data-testid="whats-new-close">
          {t('close')}
        </Button>
      )}
    >
      {/* Drawn only while open, so that it opens again as it first did. */}
      {open && (
        // The focus starts in the text, which scrolls between the title and
        // Close: a key scrolls it at once, and in Safari, where a press gives
        // a button no focus, after a press in it too (#1848).
        <div ref={text} className="af-whats-new" role="group" aria-label={t('whatsNewTitle')} tabIndex={-1} data-testid="whats-new">
          {/* One region for both, so a changelog that does not come is said. */}
          <div role="status">
            {read.kind === 'reading' && <p className="datum-meta">{t('whatsNewReading')}</p>}
            {read.kind === 'failed' && <p className="datum-meta">{read.updated ? t('updatedMeanwhile', { failed: t('whatsNewFailed') }) : t('whatsNewFailed')}</p>}
          </div>
          {read.kind === 'read' &&
            read.changelog.releases.map((release, at) => (
              <Section key={release.version} level={3} defaultOpen={at === 0} title={release.version === '' ? t('whatsNewUnreleased') : `${release.version} · ${release.date}`} data-release={release.version}>
                <Notes release={release} t={t} link={link} />
              </Section>
            ))}
        </div>
      )}
    </Dialog>
  );
}
