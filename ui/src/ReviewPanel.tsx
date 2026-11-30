// The Review tab (FI9 of docs/roadmap/milestone-4-findings.md): every
// finding of the case, by node in the argument's order or by guideline; the
// resolved and the orphaned shown when asked for; the one chosen shown whole
// beside the list, with what can be done to it. The reviewer's name is set
// in the tab's bar (FI5). As the Glossary and Guidelines tabs, one pane at a
// time in a narrow dock.

import { useEffect, useRef, useState } from "react";
import type { FindingChange, Review, ReviewFinding } from "./core/Core";
import {
  Button,
  ChevronLeft,
  Field,
  ListBox,
  ReferenceLink,
  SegmentedControl,
} from "./design";
import { firstLine } from "./ElementProperties";
import type { Language, MessageKey } from "./i18n/messages";
import { elementName } from "./i18n/problems";

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

export type ReviewOrder = "node" | "guideline";

/** What the tab can do to a finding; each answers why not, in words, or null. */
export interface ReviewActions {
  /** Opens the finding in the dialog; answers why it cannot, in words, or null. */
  edit: (finding: ReviewFinding) => string | null;
  resolve: (id: string, note: string) => Promise<string | null>;
  reopen: (id: string) => Promise<string | null>;
  confirm: (id: string) => Promise<string | null>;
  remove: (id: string) => Promise<string | null>;
  /** Opens a guideline in the Guidelines tab, under the role the finding was filed against. */
  openGuideline: (id: string, role: string) => void;
  /**
   * Starts a proposal (milestone 4, step 2): answering the finding, its node
   * selected, or answering none. Null while one is open, when nothing else
   * in the review changes (PP8).
   */
  propose: ((finding: ReviewFinding | null) => void) | null;
}

/** The findings shown, in the order asked for (FI9). */
export function ordered(
  findings: readonly ReviewFinding[],
  order: ReviewOrder,
  show: { resolved: boolean; orphaned: boolean },
  nodeOrder: readonly string[],
): ReviewFinding[] {
  const place = new Map(nodeOrder.map((id, index) => [id, index]));
  const shown = findings.filter(
    (finding) =>
      (show.resolved || finding.status.status === "open") &&
      (show.orphaned || finding.state.state !== "orphaned"),
  );
  const filed = new Map(findings.map((finding, index) => [finding.id, index]));
  const key = (finding: ReviewFinding): [number | string, number] =>
    order === "node"
      ? [
          place.get(finding.node.id) ?? Number.MAX_SAFE_INTEGER,
          filed.get(finding.id) ?? 0,
        ]
      : [finding.guidelines[0] ?? "", filed.get(finding.id) ?? 0];
  return [...shown].sort((a, b) => {
    const [x, i] = key(a);
    const [y, j] = key(b);
    if (x !== y)
      return typeof x === "number" && typeof y === "number"
        ? x - y
        : String(x).localeCompare(String(y), "en", { numeric: true });
    return i - j;
  });
}

/** Why a finding is stale, in words (FI4). */
function changeText(change: FindingChange, t: T): string {
  switch (change.change) {
    case "role":
      return t("reviewChangedRole");
    case "identifier":
      return t("reviewChangedIdentifier");
    case "statement":
      return t("reviewChangedStatement");
    case "guideline":
      return change.replacedBy.length > 0
        ? t("reviewChangedRetired", {
            id: change.id,
            replacements: change.replacedBy.join(", "),
          })
        : t("reviewChangedUnpublished", { id: change.id });
    case "profile":
      return t("reviewChangedProfile", { id: change.id });
    case "pass":
      return t("reviewChangedPass");
  }
}

