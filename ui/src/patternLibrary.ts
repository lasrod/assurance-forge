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
import { PATTERN_BYTES_MAX, readCapped } from './fileCaps';
import type { Language } from './i18n/messages';
import { shippedPatterns, type ShippedPattern } from './patterns/shipped';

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

/** What Add Files… did not keep: files that are no pattern, and patterns the browser's storage refused. */
export interface AddedFiles {
  refused: string[];
  unkept: string[];
}

/**
 * A file read: the summary the core gave for it at a stamp, in a language,
 * or null when the reading failed, which the next listing tries again. No
 * text is kept: a file is read again only when its stamp changes.
 */
export interface Read {
  stamp: string;
  language: Language;
  /** The listing it was read in. */
  listing: number;
  result: PatternSummaryResult | null;
}

/**
 * Whether a file listed with `stamp` in listing `listing` is to be read:
 * never read, read at another stamp or in another language, or its reading
 * failed in an earlier listing.
 */
export function unread(read: Read | undefined, stamp: string, language: Language, listing: number): boolean {
  if (!read || read.stamp !== stamp || read.language !== language) return true;
  return read.result === null && read.listing !== listing;
}

/** A file to read: its key, its group's kind and the file as listed. */
interface Listed {
  key: string;
  kind: GroupKind;
  file: LibraryFile;
}

/**
 * The library, read while `active` (the panel shown): its sources listed
 * again each time it becomes active, when the window comes back and on
 * `refresh`, and each file's text asked for and read by the core only when
 * it has not been read at its stamp in the language. Use after
 * `useDocument`, whose language is then set in the core before a file is
 * read here.
 */
