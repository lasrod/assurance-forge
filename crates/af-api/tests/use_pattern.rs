//! Use pattern… through the contract (pattern templates plan, T4: TP10 to
//! TP15; W80, W81 and R35 of the mapping record): the form a pattern file
//! asks, a use as one command and one undo step, the copy listed read only
//! in the Case Explorer, and a use an agent proposes, named by its pattern
//! and accepted as any proposal is. A ball under a ball (T7) is asked, and
//! answered, per instance of the outer one.

use af_agent::{Answer, Request};
use af_api::contract::{
    EditResult, ElementKind, ExportScope, ExportTheme, ExportWords, MultiplicityKind, OpenResult,
    PatternBall, PatternFormResult, PatternPreview, PatternUseAsk, PatternValue, SvgExport,
    TextField, WriteResult,
};
use af_api::{AgentContext, Core};
use af_layout::{Fonts, Style};

fn testdata(name: &str) -> String {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

/// A new case, open, and the SACM id of its G1.
fn case() -> (Core, String) {
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(
            core.new_case("Shell case", "Main argument"),
            OpenResult::Opened { .. }
        ),
        "setup"
    );
    let goal = core
        .outline()
        .expect("open")
        .rows
        .first()
        .map(|row| row.id.clone())
        .expect("G1");
    (core, goal)
}

fn value(token: &str, value: &str) -> PatternValue {
    PatternValue {
        token: token.to_owned(),
        value: value.to_owned(),
    }
}

fn ask(goal: Option<&str>) -> PatternUseAsk {
    PatternUseAsk {
        goal: goal.map(str::to_owned),
        values: vec![value("{list}", "the shell's command table")],
        balls: vec![
            PatternBall::Optional {
                element: "A1".to_owned(),
                within: Vec::new(),
                included: true,
            },
            PatternBall::Many {
                element: "G2".to_owned(),
                within: Vec::new(),
                instances: vec![
                    vec![value("{command}", "open_case")],
                    vec![value("{command}", "save_case")],
                ],
            },
        ],
        choices: Vec::new(),
        take_statement: true,
        instantiate: false,
    }
}

#[test]
fn the_form_says_what_a_use_asks_or_why_none_can_be_made() {
    let core = Core::without_fonts(Style::default(), "en");
    let PatternFormResult::Form { form } = core.pattern_form(&testdata("pattern-use.sacm.xmi"))
    else {
        panic!("a form");
    };
    assert_eq!(form.identifier, "argument-over-each-command");
    assert_eq!(form.version, "1.1");
    assert_eq!(form.name.as_deref(), Some("Argument over each command"));
    assert_eq!(form.parameters.len(), 1);
    assert_eq!(form.parameters[0].token, "{list}");
    assert_eq!(
        form.parameters[0].definition.as_deref(),
        Some("Where the shell's commands are listed.")
    );
    let balls: Vec<(&str, MultiplicityKind)> = form
        .balls
        .iter()
        .map(|ball| (ball.element.as_str(), ball.kind))
        .collect();
    assert_eq!(
        balls,
        [
            ("A1", MultiplicityKind::Optional),
            ("G2", MultiplicityKind::Many)
        ]
    );
    for (text, code) in [
        (
            testdata("sacm_example_core_argument.sacm.xmi"),
            "AF-EDIT-094",
        ),
        ("not a file".to_owned(), "AF-EDIT-094"),
    ] {
        assert_eq!(
            core.pattern_form(&text),
            PatternFormResult::Refused {
                code: code.to_owned(),
                line: None,
            }
        );
    }
}

#[test]
fn a_use_is_one_change_and_its_copy_is_listed_read_only() {
    let (mut core, goal) = case();
    let revision = core.revision();
    let text = testdata("pattern-use.sacm.xmi");
    // Asked at another revision, refused.
    assert_eq!(
        core.use_pattern(&text, &ask(Some(&goal)), revision + 1),
        EditResult::Refused {
            code: "AF-EDIT-009".to_owned()
        }
    );
    let EditResult::Applied { element, .. } = core.use_pattern(&text, &ask(Some(&goal)), revision)
    else {
        panic!("applied");
    };
    assert_eq!(element.as_deref(), Some(goal.as_str()));
    assert_eq!(core.outline().expect("open").rows.len(), 14);

    let packages = core.packages();
    let copy = packages
        .iter()
        .find(|package| package.pattern && package.kind == "AssuranceCasePackage")
        .expect("the copy");
    assert_eq!(copy.name.as_deref(), Some("Argument over each command"));
    // Its row opens the pattern's diagram (TP14); no architecture view.
    assert!(copy.opens && !copy.architecture);
    assert_eq!(copy.pattern_version.as_deref(), Some("1.1"));
    let module = packages
        .iter()
        .find(|package| package.pattern && package.kind == "ArgumentPackage")
        .expect("the copy's module");
    assert!(!module.opens);
    assert_eq!(module.pattern_version, None);
    assert_eq!(module.removal_refusal.as_deref(), Some("AF-EDIT-103"));
    assert_eq!(module.inside_refusal.as_deref(), Some("AF-EDIT-103"));
    // The case's own are as they were.
    assert!(
        packages
            .iter()
            .filter(|package| !package.pattern)
            .all(|package| package.removal_refusal.as_deref() != Some("AF-EDIT-103"))
    );

    // One undo step takes all of it back.
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert_eq!(core.outline().expect("open").rows.len(), 1);
    assert!(core.packages().iter().all(|package| !package.pattern));
}

