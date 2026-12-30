// What a result is connected to (#1918, step 9 of docs/roadmap/find.md): a
// menu on its row, with a submenu for each way it is connected, so that the
// list keeps its length and its place as a connection is followed.

import { Fragment, type ReactNode } from 'react';

import type { FindConnection, FindConnections, FindHit, FindRelation } from '../core/Core';
import { MenuItem, Submenu } from '../design';
import type { MessageKey } from '../i18n/messages';
import { caseText, IN_NO_LANGUAGE } from '../shared/caseText';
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

/** The module a connection leads into, when it is not that of `hit`. */
export function moduleLedTo({ to }: FindConnection, hit: FindHit): string | null {
  return to.type === 'element' && to.module && to.module.id !== hit.module?.id ? to.module.identifier : null;
}

/** The most of a statement a menu shows in place of a name. */
const MOST_STATED = 80;

function shortened(statement: string): string {
  const all = Array.from(statement.replace(/\s+/g, ' ').trim());
  return all.length <= MOST_STATED ? all.join('') : `${all.slice(0, MOST_STATED).join('').trimEnd()}…`;
}

/** The last part of an address, with where in it: what tells it from others. */
export function endOf(address: string): string {
  const [path = '', ...fragment] = address.split('#');
  const last = path.split(/[/\\]/).filter((part) => part !== '').at(-1);
  return last === undefined ? address : [last, ...fragment].join('#');
}

/** The language of a module's name, by its id. */
type LanguageOf = (module: string) => string | null | undefined;

/** What a connection of `hit` leads to is called, and what else is said of it. */
function wordsOf(connection: FindConnection, hit: FindHit, languageOf: LanguageOf, t: Say): { text: string; label: ReactNode; note: ReactNode; isMono?: boolean } {
  const { to, line, isDefeated, isLineDefeated } = connection;
  // `[Braking function]G4` names its module already.
  const module = to.type === 'element' && !to.identifier.startsWith('[') ? moduleLedTo(connection, hit) : null;
  const notes: ReactNode[] = [
    line === null ? null : t('findLineTo', { id: line }),
    isDefeated ? t('legendDefeated') : null,
    isLineDefeated ? t('findLineDefeated') : null,
    module && to.type === 'element' && to.module ? caseText(module, languageOf(to.module.id)) : null,
  ].filter((note) => note !== null);
  const note = notes.length > 0 ? notes.map((each, at) => <Fragment key={at}>{at > 0 && ' · '}{each}</Fragment>) : undefined;
  if (to.type === 'document') {
    const said = [to.version === null ? null : t('findCitedVersion', { version: to.version }), to.date].filter((part) => part !== null);
    return { text: to.name ?? t('findDocument'), label: to.name === null ? t('findDocument') : caseText(to.name, to.language), note: said.length > 0 ? said.join(' · ') : undefined };
  }
  if (to.type === 'location') {
    const label = endOf(to.address);
    return { text: label, label: caseText(label, IN_NO_LANGUAGE), note: label === to.address ? undefined : to.address, isMono: true };
  }
  const isNamed = to.type === 'element' && to.name !== null && to.name.trim() !== '' && to.name.trim() !== to.identifier;
  const [name, language] = to.type !== 'element' ? [null, null] : isNamed ? [to.name, to.nameLanguage] : [to.statement && shortened(to.statement), to.statementLanguage];
  return {
    text: name === null ? to.identifier : `${to.identifier} ${name}`,
    label: (
      <>
        <span className="af-find-id">{to.identifier}</span>
        {name !== null && <> {caseText(name, language)}</>}
      </>
    ),
    note,
  };
}

/** The menu of a result: `all` is null until it is there, and the counts are the result's own. */
export function connectionItems(hit: FindHit, all: readonly FindConnections[] | null, languageOf: LanguageOf, t: Say): ReactNode {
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
            const { text, label, note, isMono } = wordsOf(each, hit, languageOf, t);
            return (
              <MenuItem key={at} id={`${relation}:${at}`} textValue={text} note={note} noteMono={isMono}>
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
  if (to.type === 'document' || to.type === 'location') return null;
  if (to.type === 'module') return { kind: 'caseModule', id: to.id, on: [], point: null, module: null, pattern: null };
  return { kind: to.kind, id: to.id, on: [], point: null, module: to.module, pattern: to.pattern === null ? null : { id: to.pattern, identifier: to.pattern } };
}

/** What is said of a connection of `hit` opened: of what it cites, the `panel` that shows it. */
export function connectionOpened(connection: FindConnection, hit: FindHit, panel: string, t: Say): string {
  const { to } = connection;
  if (to.type === 'document' || to.type === 'location') return t('findCitedOpened', { id: hit.identifier, panel });
  const id = to.identifier;
  const module = moduleLedTo(connection, hit);
  return module === null ? t('findConnectionOpened', { id, from: hit.identifier }) : t('findConnectionOpenedIn', { id, module, from: hit.identifier });
}
