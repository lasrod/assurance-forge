//! The bench's generated cases (RS2 of the responsiveness plan): a plain
//! argument of a given size, made by the core's own commands (a new case,
//! then adds and text sets), so each is a file the editor would write; and
//! its stress variants, one condition at a time.
//!
//! Shared by the bench (`examples/bench.rs`) and its test
//! (`tests/bench_cases.rs`), which makes each at a small size so the bench
//! cannot rot unseen.

use std::collections::VecDeque;

use af_api::Core;
use af_api::contract::{
    EditResult, ElementKind, NodeKind, OpenResult, ReviewOpened, ReviewResult, ReviewWrite,
    TextField, WriteResult,
};
use af_layout::Style;
use sacm::edit::{self, SetContent};
use sacm::model::{LangString, MultiLangString};
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

/// The generator's version, kept with each case it makes: one made by
/// another is not reused. Raised whenever what it makes changes.
pub const VERSION: u32 = 2;

/// The time every finding, proposal and report is stamped with.
pub const AT: f64 = 1_764_000_000_000.0;

/// How many of each stress a variant adds. The bench's are the plan's.
#[derive(Clone, Copy, Debug)]
pub struct Stress {
    pub terms: usize,
    pub second_parents: usize,
    pub proposals: usize,
    pub findings: usize,
    pub duplicates: usize,
}

impl Stress {
    /// The plan's: 500 terms, 200 second parents, 50 open proposals, 100
    /// open findings and 50 duplicate identifiers.
    pub const PLAN: Self = Self {
        terms: 500,
        second_parents: 200,
        proposals: 50,
        findings: 100,
        duplicates: 50,
    };
}

/// One condition at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant {
    Plain,
    Glossary,
    SecondParents,
    Proposals,
    FindingsAndDuplicates,
    Japanese,
}

impl Variant {
    pub const ALL: [Self; 6] = [
        Self::Plain,
        Self::Glossary,
        Self::SecondParents,
        Self::Proposals,
        Self::FindingsAndDuplicates,
        Self::Japanese,
    ];

    /// The variant's name in a file name and the JSON.
    pub fn key(self) -> &'static str {
        match self {
            Self::Plain => "plain",
            Self::Glossary => "glossary",
            Self::SecondParents => "second-parents",
            Self::Proposals => "proposals",
            Self::FindingsAndDuplicates => "findings-duplicates",
            Self::Japanese => "japanese",
        }
    }

    /// The language the case's text is in, and the core is set to.
    pub fn language(self) -> &'static str {
        if self == Self::Japanese { "ja" } else { "en" }
    }
}

/// A case made: the file, the review report beside it when the variant has
/// one, and what was made, with how it was made where the public commands
/// could not.
pub struct Made {
    pub xmi: String,
    pub review: Option<String>,
    pub language: &'static str,
    /// What the variant added, as counted after it was made.
    pub made: String,
    /// How the variant was made, where not by the core's public commands.
    pub note: Option<String>,
}

/// 25 qualifiers and 20 things: 500 two-part phrases, each a glossary term
/// in the glossary variant and used in the statements of every variant.
const QUALIFIERS_EN: [&str; 25] = [
    "primary",
    "secondary",
    "redundant",
    "electronic",
    "hydraulic",
    "front",
    "rear",
    "emergency",
    "service",
    "parking",
    "main",
    "auxiliary",
    "onboard",
    "remote",
    "manual",
    "automatic",
    "low-speed",
    "high-speed",
    "forward",
    "reverse",
    "left",
    "right",
    "central",
    "backup",
    "external",
];
const THINGS_EN: [&str; 20] = [
    "brake controller",
    "steering actuator",
    "wheel sensor",
    "power supply",
    "battery monitor",
    "camera unit",
    "radar unit",
    "lidar unit",
    "door interlock",
    "speed limiter",
    "signal processor",
    "fault detector",
    "data logger",
    "network gateway",
    "display unit",
    "warning lamp",
    "cooling pump",
    "motor inverter",
    "charging port",
    "safety monitor",
];
const QUALIFIERS_JA: [&str; 25] = [
    "主",
    "副",
    "冗長",
    "電子式",
    "油圧式",
    "前輪",
    "後輪",
    "非常用",
    "常用",
    "駐車用",
    "中央",
    "補助",
    "車載",
    "遠隔",
    "手動",
    "自動",
    "低速",
    "高速",
    "前進",
    "後退",
    "左側",
    "右側",
    "予備",
    "外部",
    "内部",
];
const THINGS_JA: [&str; 20] = [
    "ブレーキ制御装置",
    "操舵アクチュエータ",
    "車輪センサ",
    "電源装置",
    "電池監視装置",
    "カメラユニット",
    "レーダユニット",
    "ライダユニット",
    "ドアインターロック",
    "速度制限装置",
    "信号処理装置",
    "故障検出器",
    "データロガー",
    "ネットワークゲートウェイ",
    "表示装置",
    "警告灯",
    "冷却ポンプ",
    "モータインバータ",
    "充電口",
    "安全監視装置",
];