fn context() -> AgentContext<'static> {
    AgentContext {
        answerer: "file-1",
        case: "shell.sacm",
        client: Some("Claude Code"),
        session: "s1",
        at: 1_764_000_000_000.0,
        mode: af_agent::modes::FILE,
    }
}

#[test]
fn an_agent_proposes_a_use_which_is_named_by_its_pattern_and_accepted() {
    let (mut core, goal) = case();
    let Ok(Answer::Overview(overview)) = core.answer(Request::CaseOverview, context()) else {
        panic!("overview");
    };
    let state = overview.of.state;
    let command = serde_json::json!({
        "command": "usePattern",
        "pattern": testdata("pattern-use.sacm.xmi"),
        "goal": goal,
        "package": null,
        "values": [{ "token": "{list}", "value": "the shell's command table" }],
        "balls": [
            { "ball": "optional", "element": "A1", "included": false },
            { "ball": "many", "element": "G2", "instances": [[{ "token": "{command}", "value": "open_case" }]] }
        ],
        "takeStatement": false,
        "language": "en"
    });
    let proposed = core.answer(
        Request::Propose(af_agent::ProposeRequest {
            commands: vec![af_agent::ProposedCommand(
                command.as_object().cloned().unwrap_or_default(),
            )],
            answers: Vec::new(),
            state,
            preview: Some(false),
            reviewer: None,
            after: None,
            new_pattern: None,
            why: None,
        }),
        context(),
    );
    let Ok(Answer::Proposed(filed)) = proposed else {
        panic!("{proposed:?}");
    };
    let id = filed.proposal.expect("filed");
    // Nothing is applied until the user accepts.
    assert_eq!(core.outline().expect("open").rows.len(), 1);
    let review = core.review().expect("a review");
    let change = &review.proposals[0].changes[0];
    assert_eq!(change.command, "usePattern");
    assert_eq!(
        change.texts,
        [
            "Argument over each command",
            "argument-over-each-command",
            "1.1"
        ]
    );
    // The Goal it is used on, alone, as an add names its parent (#878).
    let named: Vec<(&str, Option<&str>)> = change
        .elements
        .iter()
        .map(|element| (element.id.as_str(), element.identifier.as_deref()))
        .collect();
    assert_eq!(named, [(goal.as_str(), Some("G1"))]);
    // What it writes into the case, for the detail to quote (#884 review):
    // the value asked once, and the solid ball's one instance.
    assert_eq!(
        change.pattern_values,
        [value("{list}", "the shell's command table")]
    );
    assert_eq!(
        change.pattern_instances,
        [vec![value("{command}", "open_case")]]
    );
    // On a new top-level Goal: none, not the package it goes into.
    let package = core
        .packages()
        .into_iter()
        .find(|package| package.kind == "ArgumentPackage")
        .expect("the case's module")
        .id;
    let Ok(Answer::Overview(overview)) = core.answer(Request::CaseOverview, context()) else {
        panic!("overview");
    };
    let mut on_top = command.clone();
    on_top["goal"] = serde_json::Value::Null;
    on_top["package"] = serde_json::Value::String(package);
    let proposed = core.answer(
        Request::Propose(af_agent::ProposeRequest {
            commands: vec![af_agent::ProposedCommand(
                on_top.as_object().cloned().unwrap_or_default(),
            )],
            answers: Vec::new(),
            state: overview.of.state,
            preview: Some(false),
            reviewer: None,
            after: None,
            new_pattern: None,
            why: None,
        }),
        context(),
    );
    assert!(matches!(proposed, Ok(Answer::Proposed(_))), "{proposed:?}");
    let review = core.review().expect("a review");
    let top = &review.proposals[1].changes[0];
    assert_eq!(top.command, "usePattern");
    assert!(top.elements.is_empty(), "{:?}", top.elements);
    assert_eq!(top.texts, change.texts);
    assert!(matches!(
        core.accept_proposal(&id, None, None, 1_764_000_000_001.0),
        EditResult::Applied { .. }
    ));
    // G1, S1, C1 and one command's G2, C2, G3, G4 and Sn1.
    assert_eq!(core.outline().expect("open").rows.len(), 8);
    assert!(core.packages().iter().any(|package| package.pattern));
}

