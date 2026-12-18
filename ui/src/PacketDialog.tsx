// A node's review packet (milestone 4, step 3; "Review packets" in ARCHITECTURE.md,
// PK6, PK7): what SCCG says a reviewer of the node is given, as the core
// built it. Each pass with its question and what has been found in it, each
// data package with its state and what it holds, the pre-checks, the user's
// intent, and Copy as JSON, which copies the packet exactly as built. The
// labels are translated; the packet's content is the case's and the
// catalogue's, and is not.

import { useEffect, useId, useState, type ReactNode } from 'react';
import type { PacketPackageShown, PacketResult, ReviewFinding, ReviewMark, ReviewPacket } from './core/Core';
import { Button, Dialog, Field, HelpTip } from './design';
import type { MessageKey } from './i18n/messages';
import { agentName } from './agentNames';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** What the dialog is opened for. */
export interface PacketFor {
  /** The node's SACM id. */
  node: string;
  /** The node as the interface names it, such as "Goal G3". */
  name: string;
}

/** Where a pass of a node stands (PK7): its open findings, or its mark, or nothing yet. */
export type PassStanding =
  | { kind: 'findings'; count: number }
  | { kind: 'nothingFound'; mark: ReviewMark }
  | { kind: 'notReviewed' };

/** Where the pass `pass` (null for a profile without passes) of a node stands. */
export function passStanding(pass: string | null, openFindings: readonly ReviewFinding[], marks: readonly ReviewMark[]): PassStanding {
  const count = openFindings.filter((finding) => finding.pass === pass).length;
  if (count > 0) return { kind: 'findings', count };
  const mark = marks.find((each) => each.pass === pass);
  return mark ? { kind: 'nothingFound', mark } : { kind: 'notReviewed' };
}

/** A pass's standing in words. */
export function standingText(standing: PassStanding, t: T): string {
  switch (standing.kind) {
    case 'findings':
      return t('packetPassFindings', { count: standing.count });
    case 'nothingFound': {
      const said = standing.mark.state.state === 'current' ? t('packetNothingFound') : t('packetNothingFoundStale');
      // A pass an agent marked says so (FI5).
      return standing.mark.client ? `${said} · ${t('reviewAgentTag', { client: agentName(standing.mark.client, t) })}` : said;
    }
    case 'notReviewed':
      return t('packetNotReviewed');
  }
}

/** A node's GSN identifier, by its SACM id; the id itself for one not drawn. */
export type IdentifierOf = (id: string) => string;

/** Why a package is not implemented, in words (PK5, PK2), its nodes by identifier. */
function reasonText(packageShown: PacketPackageShown, t: T, identifierOf: IdentifierOf): string {
  const reason = packageShown.reason;
  if (!reason) return '';
  if (reason.code === 'AF-REVIEW-019') {
    const named = (ids: string[]) => ids.map(identifierOf).join(t('listSeparator'));
    return packageShown.id === 'INHERITED_CONTEXT'
      ? t('packetSeveralAncestors', { node: identifierOf(reason.arguments[1] ?? ''), ids: named(reason.arguments.slice(2)) })
      : t('packetSeveral', { ids: named(reason.arguments.slice(1)) });
  }
  return reason.arguments.length > 1 ? t('packetMissingFields', { fields: reason.arguments.slice(1).join(t('listSeparator')) }) : t('packetNoCarrier');
}

function stateText(state: string, t: T): string {
  switch (state) {
    case 'available':
      return t('packetAvailable');
    case 'partial':
      return t('packetPartial');
    case 'empty':
      return t('packetEmpty');
    default:
      return t('packetNotImplemented');
  }
}

function resultText(result: string, t: T): string {
  switch (result) {
    case 'candidate':
      return t('packetCandidate');
    case 'clear':
      return t('packetClear');
    default:
      return t('packetNotRun');
  }
}

/** An element as a package lists it: its id, its kind, its text. */
/** What an away element of a packet repeats (modular plan, M6): the element and the module it names. */
interface PacketAway {
  cites: string;
  module: string;
  module_name: string;
}