/// The phrase `index` of the 500, in `language`.
pub fn phrase(index: usize, language: &str) -> String {
    let index = index % (QUALIFIERS_EN.len() * THINGS_EN.len());
    let (qualifier, thing) = (index % QUALIFIERS_EN.len(), index / QUALIFIERS_EN.len());
    if language == "ja" {
        format!("{}{}", QUALIFIERS_JA[qualifier], THINGS_JA[thing])
    } else {
        format!("{} {}", QUALIFIERS_EN[qualifier], THINGS_EN[thing])
    }
}

/// The statement of the `index`th node made, of `kind`: about the length
/// of the large case's, naming two of the phrases and a number of its own,
/// so that no two statements are alike, as in a real case: the layout
/// measures each text once and keeps it.
fn statement(kind: ElementKind, index: usize, language: &str) -> String {
    let a = phrase(index, language);
    let b = phrase(index * 7 + 3, language);
    let n = index;
    if language == "ja" {
        match kind {
            ElementKind::Goal => {
                format!(
                    "{b}が意図どおりに動作するとき、{a}は運用モード{n}で許容可能な程度に安全である。"
                )
            }
            ElementKind::Strategy => {
                format!("{a}と{b}の識別された各ハザード（ハザードログ{n}）についての議論")
            }
            ElementKind::Solution => format!("{b}を対象とする{a}の検証報告書{n}"),
            ElementKind::Context => format!("アイテム定義{n}に定める{a}の運用状況"),
            ElementKind::Assumption => format!("{a}は{b}の保守計画{n}のとおりに保守される。"),
            ElementKind::Justification => {
                format!("{a}のハザードは{b}のレビュー{n}によって識別された。")
            }
        }
    } else {
        match kind {
            ElementKind::Goal => format!(
                "The {a} is acceptably safe in operating mode {n} when the {b} is operating as intended."
            ),
            ElementKind::Strategy => {
                format!("Argument over each hazard of the {a} and the {b} in hazard log entry {n}.")
            }
            ElementKind::Solution => {
                format!("Verification report {n} for the {a}, covering the {b}.")
            }
            ElementKind::Context => {
                format!("Operating context of the {a} as defined in item definition {n}.")
            }
            ElementKind::Assumption => {
                format!("The {a} is maintained in accordance with maintenance plan {n} of the {b}.")
            }
            ElementKind::Justification => {
                format!("The hazards of the {a} were identified by review {n} of the {b}.")
            }
        }
    }
}