/// A problem inside a pattern package, written there by another tool, is
/// listed with no repair: the copy is read only (TP14).
#[test]
fn a_problem_inside_the_copy_offers_no_repair() {
    let pattern = sacm::xmi::read(
        testdata("pattern-use.sacm.xmi").as_bytes(),
        &sacm::xmi::ReadOptions::default().with_mode(sacm::xmi::Mode::Strict),
    )
    .expect("read")
    .into_document();
    let made = af_gsn::commands::new_case("Shell case", "Main argument").expect("made");
    let mut document = made.document;
    let shown = af_gsn::view::view(&document, "en");
    let values = vec![("{list}".to_owned(), "the table".to_owned())];
    let balls = vec![
        af_gsn::commands::BallAnswer::Optional {
            element: "A1".to_owned(),
            within: Vec::new(),
            included: false,
        },
        af_gsn::commands::BallAnswer::Many {
            element: "G2".to_owned(),
            within: Vec::new(),
            instances: vec![vec![("{command}".to_owned(), "open_case".to_owned())]],
        },
    ];
    let used = af_gsn::commands::use_pattern(
        &mut document,
        &shown,
        &af_gsn::commands::PatternUse {
            pattern: &pattern,
            goal: Some(&made.goal),
            package: None,
            values: &values,
            balls: &balls,
            choices: &[],
            take_statement: false,
            language: "en",
        },
        "en",
    )
    .expect("used");
    let copy = af_gsn::view::pattern_view(&document, &used.copy, "en").expect("the copy");
    let g3 = copy
        .nodes
        .iter()
        .find(|node| node.identifier == "G3")
        .map(|node| node.id.clone())
        .expect("the copy's G3");
    sacm::edit::apply(
        &mut document,
        sacm::edit::CreateTaggedValue::new(
            g3.as_str(),
            sacm::model::LangString::new("assuranceForge.gsn.identifier"),
            sacm::model::LangString::new("G2"),
        ),
    )
    .expect("tagged");
    // A Resource in the copy that nothing cites (AF-REG-003).
    let artifacts = sacm::edit::apply(
        &mut document,
        sacm::edit::CreateArtifactPackage::new(
            used.copy.as_str(),
            sacm::model::LangString::new("Artifacts"),
        ),
    )
    .expect("an artifact package")
    .created_ids()[0]
        .clone();
    sacm::edit::apply(
        &mut document,
        sacm::edit::CreateResource::new(artifacts.clone(), sacm::model::LangString::new("Unused"))
            .with_location(sacm::model::LangString::new("docs/unused.md")),
    )
    .expect("a resource");
    // And an Artifact there that nothing cites (AF-REG-005, #1407).
    let artifact = sacm::edit::apply(
        &mut document,
        sacm::edit::CreateArtifact::new(artifacts, sacm::model::LangString::new("Unused report")),
    )
    .expect("an artifact")
    .created_ids()[0]
        .clone();
    let written =
        sacm::xmi::write(&document, &sacm::xmi::WriteOptions::default()).expect("written");
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(matches!(
        core.open(written.as_bytes()),
        OpenResult::Opened { .. }
    ));
    let problems = core.problems().expect("open").problems;
    let clash = problems
        .iter()
        .find(|problem| problem.code == "AF-GSN-009")
        .expect("the copy's clash");
    assert!(clash.repairs.is_empty(), "{:?}", clash.repairs);
    // Nor does a register's problem there: the Resource is not removed.
    let uncited = problems
        .iter()
        .find(|problem| problem.code == "AF-REG-003")
        .expect("the copy's uncited resource");
    assert!(uncited.repairs.is_empty(), "{:?}", uncited.repairs);
    let unused = problems
        .iter()
        .find(|problem| problem.code == "AF-REG-005")
        .expect("the copy's uncited artifact");
    assert!(unused.repairs.is_empty(), "{:?}", unused.repairs);
    // Asked anyway, as an agent may, the removal is refused as the copy's.
    let revision = core.revision();
    assert!(matches!(
        core.remove_artifact(artifact.as_str(), revision),
        af_api::contract::EditResult::Refused { code } if code == "AF-EDIT-103"
    ));
}

fn fonts() -> Fonts {
    let font = |name: &str| {
        let path = format!("{}/../../testdata/fonts/{name}", env!("CARGO_MANIFEST_DIR"));
        std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
    };
    Fonts::new(
        font("IBMPlexSans-Regular.ttf"),
        font("IBMPlexSans-SemiBold.ttf"),
        font("AFTestSansJP-Regular.ttf"),
        font("AFTestSansJP-SemiBold.ttf"),
        font("IBMPlexMono-Regular.ttf"),
    )
    .unwrap_or_else(|error| panic!("setup: {error:?}"))
}