function isElement(
  value: unknown,
): value is { element_id: string; element_type: string | null; text: string; away?: PacketAway } {
  return typeof value === 'object' && value !== null && 'element_id' in value && 'text' in value;
}

/** A field's value, as the core gave it: texts, elements, terms, lists. */
function Value({ value, t, identifierOf }: { value: unknown; t: T; identifierOf: IdentifierOf }): ReactNode {
  if (value === null || value === undefined || value === '') return <span className="datum-meta">{t('packetNone')}</span>;
  if (typeof value === 'boolean') return t(value ? 'packetYes' : 'packetNo');
  if (typeof value === 'string' || typeof value === 'number') return String(value);
  if (Array.isArray(value)) {
    if (value.length === 0) return <span className="datum-meta">{t('packetNone')}</span>;
    return (
      <ul className="af-packet-list">
        {value.map((item, index) => (
          <li key={index}>
            <Value value={item} t={t} identifierOf={identifierOf} />
          </li>
        ))}
      </ul>
    );
  }
  if (isElement(value)) {
    // An item's own fields beside the element's (contract 4.0.0): a
    // parent's relationship_type and module, a strategy's strategy_context,
    // an inherited element's distance and through. An away element's cites
    // is said by its away mark.
    const shown = new Set(['element_id', 'element_type', 'text', 'away', ...(value.away ? ['cites'] : [])]);
    const more = Object.entries(value).filter(([key]) => !shown.has(key));
    return (
      <>
        <span className="datum-mono" title={value.element_id}>
          {identifierOf(value.element_id)}
        </span>
        {value.element_type && (
          <span className="datum-meta" lang="en">
            {' '}
            {value.element_type}
          </span>
        )}
        {value.away && (
          <span className="datum-meta" data-testid="packet-away">
            {' ('}
            {t('packetAway', { cited: identifierOf(value.away.cites), module: value.away.module_name })}
            {')'}
          </span>
        )}{' '}
        {value.text}
        {more.map(([key, inner]) => (
          <span key={key}>
            {' · '}
            <span className="datum-mono">{key}</span>: <Value value={inner} t={t} identifierOf={identifierOf} />
          </span>
        ))}
      </>
    );
  }
  if (typeof value === 'object') {
    const entries = Object.entries(value as Record<string, unknown>);
    if ('term' in value) {
      const term = value as { term: string; definition?: string | null };
      return (
        <>
          <strong>{term.term}</strong>
          {term.definition ? ` — ${term.definition}` : ''}
        </>
      );
    }
    return (
      <span>
        {entries.map(([key, inner], index) => (
          <span key={key}>
            {index > 0 && ' · '}
            <span className="datum-mono">{key}</span>: <Value value={inner} t={t} identifierOf={identifierOf} />
          </span>
        ))}
      </span>
    );
  }
  return String(value);
}