/// Makes the plain case of about `nodes` nodes, its text in `language`:
/// a tree of Goals, Strategies and Solutions with context, by the core's
/// own commands. Each Goal is developed by a Strategy with three Goals
/// under it, breadth first, until what is left of the budget is spent on
/// Solutions under the Goals still open; every fourth Goal has a Context,
/// every seventh an Assumption, every fifth Strategy a Justification. Every
/// node's statement is set. The case is written by the checked write.
pub fn plain(nodes: usize, language: &'static str) -> Result<String, String> {
    let mut core = Core::without_fonts(Style::default(), language);
    if let OpenResult::Refused(refusal) = core.new_case("Generated case", "Argument") {
        return Err(format!("new case refused: {}", refusal.code));
    }
    let root = core
        .outline()
        .and_then(|outline| outline.rows.first().map(|row| row.id.clone()))
        .ok_or("the new case has no G1")?;
    let mut made = 0;
    let mut text = |core: &mut Core, id: &str, kind: ElementKind| -> Result<(), String> {
        made += 1;
        let text = statement(kind, made, language);
        match core.set_text(id, TextField::Statement, &text) {
            EditResult::Applied { .. } => Ok(()),
            other => Err(format!("statement of {id}: {other:?}")),
        }
    };
    text(&mut core, &root, ElementKind::Goal)?;
    let mut count = 1;
    let (mut goals, mut strategies) = (0, 0);
    let mut open = VecDeque::from([root]);
    while let Some(goal) = open.pop_front() {
        goals += 1;
        if goals % 4 == 1 && count + open.len() + 1 < nodes {
            let context = add(&mut core, &goal, ElementKind::Context)?;
            text(&mut core, &context, ElementKind::Context)?;
            count += 1;
        }
        if goals % 7 == 3 && count + open.len() + 1 < nodes {
            let assumption = add(&mut core, &goal, ElementKind::Assumption)?;
            text(&mut core, &assumption, ElementKind::Assumption)?;
            count += 1;
        }
        // A Strategy and three Goals, while the Goals still open, these
        // three among them, can each be given a Solution within the budget.
        if count + open.len() + 4 + 3 + 2 <= nodes {
            strategies += 1;
            let strategy = add(&mut core, &goal, ElementKind::Strategy)?;
            text(&mut core, &strategy, ElementKind::Strategy)?;
            count += 1;
            if strategies % 5 == 0 {
                let justification = add(&mut core, &strategy, ElementKind::Justification)?;
                text(&mut core, &justification, ElementKind::Justification)?;
                count += 1;
            }
            for _ in 0..3 {
                let sub = add(&mut core, &strategy, ElementKind::Goal)?;
                text(&mut core, &sub, ElementKind::Goal)?;
                count += 1;
                open.push_back(sub);
            }
        } else {
            let solution = add(&mut core, &goal, ElementKind::Solution)?;
            text(&mut core, &solution, ElementKind::Solution)?;
            count += 1;
            if count + open.len() < nodes {
                let solution = add(&mut core, &goal, ElementKind::Solution)?;
                text(&mut core, &solution, ElementKind::Solution)?;
                count += 1;
            }
        }
    }
    written(&mut core)
}

/// Adds a node of `kind` under `parent` by the add menu's command; its id.
fn add(core: &mut Core, parent: &str, kind: ElementKind) -> Result<String, String> {
    match core.add(Some(parent), kind, core.revision()) {
        EditResult::Applied {
            element: Some(id), ..
        } => Ok(id),
        other => Err(format!("add {kind:?} under {parent}: {other:?}")),
    }
}

fn written(core: &mut Core) -> Result<String, String> {
    match core.write() {
        WriteResult::Written { xmi, .. } => Ok(xmi),
        WriteResult::Refused { code } => Err(format!("not written: {code}")),
    }
}

fn opened(xmi: &str, language: &str) -> Result<Core, String> {
    let mut core = Core::without_fonts(Style::default(), language);
    match core.open(xmi.as_bytes()) {
        OpenResult::Opened { .. } => Ok(core),
        OpenResult::Refused(refusal) => Err(format!("refused: {}", refusal.code)),
    }
}

/// The nodes of the open case of `kind`, in the outline's order (depth
/// first), each once.
pub fn nodes_of(core: &Core, kind: NodeKind) -> Vec<String> {
    core.outline()
        .map(|outline| {
            outline
                .rows
                .into_iter()
                .filter(|row| row.kind == kind && !row.reference)
                .map(|row| row.id)
                .collect()
        })
        .unwrap_or_default()
}