/// A new case with the fonts, open, and the SACM id of its G1.
fn drawn_case() -> (Core, String) {
    let mut core = Core::new(fonts(), Style::default(), "en");
    assert!(
        matches!(
            core.new_case("Shell case", "Main argument"),
            OpenResult::Opened { .. }
        ),
        "setup"
    );
    let goal = core
        .outline()
        .expect("open")
        .rows
        .first()
        .map(|row| row.id.clone())
        .expect("G1");
    (core, goal)
}

fn node_ids(diagram: &af_api::contract::Diagram) -> Vec<String> {
    let mut ids: Vec<String> = diagram.nodes.iter().map(|node| node.id.clone()).collect();
    ids.sort();
    ids
}

#[test]
fn the_preview_is_the_goals_branch_as_the_use_leaves_it_and_changes_nothing() {
    let (mut core, goal) = drawn_case();
    let revision = core.revision();
    let layout = core.diagram().expect("drawn").layout;
    let text = testdata("pattern-use.sacm.xmi");
    let PatternPreview::Preview {
        diagram,
        added,
        added_lines,
        changed,
    } = core.pattern_preview(&text, &ask(Some(&goal)))
    else {
        panic!("a preview");
    };
    // Every line of the branch is the use's: the case had none.
    let mut lines: Vec<String> = diagram
        .edges
        .iter()
        .map(|edge| edge.relationship.clone())
        .collect();
    lines.sort();
    lines.dedup();
    let mut sorted_lines = added_lines.clone();
    sorted_lines.sort();
    assert_eq!(sorted_lines, lines);
    assert!(!lines.is_empty());
    // Nothing of the case changed: its revision, its diagram, its history.
    assert_eq!(core.revision(), revision);
    assert_eq!(core.diagram().expect("drawn").layout, layout);
    assert_eq!(core.outline().expect("open").rows.len(), 1);
    assert!(!core.history().can_undo);
    // The Goal whose statement it takes, and every other node added.
    assert_eq!(changed, std::slice::from_ref(&goal));
    let mut expected_added = node_ids(&diagram);
    expected_added.retain(|id| *id != goal);
    let mut sorted_added = added.clone();
    sorted_added.sort();
    assert_eq!(sorted_added, expected_added);
    assert!(!added.is_empty());

    // The use itself leaves what the preview showed: the same nodes, and
    // the case held nothing else.
    let previewed = node_ids(&diagram);
    assert!(matches!(
        core.use_pattern(&text, &ask(Some(&goal)), revision),
        EditResult::Applied { .. }
    ));
    assert_eq!(node_ids(&core.diagram().expect("drawn").diagram), previewed);

    // A Goal with support below it now: refused as the use is.
    assert_eq!(
        core.pattern_preview(&text, &ask(Some(&goal))),
        PatternPreview::Refused {
            code: "AF-EDIT-097".to_owned()
        }
    );
    assert_eq!(
        core.pattern_preview("not a file", &ask(Some(&goal))),
        PatternPreview::Refused {
            code: "AF-EDIT-094".to_owned()
        }
    );
}

/// #1222: the preview is in the languages the use builds. In a case in
/// English and German shown in Japanese, a pattern in English and Japanese
/// is built in English, so that is what the preview draws.
#[test]
fn issue_1222_the_preview_is_in_the_languages_the_use_builds() {
    let case = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name lang="en" content="Case"/>
  <argumentPackage xmi:id="p"><name lang="en" content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="top">
      <name lang="de" content="Sicher"/>
      <description xmi:id="d_top"><content><value lang="en" content="Safe"/></content></description>
    </argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;
    let mut core = Core::new(fonts(), Style::default(), "ja");
    assert!(
        matches!(core.open(case.as_bytes()), OpenResult::Opened { .. }),
        "setup"
    );
    let drawn = |diagram: &af_api::contract::Diagram| {
        diagram
            .nodes
            .iter()
            .flat_map(|node| &node.text)
            .map(|line| line.text.as_str())
            .collect::<Vec<_>>()
            .join(" ")
    };
    let text = testdata("pattern-use.sacm.xmi");
    let ask = ask(Some("top"));
    let PatternPreview::Preview { diagram, .. } = core.pattern_preview(&text, &ask) else {
        panic!("a preview");
    };
    let previewed = drawn(&diagram);
    assert!(previewed.contains("open_case"), "{previewed}");
    assert!(!previewed.contains('は'), "{previewed}");
    assert!(matches!(
        core.use_pattern(&text, &ask, core.revision()),
        EditResult::Applied { .. }
    ));
    assert_eq!(drawn(&core.diagram().expect("drawn").diagram), previewed);
}