export function PacketDialog({
  packetFor,
  version,
  t,
  fetch,
  openFindings,
  marks,
  canMark,
  onMark,
  onUnmark,
  onClose,
  identifierOf,
}: {
  /** The node whose packet is shown; null while the dialog is closed. */
  packetFor: PacketFor | null;
  /** Changes when the case or the review does: the packet is built again. */
  version: string;
  t: T;
  fetch: (node: string, intent: string | null) => Promise<PacketResult>;
  /** The node's open findings, with their passes. */
  openFindings: readonly ReviewFinding[];
  /** The node's marks. */
  marks: readonly ReviewMark[];
  /** Whether a pass can be marked: not while a proposal is open (PP8). */
  canMark: boolean;
  /** Mark a pass as having found nothing; answers why not, in words, or null. */
  onMark: (pass: string | null) => Promise<string | null>;
  onUnmark: (pass: string | null) => Promise<string | null>;
  onClose: () => void;
  identifierOf: IdentifierOf;
}) {
  // The packet shown, and the intent it was built with.
  const [packet, setPacket] = useState<ReviewPacket | null>(null);
  const [builtWith, setBuiltWith] = useState<string | null>(null);
  const [refused, setRefused] = useState<string | null>(null);
  const [intent, setIntent] = useState('');
  // The intent the packet shown was built with: applied when the field is left.
  const [applied, setApplied] = useState('');
  const [copied, setCopied] = useState<'copied' | 'failed' | null>(null);
  const [why, setWhy] = useState<string | null>(null);
  const intentId = useId();
  const node = packetFor?.node ?? null;
  useEffect(() => {
    if (node === null) return;
    let current = true;
    const intentNow = applied.trim() === '' ? null : applied;
    setCopied(null);
    fetch(node, intentNow).then(
      (result) => {
        if (!current) return;
        if (result.result === 'packet') {
          setPacket(result.packet);
          setBuiltWith(intentNow);
          setRefused(null);
        } else {
          setPacket(null);
          setRefused(result.code);
        }
      },
      () => {
        if (!current) return;
        setPacket(null);
        setRefused('failed');
      },
    );
    return () => {
      current = false;
    };
  }, [node, applied, version, fetch]);
  if (!packetFor) return null;
  const copy = () => {
    if (!packet || node === null) return;
    const clipboard = typeof navigator !== 'undefined' ? navigator.clipboard : undefined;
    if (!clipboard) {
      setCopied('failed');
      return;
    }
    const write = (json: string) =>
      clipboard.writeText(json).then(
        () => setCopied('copied'),
        () => setCopied('failed'),
      );
    // The intent as typed: the packet shown may be of the one before it,
    // or a fetch for this one may not have answered yet.
    const wanted = intent.trim() === '' ? null : intent;
    if (wanted === builtWith) {
      void write(packet.json);
      return;
    }
    setApplied(intent);
    fetch(node, wanted).then(
      (result) => {
        if (result.result === 'packet') void write(result.packet.json);
        else setCopied('failed');
      },
      () => setCopied('failed'),
    );
  };
  const act = (run: Promise<string | null>) => {
    setWhy(null);
    void run.then(setWhy);
  };
  return (
    <Dialog
      title={t('packetTitle', { node: packetFor.name })}
      toggletip={<HelpTip label={t('packetAbout')} text={t('packetExplain')} data-testid="packet-tip" />}
      open
      onOpenChange={(next) => {
        if (!next) onClose();
      }}
      className="af-packet-dialog"
      actions={(close) => (
        <>
          {copied && (
            <span className="datum-meta" role="status" data-testid="packet-copied">
              {t(copied === 'copied' ? 'packetCopied' : 'packetCopyFailed')}
            </span>
          )}
          <Button onClick={copy} unavailable={packet === null} reason={t(refused === null ? 'checking' : 'packetCopyNothing')} data-testid="packet-copy">
            {t('packetCopy')}
          </Button>
          <Button variant="primary" onClick={close}>
            {t('close')}
          </Button>
        </>
      )}
    >
      <div className="af-packet" data-testid="packet-dialog">
        {refused && (
          <p className="af-finding-refusal" role="alert" data-testid="packet-refused">
            {t('packetRefused')}
          </p>
        )}
        {packet && (
          <>
            <p className="datum-meta" data-testid="packet-profile">
              <span lang="en">{packet.profileName}</span> · <span lang="en">{packet.elementType}</span> · {t('sccgVersion', { version: packet.sccgVersion })}
            </p>
            <section>
              <h3>{t('packetPasses')}</h3>
              <ul className="af-packet-passes" data-testid="packet-passes">
                {packet.passes.map((pass) => {
                  const standing = passStanding(pass.id, openFindings, marks);
                  return (
                    <li key={pass.id ?? 'one'} data-testid="packet-pass" data-pass={pass.id ?? ''}>
                      <div className="af-packet-pass-head">
                        <strong lang={pass.displayName ? 'en' : undefined}>{pass.displayName ?? t('packetOnePass')}</strong>{' '}
                        <span className="af-finding-tag" data-testid="packet-pass-standing">
                          {standingText(standing, t)}
                        </span>{' '}
                        {standing.kind === 'nothingFound' ? (
                          <>
                            {standing.mark.state.state !== 'current' && (
                              <Button
                                variant="ghost"
                                unavailable={!canMark}
                                reason={t('previewingReason')}
                                onClick={() => canMark && act(onMark(pass.id))}
                                data-testid="packet-remark"
                              >
                                {t('packetRemark')}
                              </Button>
                            )}
                            <Button
                              variant="ghost"
                              unavailable={!canMark}
                              reason={t('previewingReason')}
                              onClick={() => canMark && act(onUnmark(pass.id))}
                              data-testid="packet-unmark"
                            >
                              {t('packetUnmark')}
                            </Button>
                          </>
                        ) : (
                          standing.kind === 'notReviewed' && (
                            <Button
                              variant="ghost"
                              unavailable={!canMark}
                              reason={t('previewingReason')}
                              onClick={() => canMark && act(onMark(pass.id))}
                              data-testid="packet-mark"
                            >
                              {t('packetMark')}
                            </Button>
                          )
                        )}
                      </div>
                      {pass.question && (
                        <p className="datum-meta" lang="en">
                          {pass.question}
                        </p>
                      )}
                      <p className="datum-meta datum-mono">{pass.guidelineIds.join(' ')}</p>
                    </li>
                  );
                })}
              </ul>
              {why && (
                <p className="af-finding-refusal" role="alert" data-testid="packet-refusal">
                  {why}
                </p>
              )}
            </section>
            <section>
              <h3>{t('packetPackages')}</h3>
              <div className="af-packet-packages">
                {packet.packages.map((shown) => (
                  <div key={shown.id} className="af-packet-package" data-testid="packet-package" data-package={shown.id} data-state={shown.state}>
                    <p className="af-packet-package-head">
                      <strong lang="en">{shown.displayName}</strong> <span className="datum-mono datum-meta">{shown.id}</span>{' '}
                      <span className="datum-meta">{t(shown.required ? 'packetRequired' : 'packetOptional')}</span>{' '}
                      <span className="af-packet-state" data-state={shown.state} data-testid="packet-package-state">
                        {stateText(shown.state, t)}
                      </span>
                    </p>
                    {shown.data && (shown.state === 'available' || shown.state === 'partial') && (
                      <dl className="af-packet-fields">
                        {Object.entries(shown.data).map(([field, value]) => (
                          <div key={field}>
                            <dt className="datum-mono">{field}</dt>
                            <dd>
                              <Value value={value} t={t} identifierOf={identifierOf} />
                              {shown.omitted[field] !== undefined && (
                                <p className="datum-meta" data-testid="packet-omitted">
                                  {t('packetOmitted', { left: String(shown.omitted[field]) })}
                                </p>
                              )}
                            </dd>
                          </div>
                        ))}
                      </dl>
                    )}
                    {shown.reason && (
                      <p className="datum-meta" data-testid="packet-package-reason">
                        {reasonText(shown, t, identifierOf)}
                      </p>
                    )}
                  </div>
                ))}
              </div>
            </section>
            {packet.prechecks.length > 0 && (
              <section>
                <h3>{t('packetPrechecks')}</h3>
                <ul className="af-packet-list" data-testid="packet-prechecks">
                  {packet.prechecks.map((precheck) => (
                    <li key={precheck.id} data-testid="packet-precheck" data-result={precheck.result}>
                      <span lang="en">{precheck.displayName}</span> <span className="datum-mono datum-meta">{precheck.guidelineIds.join(' ')}</span>{' '}
                      <span className="af-packet-state" data-state={precheck.result}>
                        {resultText(precheck.result, t)}
                      </span>
                      {precheck.missingFields.length > 0 && (
                        <span className="datum-meta"> {t('packetMissing', { fields: precheck.missingFields.join(t('listSeparator')) })}</span>
                      )}
                    </li>
                  ))}
                </ul>
              </section>
            )}
            <Field
              multiline
              id={intentId}
              label={t('packetIntent')}
              rows={2}
              value={intent}
              placeholder={t('packetIntentHint')}
              onChange={(event) => {
                setIntent(event.target.value);
                setCopied(null);
              }}
              onBlur={() => setApplied(intent)}
              data-testid="packet-intent"
            />
          </>
        )}
      </div>
    </Dialog>
  );
}