export function ReviewPanel({
  review,
  language,
  t,
  nodeOrder,
  selected,
  onShow,
  reviewer,
  onReviewer,
  actions,
  reveal = null,
  onRevealed,
}: {
  review: Review | null;
  language: Language;
  t: T;
  /** The nodes in the argument's order: the Argument Navigator's. */
  nodeOrder: readonly string[];
  /** The node selected on the diagram. */
  selected: string | null;
  onShow: (node: string) => void;
  reviewer: string;
  onReviewer: (name: string) => void;
  actions: ReviewActions;
  /** A finding to choose and show, asked for by another panel. */
  reveal?: string | null;
  onRevealed?: () => void;
}) {
  const [order, setOrder] = useState<ReviewOrder>("node");
  const [show, setShow] = useState({ resolved: false, orphaned: false });
  const [chosen, setChosen] = useState<string | null>(null);
  const [pane, setPane] = useState<"list" | "detail">("list");
  const [note, setNote] = useState("");
  const [refusal, setRefusal] = useState<string | null>(null);
  const [asking, setAsking] = useState(false);
  const detail = useRef<HTMLDivElement>(null);
  const findings = review?.findings ?? [];
  // A finding asked for is chosen, and shown even if a toggle would hide it.
  useEffect(() => {
    if (!reveal) return;
    const finding = findings.find((each) => each.id === reveal);
    if (finding) {
      setChosen(reveal);
      setShow((before) => ({
        resolved: before.resolved || finding.status.status !== "open",
        orphaned: before.orphaned || finding.state.state === "orphaned",
      }));
      setPane("detail");
    }
    onRevealed?.();
    // Only a new reveal asks.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [reveal]);
  useEffect(() => {
    setNote("");
    setRefusal(null);
    setAsking(false);
  }, [chosen]);

  const list = ordered(findings, order, show, nodeOrder);
  const finding = findings.find((each) => each.id === chosen) ?? null;
  const resolvedCount = findings.filter(
    (each) => each.status.status !== "open",
  ).length;
  const orphanedCount = findings.filter(
    (each) => each.state.state === "orphaned",
  ).length;
  const run = (action: () => Promise<string | null>) => {
    void action().then(setRefusal);
  };
  const nodeName = (each: ReviewFinding) => elementName(each.node, language);

  return (
    <div
      className="af-review af-glossary"
      data-pane={pane}
      data-testid="review-panel"
    >
      <div className="af-glossary-bar">
        <SegmentedControl
          legend={t("reviewOrder")}
          showLegend={false}
          options={[
            { value: "node", label: t("reviewByNode") },
            { value: "guideline", label: t("reviewByGuideline") },
          ]}
          value={order}
          onChange={setOrder}
        />
        <Button
          pressed={show.resolved}
          data-testid="review-show-resolved"
          onClick={() =>
            setShow((before) => ({ ...before, resolved: !before.resolved }))
          }
        >
          {t("reviewShowResolved", { count: resolvedCount })}
        </Button>
        <Button
          pressed={show.orphaned}
          data-testid="review-show-orphaned"
          onClick={() =>
            setShow((before) => ({ ...before, orphaned: !before.orphaned }))
          }
        >
          {t("reviewShowOrphaned", { count: orphanedCount })}
        </Button>
        <Button
          data-testid="review-propose-new"
          disabled={!actions.propose}
          onClick={() => actions.propose?.(null)}
        >
          {t("proposalNew")}
        </Button>
        <div className="af-review-reviewer">
          <Field
            label={t("reviewReviewer")}
            value={reviewer}
            placeholder={t("reviewReviewerNone")}
            autoComplete="off"
            onChange={(event) => onReviewer(event.target.value)}
            data-testid="review-reviewer"
          />
        </div>
      </div>
      {findings.length === 0 ? (
        <p className="datum-meta af-dock-empty">{t("reviewNone")}</p>
      ) : (
        <div className="af-glossary-body">
          <div
            className="af-glossary-list"
            data-testid="review-list"
            onKeyDown={(event) => {
              if (event.key === "Enter" && finding) setPane("detail");
            }}
            onDoubleClick={() => {
              if (finding) setPane("detail");
            }}
          >
            {list.length === 0 ? (
              <p className="datum-meta af-dock-empty">{t("reviewNoneShown")}</p>
            ) : (
              <ListBox
                label={t("review")}
                items={list.map((each) => ({
                  value: each.id,
                  label: `${each.id} · ${nodeName(each)} — ${firstLine(each.problem)}`,
                  meta: [
                    each.guidelines.join(", "),
                    each.status.status === "resolved"
                      ? t("reviewResolvedTag")
                      : null,
                    each.state.state === "stale"
                      ? t("reviewStaleTag")
                      : each.state.state === "orphaned"
                        ? t("reviewOrphanedTag")
                        : null,
                  ]
                    .filter((part): part is string => part !== null)
                    .join(" · "),
                }))}
                value={
                  finding && list.some((each) => each.id === finding.id)
                    ? finding.id
                    : null
                }
                onChange={(id) => {
                  setChosen(id);
                  const picked = findings.find((each) => each.id === id);
                  if (
                    picked &&
                    picked.state.state !== "orphaned" &&
                    picked.node.id !== selected
                  )
                    onShow(picked.node.id);
                }}
              />
            )}
          </div>
          <div
            className="af-glossary-detail"
            ref={detail}
            data-testid="review-detail"
            onKeyDown={(event) => {
              const typing =
                event.target instanceof HTMLInputElement ||
                event.target instanceof HTMLTextAreaElement;
              if (event.key === "Escape" && pane === "detail" && !typing)
                setPane("list");
            }}
          >
            <Button
              variant="ghost"
              icon={<ChevronLeft />}
              className="af-glossary-back"
              onClick={() => setPane("list")}
            >
              {t("glossaryBack")}
            </Button>
            {!finding ? (
              <p className="datum-meta">{t("reviewChoose")}</p>
            ) : (
              <article className="af-finding" data-testid="review-finding">
                <h3>
                  {t("reviewFindingTitle", {
                    id: finding.id,
                    node: nodeName(finding),
                  })}
                </h3>
                <p>
                  {finding.guidelines.map((id) => (
                    <span key={id}>
                      <ReferenceLink
                        mono
                        onClick={() =>
                          actions.openGuideline(id, finding.filedAgainst.role)
                        }
                      >
                        {id}
                      </ReferenceLink>{" "}
                    </span>
                  ))}
                  {finding.pass && (
                    <span className="datum-meta" lang="en">
                      {finding.pass}
                    </span>
                  )}
                </p>
                <p
                  className="af-finding-text"
                  data-testid="review-finding-problem"
                >
                  {finding.problem}
                </p>
                {finding.repair && (
                  <>
                    <h4>{t("reviewRepairHeading")}</h4>
                    <p className="af-finding-text">{finding.repair}</p>
                  </>
                )}
                <p className="datum-meta">
                  {t(
                    finding.reviewer ? "reviewFiledBy" : "reviewFiledAnonymous",
                    {
                      reviewer: finding.reviewer ?? "",
                      time: new Date(finding.filedAt).toLocaleString(language),
                      version: finding.sccgVersion,
                    },
                  )}
                </p>
                {finding.state.state === "stale" && (
                  <div
                    className="af-finding-stale"
                    data-testid="review-finding-stale"
                  >
                    <h4>{t("reviewStaleHeading")}</h4>
                    <ul>
                      {finding.state.changes.map((change) => (
                        <li key={JSON.stringify(change)}>
                          {changeText(change, t)}
                        </li>
                      ))}
                    </ul>
                    <p className="datum-meta">
                      {t("reviewFiledAgainst", {
                        identifier: finding.filedAgainst.identifier,
                      })}
                    </p>
                    {finding.filedAgainst.statement.map((text) => (
                      <blockquote
                        key={`${text.lang ?? ""}:${text.text}`}
                        lang={text.lang ?? undefined}
                      >
                        {text.text}
                      </blockquote>
                    ))}
                  </div>
                )}
                {finding.state.state === "orphaned" && (
                  <p data-testid="review-finding-orphaned">
                    {t("reviewOrphanedText")}
                  </p>
                )}
                {finding.status.status === "resolved" && (
                  <p data-testid="review-finding-resolved">
                    {t(
                      finding.status.by
                        ? "reviewResolvedBy"
                        : "reviewResolvedAnonymous",
                      {
                        reviewer: finding.status.by ?? "",
                        time: new Date(finding.status.at).toLocaleString(
                          language,
                        ),
                      },
                    )}
                    {finding.status.note && (
                      <>
                        {" "}
                        <span className="af-finding-text">
                          {finding.status.note}
                        </span>
                      </>
                    )}
                  </p>
                )}
                {!actions.propose && (
                  <p className="datum-meta" data-testid="review-proposing">
                    {t("proposalFindingsWait")}
                  </p>
                )}
                {actions.propose && (
                  <div className="af-finding-actions">
                    <Button
                      data-testid="review-edit"
                      onClick={() => setRefusal(actions.edit(finding))}
                    >
                      {t("reviewEdit")}
                    </Button>
                    {finding.status.status === "open" &&
                      finding.state.state !== "orphaned" && (
                        <Button
                          data-testid="review-propose"
                          disabled={!actions.propose}
                          onClick={() => actions.propose?.(finding)}
                        >
                          {t("proposalPropose")}
                        </Button>
                      )}
                    {finding.state.state === "stale" && (
                      <Button
                        data-testid="review-confirm"
                        onClick={() => run(() => actions.confirm(finding.id))}
                      >
                        {t("reviewStillApplies")}
                      </Button>
                    )}
                    {finding.status.status === "open" ? null : (
                      <Button
                        data-testid="review-reopen"
                        onClick={() => run(() => actions.reopen(finding.id))}
                      >
                        {t("reviewReopen")}
                      </Button>
                    )}
                    {asking ? (
                      <>
                        <span>{t("reviewRemoveAsk", { id: finding.id })}</span>
                        <Button onClick={() => setAsking(false)}>
                          {t("cancel")}
                        </Button>
                        <Button
                          variant="danger"
                          data-testid="review-remove-confirm"
                          onClick={() => run(() => actions.remove(finding.id))}
                        >
                          {t("reviewRemove")}
                        </Button>
                      </>
                    ) : (
                      <Button
                        variant="ghost"
                        data-testid="review-remove"
                        onClick={() => setAsking(true)}
                      >
                        {t("reviewRemove")}
                      </Button>
                    )}
                  </div>
                )}
                {actions.propose && finding.status.status === "open" && (
                  <form
                    className="af-finding-resolve"
                    onSubmit={(event) => {
                      event.preventDefault();
                      void actions.resolve(finding.id, note).then((why) => {
                        setRefusal(why);
                        if (why === null) setNote("");
                      });
                    }}
                  >
                    <Field
                      label={t("reviewResolveNote")}
                      value={note}
                      autoComplete="off"
                      onChange={(event) => setNote(event.target.value)}
                      data-testid="review-resolve-note"
                    />
                    <Button
                      type="submit"
                      variant="primary"
                      data-testid="review-resolve"
                    >
                      {t("reviewResolve")}
                    </Button>
                  </form>
                )}
                {refusal && (
                  <p className="af-finding-refusal" role="alert">
                    {refusal}
                  </p>
                )}
              </article>
            )}
          </div>
        </div>
      )}
    </div>
  );
}
