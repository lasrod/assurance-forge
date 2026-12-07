// The pattern library the Patterns panel lists (pattern templates plan, T6;
// TP9): the patterns shipped with the application, the desktop's folders and
// the browser's picked files, each file read by the core (its name,
// identifier, version and intent, and what is wrong with it), grouped by
// where it comes from. Two patterns with one identifier and version and
// different content are marked, as GSN v3 §1:3.4.1 asks a catalogue's
// identifiers to be unique.

import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import type { Core, LibraryFile, LibrarySource, PatternSummary, PatternSummaryResult } from './core/Core';
import { fileText } from './core/webPatterns';
import type { Language } from './i18n/messages';
import { shippedPatterns } from './patterns/shipped';

export type GroupKind = 'shipped' | 'folder' | 'picked';

/** A pattern the library lists. */
export interface LibraryEntry {
  /** Its group's key and its file's id. */
  key: string;
  group: string;
  kind: GroupKind;
  file: LibraryFile;
  summary: PatternSummary;
  /** The keys of the other patterns with its identifier and version and other content. */
  clashes: string[];
}

/** Where patterns come from: the shipped ones, a folder, or the files picked. */
export interface LibraryGroup {
  key: string;
  kind: GroupKind;
  /** The source's id, as `PatternLibrary.remove` takes it; null for the shipped. */
  source: string | null;
  location: string | null;
  found: boolean;
  entries: LibraryEntry[];
}

/** A file's key in the library: its group's and its own id. */
export function entryKey(group: string, file: LibraryFile): string {
  return `${group}|${file.id}`;
}

/**
 * The library's groups: the shipped patterns first, then each source in the
 * order it was added. A file is listed once the core has read it as a
 * pattern (`summaryOf`); a file that is no pattern, or not read yet, is not.
 * Each pattern names the others with its identifier and version and other
 * content (TP9).
 */
export function libraryGroups(
  shipped: readonly LibraryFile[],
  sources: readonly LibrarySource[],
  summaryOf: (key: string) => PatternSummaryResult | undefined,
): LibraryGroup[] {
  const groups: LibraryGroup[] = [
    { key: 'shipped', kind: 'shipped', source: null, location: null, found: true, entries: [] },
    ...sources.map((source): LibraryGroup => ({
      key: `${source.kind}:${source.id}`,
      kind: source.kind,
      source: source.id,
      location: source.location,
      found: source.found,
      entries: [],
    })),
  ];
  const files: (readonly LibraryFile[])[] = [shipped, ...sources.map((source) => source.files)];
  groups.forEach((group, at) => {
    for (const file of files[at] ?? []) {
      const key = entryKey(group.key, file);
      const result = summaryOf(key);
      if (result?.kind !== 'summary') continue;
      group.entries.push({ key, group: group.key, kind: group.kind, file, summary: result.summary, clashes: [] });
    }
  });
  const named = new Map<string, LibraryEntry[]>();
  for (const entry of groups.flatMap((group) => group.entries)) {
    const { identifier, version } = entry.summary;
    if (!identifier || !version) continue;
    const name = `${identifier}\n${version}`;
    named.set(name, [...(named.get(name) ?? []), entry]);
  }
  for (const entries of named.values()) {
    for (const entry of entries) {
      entry.clashes = entries.filter((other) => other.summary.content !== entry.summary.content).map((other) => other.key);
    }
  }
  return groups;
}

/** Whether a pattern is marked: an error or a warning, or a clash. Information, such as SCCG's pre-checks, is not. */
export function marked(entry: LibraryEntry): boolean {
  return entry.summary.counts.errors > 0 || entry.summary.counts.warnings > 0 || entry.clashes.length > 0;
}

/** A summary read for a file's text in a language. */
interface Read {
  text: string;
  language: Language;
  result: PatternSummaryResult;
}

/**
 * The library, read while `active` (the panel shown): its sources listed
 * again each time it becomes active and on `refresh`, and each file read by
 * the core once for its text and the language. Use after `useDocument`, whose
 * language is then set in the core before a file is read here.
 */