/// The variant `variant` of the plain case `plain` (written in English;
/// the Japanese variant is made anew, by [`plain`] in Japanese, of
/// `nodes`). Each adds one stress, by the core's public commands where
/// they allow it.
pub fn variant(
    plain_xmi: &str,
    nodes: usize,
    variant: Variant,
    stress: Stress,
) -> Result<Made, String> {
    let language = variant.language();
    let made = |xmi: String, review: Option<String>, made: String, note: Option<String>| Made {
        xmi,
        review,
        language,
        made,
        note,
    };
    match variant {
        Variant::Plain => Ok(made(plain_xmi.to_owned(), None, String::new(), None)),
        Variant::Japanese => Ok(made(
            plain(nodes, "ja")?,
            None,
            "the same tree, its text in Japanese".to_owned(),
            None,
        )),
        Variant::Glossary => {
            let mut core = opened(plain_xmi, language)?;
            // The 500 phrases every statement is written with, each a term
            // added by the glossary's command (W40).
            for index in 0..stress.terms {
                let text = phrase(index, language);
                match core.add_term(None, "Glossary", &text, "", "en", &[]) {
                    EditResult::Applied { .. } => {}
                    other => return Err(format!("term {text}: {other:?}")),
                }
            }
            Ok(made(
                written(&mut core)?,
                None,
                format!("{} terms", stress.terms),
                None,
            ))
        }
        Variant::SecondParents => {
            let xmi = second_parents(plain_xmi, stress.second_parents, false)?;
            Ok(made(
                xmi,
                None,
                format!("{} second parents", stress.second_parents),
                None,
            ))
        }
        Variant::Proposals => {
            let mut core = opened(plain_xmi, language)?;
            let goals = nodes_of(&core, NodeKind::Goal);
            // Each proposal as an agent makes one (agent authoring): a
            // Solution added under a Goal, and its statement.
            for index in 0..stress.proposals {
                let goal = &goals[(index * goals.len() / stress.proposals + 1) % goals.len()];
                match core.start_proposal(None, Some("Bench"), AT) {
                    EditResult::Shown { .. } => {}
                    other => return Err(format!("proposal {index}: {other:?}")),
                }
                let solution = add(&mut core, goal, ElementKind::Solution)?;
                let text = statement(ElementKind::Solution, index, language);
                match core.set_text(&solution, TextField::Statement, &text) {
                    EditResult::Applied { .. } => {}
                    other => return Err(format!("proposal {index}'s text: {other:?}")),
                }
                match core.close_proposal(AT) {
                    EditResult::Shown { .. } => {}
                    other => return Err(format!("proposal {index} not closed: {other:?}")),
                }
            }
            let review = report(&core)?;
            Ok(made(
                written(&mut core)?,
                Some(review),
                format!("{} open proposals", stress.proposals),
                None,
            ))
        }
        Variant::FindingsAndDuplicates => {
            let (xmi, duplicates) = duplicated(plain_xmi, stress.duplicates, language)?;
            let mut core = opened(&xmi, language)?;
            let goals = nodes_of(&core, NodeKind::Goal);
            let guideline = claim_guideline()?;
            let mut filed = 0;
            for index in 0..goals.len() {
                if filed == stress.findings {
                    break;
                }
                let goal = &goals[(index * 7 + 1) % goals.len()];
                if let ReviewResult::Done { .. } = core.file_finding(
                    goal,
                    std::slice::from_ref(&guideline),
                    "The claim does not say what acceptably safe means here.",
                    Some("Name the risk acceptance criteria."),
                    Some("Bench"),
                    AT,
                ) {
                    filed += 1;
                }
            }
            if filed < stress.findings {
                return Err(format!(
                    "only {filed} of {} findings filed",
                    stress.findings
                ));
            }
            let review = report(&core)?;
            Ok(made(
                xmi,
                Some(review),
                format!("{filed} open findings, {duplicates} duplicate identifiers"),
                Some(
                    "duplicate identifiers set by libSACM's own edit (`SetContent` on the \
                     identifier's tagged value) on the written case, as another tool would \
                     leave a file: the editor refuses a taken identifier (AF-EDIT-013)"
                        .to_owned(),
                ),
            ))
        }
    }
}

/// `xmi` with `count` Solutions, spread over the whole diagram, each given
/// a second parent by the Connect command (W47): with `far` false, the Goal
/// after its own in the outline, evidence shared with a neighbouring claim,
/// the usual second parent; with `far`, a Goal half the outline away, a
/// line across the diagram. A Goal the rules refuse is passed for the next.
pub fn second_parents(xmi: &str, count: usize, far: bool) -> Result<String, String> {
    let mut core = opened(xmi, "en")?;
    let solutions = nodes_of(&core, NodeKind::Solution);
    let goals = nodes_of(&core, NodeKind::Goal);
    if solutions.len() < count || goals.is_empty() {
        return Err(format!(
            "{} Solutions: too few for {count} second parents, one each",
            solutions.len()
        ));
    }
    let rows = core.outline().ok_or("no outline")?.rows;
    let mut connected = 0;
    for index in 0..count {
        let solution = &solutions[index * solutions.len() / count];
        let start = if far {
            index * goals.len() / count + goals.len() / 2
        } else {
            let at = rows
                .iter()
                .position(|row| &row.id == solution && !row.reference)
                .ok_or("a Solution not in the outline")?;
            let parent = rows[..at]
                .iter()
                .rev()
                .find(|row| row.level + 1 == rows[at].level)
                .ok_or("a Solution with no parent")?;
            goals
                .iter()
                .position(|goal| *goal == parent.id)
                .map_or(0, |own| own + 1)
        };
        let done = (0..goals.len()).any(|offset| {
            let goal = &goals[(start + offset) % goals.len()];
            matches!(
                core.connect_node(solution, goal, None, core.revision()),
                EditResult::Applied { .. }
            )
        });
        if done {
            connected += 1;
        }
    }
    if connected < count {
        return Err(format!("only {connected} of {count} second parents made"));
    }
    written(&mut core)
}