export function usePatternLibrary(core: Core | null, active: boolean, language: Language) {
  const [shipped, setShipped] = useState<ShippedPattern[]>([]);
  const [sources, setSources] = useState<LibrarySource[]>([]);
  const [reads, setReads] = useState<ReadonlyMap<string, Read>>(new Map());
  const [listing, setListing] = useState(false);
  const listed = useRef(0);
  // The listing whose files are shown: a failed read is tried again in the next.
  const shown = useRef(0);
  // Listed only while the tab shows; it is listed again as it is shown.
  const activeNow = useRef(active);
  activeNow.current = active;

  /** Lists the library again. Never rejects: what cannot be listed lists nothing. */
  const refresh = useCallback(async () => {
    if (!core || !activeNow.current) return;
    listed.current += 1;
    const mine = listed.current;
    setListing(true);
    try {
      const [ships, found] = await Promise.all([shippedPatterns().catch(() => []), core.library.list().catch(() => [])]);
      if (mine !== listed.current) return;
      shown.current = mine;
      setShipped(ships);
      setSources(found);
    } finally {
      if (mine === listed.current) setListing(false);
    }
  }, [core]);

  useEffect(() => {
    if (active) void refresh();
  }, [active, refresh]);
  // A file of a folder may have changed while the application was away: listed
  // again when the window comes back, while the tab shows. Only the stamps
  // cross: a file is read again only when its stamp changed.
  useEffect(() => {
    if (!active) return;
    const again = () => void refresh();
    window.addEventListener('focus', again);
    return () => window.removeEventListener('focus', again);
  }, [active, refresh]);

  const files = useMemo<Listed[]>(
    () => [
      ...shipped.map((file) => ({ key: entryKey('shipped', file), kind: 'shipped' as const, file })),
      ...sources.flatMap((source) => source.files.map((file) => ({ key: entryKey(`${source.kind}:${source.id}`, file), kind: source.kind, file }))),
    ],
    [shipped, sources],
  );
  // What is read so far, as the loop below reads it: not a dependency, so a
  // read answered does not start the reading again.
  const readsNow = useRef(reads);
  readsNow.current = reads;
  const isUnread = ({ key, file }: Listed) => unread(readsNow.current.get(key), file.stamp, language, shown.current);
  const reading = files.some(isUnread);

  /** The text of a file of the library now: a shipped pattern's from the build, another's asked for. Null when it cannot be read. */
  const textOf = useCallback(
    async (kind: GroupKind, file: LibraryFile): Promise<string | null> => {
      if (kind === 'shipped') return shipped.find((each) => each.id === file.id)?.text ?? null;
      if (!core) return null;
      return core.library.text(file.id).catch(() => null);
    },
    [core, shipped],
  );

  useEffect(() => {
    if (!core || !active) return;
    let live = true;
    // What is no longer listed is forgotten.
    const keys = new Set(files.map((each) => each.key));
    if ([...readsNow.current.keys()].some((key) => !keys.has(key))) {
      setReads((now) => new Map([...now].filter(([key]) => keys.has(key))));
    }
    void (async () => {
      for (const each of files) {
        if (!live) return;
        if (!isUnread(each)) continue;
        const listing = shown.current;
        const text = await textOf(each.kind, each.file);
        // One summary a call, in the core's second lane: derived reads and the
        // user's commands go between them.
        const result = text === null ? null : await core.patternSummary(text).catch(() => null);
        if (!live) return;
        setReads((now) => new Map(now).set(each.key, { stamp: each.file.stamp, language, listing, result }));
      }
    })();
    return () => {
      live = false;
    };
    // `isUnread` reads the language and what is read so far, through the ref.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [core, active, files, language, textOf]);

  const groups = useMemo(() => libraryGroups(shipped, sources, (key) => reads.get(key)?.result ?? undefined), [shipped, sources, reads]);

  /** The text of a pattern of the library as its file is now, for Use pattern… and Open: null when it cannot be read. */
  const text = useCallback((entry: LibraryEntry) => textOf(entry.kind, entry.file), [textOf]);

  /**
   * The browser's Add Files…: each file read, and those the core reads as a
   * pattern kept. Answers the names of the others, which are not
   * (`refused`), and of the patterns this browser could not keep, its
   * storage refused (`unkept`). Never rejects.
   */
  const addFiles = useCallback(
    async (chosen: readonly File[]): Promise<AddedFiles> => {
      if (!core?.library.addFiles) return { refused: [], unkept: [] };
      const read = await Promise.all(
        chosen.map(async (file) => {
          // A file over a pattern's cap is no pattern, and is not read
          // (SD14, #910), as one that cannot be read is not.
          try {
            const read = await readCapped(file, PATTERN_BYTES_MAX);
            return { name: file.name, bytes: read.kind === 'bytes' ? read.bytes : null };
          } catch {
            return { name: file.name, bytes: null };
          }
        }),
      );
      const patterns: { name: string; bytes: Uint8Array }[] = [];
      const refused: string[] = [];
      for (const file of read) {
        const result = file.bytes ? await core.patternSummary(fileText(file.bytes)).catch(() => null) : null;
        if (file.bytes && result?.kind === 'summary') patterns.push({ name: file.name, bytes: file.bytes });
        else refused.push(file.name);
      }
      let unkept: string[] = [];
      if (patterns.length > 0) {
        try {
          await core.library.addFiles(patterns);
        } catch {
          unkept = patterns.map((file) => file.name);
        }
      }
      await refresh();
      return { refused, unkept };
    },
    [core, refresh],
  );

  /** The desktop's Add Folder…: the folder dialog, and the folder chosen listed. */
  const addFolder = useCallback(async () => {
    if (!core?.library.addFolder) return;
    const added = await core.library.addFolder().catch(() => null);
    if (added !== null) await refresh();
  }, [core, refresh]);

  const remove = useCallback(
    async (id: string) => {
      if (!core) return;
      // What could not be removed is listed again as it is.
      await core.library.remove(id).catch(() => undefined);
      await refresh();
    },
    [core, refresh],
  );

  return { groups, reading: listing || reading, refresh, text, addFiles, addFolder, remove };
}