export function usePatternLibrary(core: Core | null, active: boolean, language: Language) {
  const [shipped, setShipped] = useState<LibraryFile[]>([]);
  const [sources, setSources] = useState<LibrarySource[]>([]);
  const [reads, setReads] = useState<ReadonlyMap<string, Read>>(new Map());
  const [listing, setListing] = useState(false);
  const listed = useRef(0);

  const refresh = useCallback(async () => {
    if (!core) return;
    listed.current += 1;
    const mine = listed.current;
    setListing(true);
    try {
      const [ships, found] = await Promise.all([shippedPatterns(), core.library.list().catch(() => [])]);
      if (mine !== listed.current) return;
      setShipped(ships);
      setSources(found);
    } finally {
      if (mine === listed.current) setListing(false);
    }
  }, [core]);

  useEffect(() => {
    if (active) void refresh();
  }, [active, refresh]);

  const files = useMemo(
    () => [
      ...shipped.map((file) => ({ key: entryKey('shipped', file), text: file.text })),
      ...sources.flatMap((source) => source.files.map((file) => ({ key: entryKey(`${source.kind}:${source.id}`, file), text: file.text }))),
    ],
    [shipped, sources],
  );
  // What is read so far, as the loop below reads it: not a dependency, so a
  // read answered does not start the reading again.
  const readsNow = useRef(reads);
  readsNow.current = reads;
  const isUnread = (key: string, text: string) => {
    const read = readsNow.current.get(key);
    return !read || read.text !== text || read.language !== language;
  };
  const reading = files.some(({ key, text }) => isUnread(key, text));

  useEffect(() => {
    if (!core || !active) return;
    let live = true;
    void (async () => {
      for (const { key, text } of files) {
        if (!live) return;
        if (!isUnread(key, text)) continue;
        let result: PatternSummaryResult;
        try {
          result = await core.patternSummary(text);
        } catch {
          result = { kind: 'refused', code: 'AF-EDIT-094' };
        }
        if (!live) return;
        setReads((now) => new Map(now).set(key, { text, language, result }));
      }
    })();
    return () => {
      live = false;
    };
    // `isUnread` reads the language and what is read so far, through the ref.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [core, active, files, language]);

  const groups = useMemo(() => libraryGroups(shipped, sources, (key) => reads.get(key)?.result), [shipped, sources, reads]);

  /**
   * The browser's Add Files…: each file read, and those the core reads as a
   * pattern kept. Answers the names of the others, which are not.
   */
  const addFiles = useCallback(
    async (chosen: readonly File[]): Promise<string[]> => {
      if (!core?.library.addFiles) return [];
      const read = await Promise.all(
        chosen.map(async (file) => {
          let bytes: Uint8Array;
          try {
            bytes = new Uint8Array(await file.arrayBuffer());
          } catch {
            return { name: file.name, bytes: null };
          }
          return { name: file.name, bytes };
        }),
      );
      const patterns: { name: string; bytes: Uint8Array }[] = [];
      const refused: string[] = [];
      for (const file of read) {
        const result = file.bytes ? await core.patternSummary(fileText(file.bytes)) : null;
        if (file.bytes && result?.kind === 'summary') patterns.push({ name: file.name, bytes: file.bytes });
        else refused.push(file.name);
      }
      if (patterns.length > 0) await core.library.addFiles(patterns);
      await refresh();
      return refused;
    },
    [core, refresh],
  );

  /** The desktop's Add Folder…: the folder dialog, and the folder chosen listed. */
  const addFolder = useCallback(async () => {
    if (!core?.library.addFolder) return;
    const added = await core.library.addFolder();
    if (added !== null) await refresh();
  }, [core, refresh]);

  const remove = useCallback(
    async (id: string) => {
      if (!core) return;
      await core.library.remove(id);
      await refresh();
    },
    [core, refresh],
  );

  return { groups, reading: listing || reading, refresh, addFiles, addFolder, remove };
}
