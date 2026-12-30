// What a result is connected to (#1918, step 9 of docs/roadmap/find.md): a
// menu on its row, with a submenu for each way it is connected, so that the
// list keeps its length and its place as a connection is followed.

import type { ReactNode } from 'react';

import type { FindConnection, FindConnections, FindHit, FindRelation } from '../core/Core';
import { MenuItem, Submenu } from '../design';
import type { MessageKey } from '../i18n/messages';
import { caseText } from '../shared/caseText';
import type { Say } from '../shared/nodeNames';
import type { Shown } from './results';

const RELATIONS: Record<FindRelation, MessageKey> = {
  challengedBy: 'findChallengedBy',
  challenges: 'findChallenges',
  supports: 'findSupports',
  supportedBy: 'findSupportedBy',
  context: 'findContext',
  inContextOf: 'findInContextOf',
  cites: 'findCitesIt',
  citedBy: 'findCitedBy',
  sameDocument: 'findSameDocument',
};

/**
 * The connections of the results looked at, each asked for once while the
 * answer that found it is the one shown.
 */
export class Connections {
  version = 0;
  private of: unknown = null;
  private held = new Map<string, readonly FindConnections[] | null>();
  private listeners = new Set<() => void>();

  constructor(private readonly ask: (id: string) => Promise<readonly FindConnections[] | null>) {}

  subscribe = (listener: () => void): (() => void) => {
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
  };

  /** Those of the element `id` in the answer `found`: null until they are there. Read as a menu is drawn. */
  read(found: unknown, id: string): readonly FindConnections[] | null {
    if (this.of !== found) {
      this.of = found;
      this.held = new Map();
    }
    const { held } = this;
    const had = held.get(id);
    if (had !== undefined) return had;
    held.set(id, null);
    void Promise.resolve()
      .then(() => this.ask(id))
      .then(
        (connections) => {
          held.set(id, connections ?? []);
          this.version += 1;
          for (const listener of this.listeners) listener();
        },
        // Asked for again the next time.
        () => held.delete(id),
      );
    return null;
  }
}

/** What a connection leads to is called, and what else is said of it. */
function wordsOf({ to, line, isDefeated, isLineDefeated }: FindConnection, t: Say): { text: string; label: ReactNode; note: string | undefined } {
  const notes = [
    line === null ? null : t('findLineTo', { id: line }),
    isDefeated ? t('legendDefeated') : null,
    isLineDefeated ? t('findLineDefeated') : null,
    // `[Braking function]G4` names its module already.
    to.type === 'element' && to.module && !to.identifier.startsWith('[') ? to.module.identifier : null,
  ].filter((note) => note !== null);
  const note = notes.length > 0 ? notes.join(' · ') : undefined;
  if (to.type === 'document') return to.text.trim() === '' ? { text: t('findDocument'), label: t('findDocument'), note } : { text: to.text, label: caseText(to.text, to.language), note };
  const name = to.type === 'element' && to.name !== null && to.name.trim() !== '' && to.name.trim() !== to.identifier ? to.name : null;
  return {
    text: name === null ? to.identifier : `${to.identifier} ${name}`,
    label: (
      <>
        <span className="af-find-id">{to.identifier}</span>
        {name !== null && to.type === 'element' && <> {caseText(name, to.nameLanguage)}</>}
      </>
    ),
    note,
  };
}

/** The menu of a result: `all` is null until it is there, and the counts are the result's own. */
export function connectionItems(hit: FindHit, all: readonly FindConnections[] | null, t: Say): ReactNode {
  return hit.connected.map(({ relation, count }) => {
    const to = all?.find((each) => each.relation === relation)?.to ?? [];
    return (
      <Submenu key={relation} id={relation} label={t('findOffered', { name: t(RELATIONS[relation]), count })}>
        {to.length === 0 ? (
          <MenuItem id={`${relation}:`} unavailable>
            {t('checking')}
          </MenuItem>
        ) : (
          to.map((each, at) => {
            const { text, label, note } = wordsOf(each, t);
            return (
              <MenuItem key={at} id={`${relation}:${at}`} textValue={text} note={note}>
                {label}
              </MenuItem>
            );
          })
        )}
      </Submenu>
    );
  });
}

/** The connection a menu's item stands for. */
export function connectionAt(all: readonly FindConnections[] | null, item: string): FindConnection | null {
  const [relation, at] = item.split(':');
  return at ? (all?.find((each) => each.relation === relation)?.to[Number(at)] ?? null) : null;
}

/** What a connection leads to, as a result that is opened: null for a document, which the element that cites it shows. */
export function shownBy({ to }: FindConnection): Shown | null {
  if (to.type === 'document') return null;
  if (to.type === 'module') return { kind: 'caseModule', id: to.id, on: [], point: null, module: null, pattern: null };
  return { kind: to.kind, id: to.id, on: [], point: null, module: to.module, pattern: to.pattern === null ? null : { id: to.pattern, identifier: to.pattern } };
}

/** What is said of a connection opened. */
export function connectionName({ to }: FindConnection, t: Say): string {
  return to.type === 'document' ? to.text.trim() || t('findDocument') : to.identifier;
}