#[test]
fn the_preview_of_a_use_on_a_counter_goal_holds_none_of_what_it_challenges() {
    // CG thin, with no support of its own, challenges G trap, which has
    // support below it: the challenge runs up, not down the branch.
    let text = testdata("challenges.sacm.xmi");
    let incident = text
        .lines()
        .find(|line| line.contains(r#"xmi:id="e_incident""#))
        .expect("setup: e_incident");
    let case = text.replace(incident, "");
    let mut core = Core::new(fonts(), Style::default(), "en");
    assert!(
        matches!(core.open(case.as_bytes()), OpenResult::Opened { .. }),
        "setup"
    );
    let PatternPreview::Preview { diagram, added, .. } =
        core.pattern_preview(&testdata("pattern-use.sacm.xmi"), &ask(Some("cg_thin")))
    else {
        panic!("a preview");
    };
    let shown = node_ids(&diagram);
    for challenged in ["g_trap", "sn_trials", "g_top", "s_hazards"] {
        assert!(
            !shown.iter().any(|id| id == challenged),
            "{challenged} in {shown:?}"
        );
    }
    let mut expected = shown.clone();
    expected.retain(|id| id != "cg_thin");
    let mut sorted_added = added.clone();
    sorted_added.sort();
    assert_eq!(sorted_added, expected);
    assert!(shown.iter().any(|id| id == "cg_thin"));
}

#[test]
fn the_preview_of_a_use_on_a_new_goal_keeps_the_cases_statement_apart() {
    let (mut core, goal) = drawn_case();
    let mut asked = ask(None);
    asked.take_statement = false;
    let PatternPreview::Preview {
        diagram,
        added,
        changed,
        ..
    } = core.pattern_preview(&testdata("pattern-use.sacm.xmi"), &asked)
    else {
        panic!("a preview");
    };
    // A new top-level Goal: G1 is not in its branch, and nothing is changed.
    assert!(changed.is_empty());
    assert!(!added.contains(&goal));
    assert!(!node_ids(&diagram).contains(&goal));
    assert_eq!(node_ids(&diagram).len(), added.len());
}

#[test]
fn the_copys_row_shows_the_patterns_diagram_which_no_export_takes() {
    let (mut core, goal) = drawn_case();
    let revision = core.revision();
    assert!(matches!(
        core.use_pattern(
            &testdata("pattern-use.sacm.xmi"),
            &ask(Some(&goal)),
            revision
        ),
        EditResult::Applied { .. }
    ));
    let case_nodes = node_ids(&core.diagram().expect("drawn").diagram);
    let copy = core
        .packages()
        .into_iter()
        .find(|package| package.pattern && package.opens)
        .expect("the copy's row");
    assert!(core.show_package(Some(&copy.id)));
    let shown = core.diagram().expect("drawn");
    assert_eq!(shown.package.as_deref(), Some(copy.id.as_str()));
    // The pattern as it was copied: its nine nodes, none of the case's.
    assert_eq!(shown.diagram.nodes.len(), 9);
    assert!(
        shown
            .diagram
            .nodes
            .iter()
            .all(|node| !case_nodes.contains(&node.id))
    );
    // Nothing is added to it from its canvas (AF-EDIT-103).
    let EditResult::Refused { code } = core.add(None, ElementKind::Goal, core.revision()) else {
        panic!("refused");
    };
    assert_eq!(code, "AF-EDIT-103");
    // The whole case shown again: the case's own nodes.
    assert!(core.show_package(None));
    assert_eq!(
        node_ids(&core.diagram().expect("drawn").diagram),
        case_nodes
    );
    // Every module's export draws the case's argument, not the pattern's.
    assert_eq!(module_files(&mut core), ["Main argument.svg"]);
}

#[test]
fn the_copy_shown_stays_after_a_command_and_is_what_its_export_draws() {
    let (mut core, goal) = drawn_case();
    let revision = core.revision();
    assert!(matches!(
        core.use_pattern(
            &testdata("pattern-use.sacm.xmi"),
            &ask(Some(&goal)),
            revision
        ),
        EditResult::Applied { .. }
    ));
    let copy = core
        .packages()
        .into_iter()
        .find(|package| package.pattern && package.opens)
        .expect("the copy's row");
    assert!(core.show_package(Some(&copy.id)));
    // A command of the case leaves the pattern's diagram shown.
    assert!(matches!(
        core.set_text(&goal, TextField::Name, "ShellChecked"),
        EditResult::Applied { .. }
    ));
    let shown = core.diagram().expect("drawn");
    assert_eq!(shown.package.as_deref(), Some(copy.id.as_str()));
    assert_eq!(shown.diagram.nodes.len(), 9);
    // Its export is the pattern's diagram: one Solution, not the case's two.
    let svg = match core
        .export_svg(&svg_request(ExportScope::Shown))
        .unwrap_or_else(|code| panic!("{code}"))
    {
        af_export::Export::Svg { file, .. } => format!("{}{}", file.before, file.after),
        _ => panic!("one SVG"),
    };
    assert!(svg.contains("Module Argument over each command of"));
    assert!(svg.contains("id=\"af-Sn1\""));
    assert!(!svg.contains("id=\"af-Sn2\""));
}

/// An SVG export of `scope`.
fn svg_request(scope: ExportScope) -> SvgExport {
    let words = |text: &str| text.to_owned();
    SvgExport {
        scope,
        theme: ExportTheme::Light,
        file: "shell.sacm".to_owned(),
        words: ExportWords {
            case_title: words("Case {case}"),
            module_title: words("Module {module} of {case}"),
            description: words("{goals} goals"),
            unnamed_case: words("Unnamed case"),
            unnamed_module: words("Unnamed module"),
            case_architecture_title: words("Architecture of {case}"),
            module_architecture_title: words("Architecture of {module} of {case}"),
            architecture_description: words("{modules} modules"),
            notice: words("Drawn by {version}."),
            fragment_title: words("{title}, part {fragment}"),
            separator: words(" + "),
        },
        split: None,
    }
}

/// The files every module's export makes of `core`'s case.
fn module_files(core: &mut Core) -> Vec<String> {
    match core
        .export_svg(&svg_request(ExportScope::Modules))
        .unwrap_or_else(|code| panic!("{code}"))
    {
        af_export::Export::Zip { files, .. } => files.into_iter().map(|(name, _)| name).collect(),
        af_export::Export::Svg { name, .. } => vec![name],
        _ => panic!("an SVG export"),
    }
}

/// #876: a node of the copy shown, selected, reads from the pattern's view,
/// read only: its texts and marks, every edit refused with AF-EDIT-103,
/// and no review; a line of it reads too. Nothing of it is changed.
#[test]
fn a_node_of_the_copy_reads_its_properties_read_only() {
    let (mut core, goal) = drawn_case();
    let revision = core.revision();
    assert!(matches!(
        core.use_pattern(
            &testdata("pattern-use.sacm.xmi"),
            &ask(Some(&goal)),
            revision
        ),
        EditResult::Applied { .. }
    ));
    // The case's own Goal: editable, and reviewed.
    let own = core.element(&goal).expect("the case's G1");
    assert_eq!(own.edit_refusal, None);
    assert!(own.sccg.is_some());
    let copy = core
        .packages()
        .into_iter()
        .find(|package| package.pattern && package.opens)
        .expect("the copy's row");
    assert!(core.show_package(Some(&copy.id)));
    let shown = core.diagram().expect("drawn").diagram;
    // Every node of the pattern's diagram is read, read only.
    let read: Vec<_> = shown
        .nodes
        .iter()
        .map(|node| {
            core.element(&node.id)
                .unwrap_or_else(|| panic!("{} is read", node.id))
        })
        .collect();
    for details in &read {
        let read_only = Some("AF-EDIT-103");
        assert_eq!(details.edit_refusal.as_deref(), read_only, "{}", details.id);
        for refusal in [
            &details.undeveloped_refusal,
            &details.uninstantiated_refusal,
            &details.supported_by_contract_refusal,
            &details.public_refusal,
            &details.multiplicity_label_refusal,
            &details.participant_refusal,
            &details.term_context_refusal,
        ] {
            assert_eq!(refusal.as_deref(), read_only, "{}", details.id);
        }
        assert!(details.sccg.is_none(), "{} is not reviewed", details.id);
        assert!(details.public_narrowing.is_none() && details.public_widening.is_none());
    }
    // A Solution of the copy stops citing nothing (W104, AF-EDIT-103).
    let solution = read
        .iter()
        .find(|details| details.kind == af_api::contract::NodeKind::Solution)
        .expect("the copy's Sn1");
    let before = core.revision();
    let answer = core.stop_citing(&solution.id, "anything");
    assert!(
        matches!(&answer, EditResult::Refused { code } if code == "AF-EDIT-103"),
        "{answer:?} {}",
        solution.id
    );
    assert_eq!(core.revision(), before);
    // G2 as the pattern draws it: its statement with its token, its ball,
    // label and participant text.
    let g2 = read
        .iter()
        .find(|details| details.identifier == "G2")
        .expect("the copy's G2");
    assert_eq!(g2.kind, af_api::contract::NodeKind::Goal);
    assert_eq!(
        g2.statement.as_deref(),
        Some("{command} checks its arguments and acts only on the open case.")
    );
    assert!(g2.uninstantiated);
    assert_eq!(g2.multiplicity, Some(MultiplicityKind::Many));
    assert_eq!(
        g2.multiplicity_label.as_deref(),
        Some("one per command (99)")
    );
    assert_eq!(
        g2.participant.as_deref(),
        Some("The claim made once for each command C1 lists.")
    );
    // A line of the copy reads as one of the pattern's.
    let line = shown.edges.first().expect("a line");
    let relationship = core
        .relationship(&line.relationship)
        .expect("the copy's line is read");
    assert!(
        relationship
            .target
            .is_some_and(|end| end.identifier.is_some())
    );
    // No edit sent for it is made: the case's view does not draw the copy,
    // so each names no node of the case (AF-EDIT-011), and nothing changes.
    let at = core.revision();
    for (field, text) in [
        (TextField::Identifier, "G9"),
        (TextField::Name, "Renamed"),
        (TextField::Statement, "Changed"),
    ] {
        let made = core.set_text(&g2.id, field, text);
        assert!(
            matches!(made, EditResult::Refused { ref code } if code == "AF-EDIT-011"),
            "{field:?}: {made:?}"
        );
    }
    let made = core.set_undeveloped(&g2.id, true, at);
    assert!(
        matches!(made, EditResult::Refused { ref code } if code == "AF-EDIT-011"),
        "{made:?}"
    );
    assert_eq!(core.revision(), at);
    assert_eq!(
        core.element(&g2.id).expect("G2 again").statement,
        g2.statement
    );
}

/// The 99-command pattern's answers (T7): open_case with two threats, its
/// files claim and one test; save_case with one threat and four tests.
fn nested_ask(goal: &str) -> PatternUseAsk {
    let rows = |count: usize| vec![Vec::new(); count];
    PatternUseAsk {
        goal: Some(goal.to_owned()),
        values: Vec::new(),
        balls: vec![
            PatternBall::Many {
                element: "G2".to_owned(),
                within: Vec::new(),
                instances: vec![
                    vec![value("{command}", "open_case")],
                    vec![value("{command}", "save_case")],
                ],
            },
            PatternBall::Many {
                element: "C2".to_owned(),
                within: vec![0],
                instances: rows(2),
            },
            PatternBall::Many {
                element: "Sn1".to_owned(),
                within: vec![0],
                instances: rows(1),
            },
            PatternBall::Optional {
                element: "G4".to_owned(),
                within: vec![0],
                included: true,
            },
            PatternBall::Many {
                element: "C2".to_owned(),
                within: vec![1],
                instances: rows(1),
            },
            PatternBall::Many {
                element: "Sn1".to_owned(),
                within: vec![1],
                instances: rows(4),
            },
            PatternBall::Optional {
                element: "G4".to_owned(),
                within: vec![1],
                included: false,
            },
        ],
        choices: Vec::new(),
        take_statement: true,
        instantiate: false,
    }
}

#[test]
fn a_ball_under_a_ball_is_asked_previewed_and_used_per_outer_instance() {
    let (mut core, goal) = drawn_case();
    let text = testdata("pattern-file.sacm.xmi");
    let PatternFormResult::Form { form } = core.pattern_form(&text) else {
        panic!("a form: T7 lifts AF-EDIT-099");
    };
    let balls: Vec<(&str, Option<&str>)> = form
        .balls
        .iter()
        .map(|ball| (ball.element.as_str(), ball.within.as_deref()))
        .collect();
    assert_eq!(
        balls,
        [
            ("G2", None),
            ("C2", Some("G2")),
            ("Sn1", Some("G2")),
            ("G4", Some("G2"))
        ]
    );
    let revision = core.revision();
    let PatternPreview::Preview { diagram, .. } = core.pattern_preview(&text, &nested_ask(&goal))
    else {
        panic!("a preview");
    };
    // G1, S1, C1; open_case: G2, 2 × C2, G3, G4, Sn1; save_case: G2, C2,
    // G3, 4 × Sn1. Each command's answers its own: open_case's taken for
    // both would make 15.
    assert_eq!(diagram.nodes.len(), 16);
    assert_eq!(core.revision(), revision);
    // An inner ball answered once for both commands, as T4 asked a ball:
    // refused, the preview as the use.
    let mut flat = nested_ask(&goal);
    flat.balls.truncate(4);
    for ball in &mut flat.balls {
        match ball {
            PatternBall::Many { within, .. } | PatternBall::Optional { within, .. } => {
                within.clear();
            }
        }
    }
    assert_eq!(
        core.pattern_preview(&text, &flat),
        PatternPreview::Refused {
            code: "AF-EDIT-101".to_owned()
        }
    );
    assert_eq!(
        core.use_pattern(&text, &flat, revision),
        EditResult::Refused {
            code: "AF-EDIT-101".to_owned()
        }
    );
    let previewed = node_ids(&diagram);
    assert!(matches!(
        core.use_pattern(&text, &nested_ask(&goal), revision),
        EditResult::Applied { .. }
    ));
    assert_eq!(node_ids(&core.diagram().expect("drawn").diagram), previewed);
    // One undo step.
    assert!(core.history().can_undo);
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert_eq!(core.outline().expect("open").rows.len(), 1);
}

#[test]
fn an_agent_proposes_a_use_with_answers_per_outer_instance() {
    let (mut core, goal) = case();
    let Ok(Answer::Overview(overview)) = core.answer(Request::CaseOverview, context()) else {
        panic!("overview");
    };
    // The input `propose` takes: `within` names the outer instance, and is
    // left out for a ball no solid ball holds, as before T7.
    let command = serde_json::json!({
        "command": "usePattern",
        "pattern": testdata("pattern-hazards.sacm.xmi"),
        "goal": goal,
        "package": null,
        "values": [
            { "token": "{system}", "value": "the engine system" },
            { "token": "{software}", "value": "the fuel control software" }
        ],
        "balls": [
            { "ball": "many", "element": "G3", "instances": [
                [{ "token": "{hazard}", "value": "fuel starvation" }],
                [{ "token": "{hazard}", "value": "fuel exhaustion" }]
            ] },
            { "ball": "optional", "element": "C3", "within": [0], "included": true },
            { "ball": "many", "element": "G4", "within": [0], "instances": [
                [{ "token": "{contribution}", "value": "Fuel distribution management" }],
                [{ "token": "{contribution}", "value": "Fuel pump management" }],
                [{ "token": "{contribution}", "value": "Fuel cut-off valve management" }]
            ] },
            { "ball": "optional", "element": "C3", "within": [1], "included": false },
            { "ball": "many", "element": "G4", "within": [1], "instances": [
                [{ "token": "{contribution}", "value": "Fuel monitoring management" }],
                [{ "token": "{contribution}", "value": "Fuel jettison management" }]
            ] }
        ],
        "takeStatement": true,
        "language": "en"
    });
    let proposed = core.answer(
        Request::Propose(af_agent::ProposeRequest {
            commands: vec![af_agent::ProposedCommand(
                command.as_object().cloned().unwrap_or_default(),
            )],
            answers: Vec::new(),
            state: overview.of.state,
            preview: Some(false),
            reviewer: None,
            after: None,
            new_pattern: None,
            why: None,
        }),
        context(),
    );
    let Ok(Answer::Proposed(filed)) = proposed else {
        panic!("{proposed:?}");
    };
    let id = filed.proposal.expect("filed");
    // The detail quotes every instance: two hazards, then five
    // contributions.
    let review = core.review().expect("a review");
    assert_eq!(review.proposals[0].changes[0].pattern_instances.len(), 7);
    assert!(matches!(
        core.accept_proposal(&id, None, None, 1_764_000_000_001.0),
        EditResult::Applied { .. }
    ));
    // G1, C1, A1, G2, S1; per hazard G3 and S2; C3 once; 3 + 2
    // contributions.
    assert_eq!(core.outline().expect("open").rows.len(), 15);
}

#[test]
fn w109_a_line_of_the_kept_copy_is_not_described() {
    let (mut core, goal) = case();
    let revision = core.revision();
    let text = testdata("pattern-use.sacm.xmi");
    assert!(
        matches!(
            core.use_pattern(&text, &ask(Some(&goal)), revision),
            EditResult::Applied { .. }
        ),
        "setup"
    );
    let WriteResult::Written { xmi: before, .. } = core.write() else {
        panic!("setup: written");
    };
    let copied: Vec<String> = before
        .split("xmi:id=\"")
        .skip(1)
        .filter_map(|rest| rest.split('"').next().map(str::to_owned))
        .filter(|id| {
            core.relationship(id)
                .is_some_and(|line| line.description_refusal.as_deref() == Some("AF-EDIT-011"))
        })
        .collect();
    assert!(!copied.is_empty(), "the copy has lines");
    for id in copied {
        assert_eq!(
            core.set_text_in(&id, TextField::Statement, "Text.", "en"),
            EditResult::Refused {
                code: "AF-EDIT-011".to_owned()
            }
        );
    }
    let WriteResult::Written { xmi: after, .. } = core.write() else {
        panic!("written");
    };
    assert_eq!(after, before);
}

/// #1770: a pattern refused for a line names the line.
#[test]
fn issue_1770_a_pattern_refused_for_a_line_names_it() {
    let core = Core::without_fonts(Style::default(), "en");
    let name = r#"<name content="I1" />"#;
    let text = testdata("pattern-use.sacm.xmi").replace(
        name,
        &format!(
            r#"{name}<note xmi:id="n_I1"><content><value xmi:type="sacm:ExpressionLangString" expression="term_list" /></content></note>"#
        ),
    );
    assert_eq!(
        core.pattern_form(&text),
        PatternFormResult::Refused {
            code: "AF-EDIT-145".to_owned(),
            line: Some("G1 – S1, G2".to_owned()),
        }
    );
}