/// The review as a report, read back by the core before it is given.
fn report(core: &Core) -> Result<String, String> {
    match core.write_review("generated.sacm.xmi", AT) {
        ReviewWrite::Written { json, .. } => Ok(json),
        ReviewWrite::Refused { code } => Err(format!("review not written: {code}")),
    }
}

/// The first guideline of the claim profile's first pass.
pub fn claim_guideline() -> Result<String, String> {
    let catalogue = af_sccg::built_in().map_err(|error| format!("{error:?}"))?;
    catalogue
        .review_profiles
        .iter()
        .find(|profile| profile.id == "claim_review")
        .and_then(|profile| profile.review_passes.first())
        .and_then(|pass| pass.guideline_ids.first())
        .cloned()
        .ok_or_else(|| "no claim_review guideline".to_owned())
}

/// The GSN identifier's tagged value key (W15).
const IDENTIFIER_KEY: &str = "assuranceForge.gsn.identifier";

/// `xmi` with `count` Goals given the identifier of the Goal before them,
/// by libSACM's own edit: the editor's command refuses a taken identifier
/// (AF-EDIT-013), and a file from another tool may still hold one. Written
/// by libSACM's strict save and read back strictly.
fn duplicated(xmi: &str, count: usize, language: &str) -> Result<(String, usize), String> {
    let core = opened(xmi, language)?;
    let goals = nodes_of(&core, NodeKind::Goal);
    if goals.len() < 2 * count + 1 {
        return Err(format!(
            "{} Goals: too few for {count} duplicates",
            goals.len()
        ));
    }
    let strict = ReadOptions::default().with_mode(Mode::Strict);
    let mut document = xmi::read(xmi.as_bytes(), &strict)
        .map_err(|error| format!("{error:?}"))?
        .into_document();
    let identifier = |document: &sacm::model::Document, id: &str| {
        let element = document.get(id)?;
        let tag = element.tagged_values().find(|tag| {
            tag.key()
                .and_then(|key| key.values().first())
                .and_then(|value| value.content())
                == Some(IDENTIFIER_KEY)
        })?;
        let value = tag
            .content()
            .and_then(|content| content.values().first())
            .and_then(|value| value.content())?
            .to_owned();
        Some((tag.id().clone(), value))
    };
    let mut operations = Vec::new();
    for pair in 0..count {
        // Pairs spread over the tree, past the root.
        let at = 1 + pair * (goals.len() - 1) / count;
        let (Some((_, kept)), Some((tag, _))) = (
            identifier(&document, &goals[at]),
            identifier(&document, &goals[at + 1]),
        ) else {
            return Err(format!(
                "no identifier on {} or {}",
                goals[at],
                goals[at + 1]
            ));
        };
        operations.push(SetContent::new(
            tag,
            [LangString::new(kept)]
                .into_iter()
                .collect::<MultiLangString>(),
        ));
    }
    edit::batch(&mut document, |batch| {
        for operation in operations {
            batch.apply(operation)?;
        }
        Ok::<(), edit::BatchError>(())
    })
    .map_err(|error| format!("{error:?}"))?;
    let written =
        xmi::write(&document, &WriteOptions::default()).map_err(|error| format!("{error:?}"))?;
    xmi::read(written.as_bytes(), &strict).map_err(|error| format!("{error:?}"))?;
    Ok((written, count))
}

/// Opens `made` in `core`, with its review report, as the application
/// opens a case and then its report.
pub fn open(core: &mut Core, made: &Made) -> Result<(), String> {
    match core.open(made.xmi.as_bytes()) {
        OpenResult::Opened { .. } => {}
        OpenResult::Refused(refusal) => return Err(format!("refused: {}", refusal.code)),
    }
    if let Some(review) = &made.review {
        // The report of this case: nothing in it stale or orphaned.
        match core.open_review(review.as_bytes(), AT) {
            ReviewOpened::Opened {
                stale: 0,
                orphaned: 0,
                ..
            } => {}
            other => return Err(format!("review not of this case: {other:?}")),
        }
    }
    Ok(())
}
