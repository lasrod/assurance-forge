//! Review reports (milestone 4, step 4, G1): a review written and read back
//! with nothing lost, its format and every command's shape held by
//! fixtures, each refusal made to fire and made not to (RR1 to RR3), and
//! what comes back checked against a changed case (RR4, RR5).
//!
//! Set `AF_UPDATE_FIXTURES=1` to write the fixtures again after a change to
//! the format, which is then a new version.

use af_gsn::ElementKind;
use af_gsn::commands::{AcpKind, TextField};
use af_gsn::view::view;
use af_review::challenge::Ending;
use af_review::report::{
    self, BYTES_MAX, COMMAND_UNKNOWN, FIELD_UNKNOWN, ID_TWICE, MALFORMED, NOT_A_REPORT,
    PASS_NOT_IN_PROFILE, TOO_LARGE, VERSION_UNKNOWN,
};
use af_review::{
    Case, Content, Doubt, ID_MAX, ProposalState, ProposalStatus, RequestKind, RequestScope,
    RequestStatus, Review, State, Status,
};
use af_sccg::{Catalogue, built_in};
use af_session::{Command, PatternBall, PatternTopic, PatternValue, Session, Step};
use af_terms::edit::TermField;
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};
use serde_json::Value;

const CASE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1">
      <name content="G1"/>
      <description xmi:id="d_G1"><content><value lang="en" content="The brake is safe."/></content></description>
    </argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G2"><name content="G2"/>
      <description xmi:id="d_G2"><content><value lang="en" content="Loss of braking is mitigated."/></content></description>
    </argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1"><name content="Sn1"/>
      <description xmi:id="d_Sn1"><content><value lang="en" content="Brake test report."/></content></description>
    </argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1" source="G2" target="G1"><name content="I1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E1" source="Sn1" target="G2"><name content="E1"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;

fn parse() -> Document {
    match xmi::read(
        CASE.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    ) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {error:?}"),
    }
}

fn catalogue() -> &'static Catalogue {
    built_in().unwrap_or_else(|error| panic!("{error:?}"))
}

/// The first pass of `profile`, and its first guideline.
fn first(profile: &str) -> (Option<String>, Vec<String>) {
    let profile = catalogue()
        .review_profiles
        .iter()
        .find(|each| each.id == profile)
        .unwrap_or_else(|| panic!("{profile}"));
    match profile.review_passes.first() {
        Some(pass) => (Some(pass.id.clone()), pass.guideline_ids[..1].to_vec()),
        None => (None, profile.guideline_ids[..1].to_vec()),
    }
}

fn with_case<T>(document: &Document, run: impl FnOnce(Case<'_>) -> T) -> T {
    let view = view(document, "en");
    run(Case {
        document,
        view: &view,
        catalogue: catalogue(),
    })
}

fn set_statement(session: &mut Session, element: &str, text: &str) {
    let now = view(session.document(), "en");
    if let Err(error) = session.set_text(&now, element, TextField::Statement, text, "en") {
        panic!("{error}");
    }
}

/// A review of every kind of thing a report holds, and the case it ends on:
/// F1 open on G2; F2 on G1, resolved; Sn1's first pass found clean; P1
/// accepted, P2 rejected, P3 open and current against the case after P1;
/// R1 of G2's branch withdrawn, R2 replaced by R3 of G1, active.
fn reviewed() -> (Review, Session) {
    let mut case = Session::new(parse(), 1);
    let mut review = Review::new();
    let (_, claim) = first("claim_review");
    let (evidence_pass, _) = first("evidence_review");
    with_case(case.document(), |at| {
        let content = Content {
            guidelines: claim.clone(),
            problem: "Vague.".to_owned(),
            repair: Some("Say which hazard.".to_owned()),
            doubt: None,
        };
        review
            .file_by(
                at,
                "G2",
                content.clone(),
                Some("Ana"),
                Some("Claude Code"),
                1.0,
            )
            .map(|_| ())?;
        review.file(at, "G1", content, None, 2.0).map(|_| ())?;
        review
            .mark_nothing_found(at, "Sn1", evidence_pass.as_deref(), Some("Bo"), 3.0)
            .map(|_| ())
    })
    .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    review
        .resolve("F2", Some("Bo"), Some("Reworded."), 4.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    // A later review's agent says F1 still applies (MF18).
    let pass = review
        .finding("F1")
        .and_then(|finding| finding.pass.clone());
    review
        .still_applies_by("F1", "G2", pass.as_deref(), None, Some("Claude Code"), 4.05)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    with_case(case.document(), |at| {
        let ask = |review: &mut Review, scope, nodes: &[&str], by, when| {
            let nodes = nodes.iter().map(|node| (*node).to_owned()).collect();
            review.ask(at, scope, nodes, by, when).map(|_| ())
        };
        ask(
            &mut review,
            RequestScope::Branch,
            &["G2", "Sn1"],
            Some("Ana"),
            4.1,
        )?;
        review.withdraw_request("R1", 4.2).map(|_| ())?;
        ask(
            &mut review,
            RequestScope::Case,
            &["G1", "G2", "Sn1"],
            None,
            4.3,
        )?;
        ask(&mut review, RequestScope::Element, &["G1"], Some("Cy"), 4.4)
    })
    .unwrap_or_else(|refusal| panic!("{refusal:?}"));

    // P1, accepted: G1 reworded.
    let made = |review: &mut Review, case: &Session, text: &str, at: f64| {
        let id = review
            .start(case.document(), Some("F1"), Some("Ana"), at)
            .unwrap_or_else(|refusal| panic!("{refusal:?}"))
            .id
            .clone();
        let mut copy = Session::unbounded(case.document().clone(), case.revision());
        set_statement(&mut copy, "G1", text);
        review
            .record(copy.steps())
            .unwrap_or_else(|refusal| panic!("{refusal:?}"));
        review
            .close(case.document(), copy.document(), at)
            .unwrap_or_else(|refusal| panic!("{refusal:?}"));
        id
    };
    let p1 = made(&mut review, &case, "The brake is acceptably safe.", 5.0);
    review
        .accept(&p1, &mut case, "en", None, Some("Ana"), 6.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let p2 = made(&mut review, &case, "The brake is perfect.", 7.0);
    review
        .reject(&p2, Some("Bo"), Some("Overclaims."), 8.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    made(&mut review, &case, "The brake is safe enough.", 9.0);
    (review, case)
}

fn written(review: &Review, case: &Document) -> Vec<u8> {
    report::write(
        review,
        case,
        "brake.sacm.xmi",
        &catalogue().sccg_version,
        10.0,
    )
}

/// `bytes` read against `case` and taken into a new review, as a session
/// takes a report in (RR6).
fn read_back(bytes: &[u8], case: &Document) -> Review {
    let kept = with_case(case, |at| report::read(bytes, at))
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let mut review = Review::new();
    review.restore(kept, case);
    review
}

fn refusal(bytes: &[u8]) -> (&'static str, Vec<String>) {
    let case = parse();
    match with_case(&case, |at| report::read(bytes, at)) {
        Ok(_) => panic!("read: {}", String::from_utf8_lossy(bytes)),
        Err(refusal) => (refusal.code, refusal.arguments),
    }
}

/// The report of `reviewed` as JSON, changed by `change`, as bytes.
fn changed(change: impl FnOnce(&mut Value)) -> Vec<u8> {
    let (review, case) = reviewed();
    let mut value: Value = serde_json::from_slice(&written(&review, case.document()))
        .unwrap_or_else(|error| panic!("{error}"));
    change(&mut value);
    serde_json::to_vec(&value).unwrap_or_default()
}

fn fixture(name: &str, bytes: &[u8]) {
    let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    if std::env::var_os("AF_UPDATE_FIXTURES").is_some() {
        std::fs::write(&path, bytes).unwrap_or_else(|error| panic!("{path}: {error}"));
    }
    let held = std::fs::read(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
    assert_eq!(
        String::from_utf8_lossy(&held).replace("\r\n", "\n"),
        String::from_utf8_lossy(bytes),
        "{name}: the format changed; a change is a new version"
    );
}

#[test]
fn rr1_rr5_a_review_reads_back_with_nothing_lost() {
    let (review, case) = reviewed();
    let back = read_back(&written(&review, case.document()), case.document());
    assert_eq!(back.findings(), review.findings());
    assert_eq!(back.marks(), review.marks());
    // Every request, with how it ended; R3 active.
    assert_eq!(back.requests(), review.requests());
    assert_eq!(back.requests().len(), 3);
    assert_eq!(
        back.active_request().map(|request| request.id.as_str()),
        Some("R3")
    );
    assert_eq!(
        back.requests()[1].status,
        RequestStatus::Replaced { at: 4.4 }
    );
    assert_eq!(back.next_request(), "R4");
    // Every proposal, open, accepted and rejected, with its commands, notes
    // and who; an accepted one's revision is its session's, not written.
    assert_eq!(back.proposals().len(), 3);
    for (back, made) in back.proposals().iter().zip(review.proposals()) {
        assert_eq!(
            (&back.id, &back.answers, &back.by, &back.steps),
            (&made.id, &made.answers, &made.by, &made.steps)
        );
        assert_eq!(
            (back.made_at, back.edited_at),
            (made.made_at, made.edited_at)
        );
        let status = match &made.status {
            ProposalStatus::Accepted { at, by, .. } => ProposalStatus::Accepted {
                at: *at,
                by: by.clone(),
                revision: None,
            },
            other => other.clone(),
        };
        assert_eq!(back.status, status);
    }
    // P3 was made against the case it is read against: current.
    let p3 = back.proposal("P3").unwrap_or_else(|| panic!("P3"));
    assert_eq!(
        back.proposal_state(p3, case.document()),
        ProposalState::Current
    );
    // The next ids follow the report's.
    let mut back = back;
    let next = with_case(case.document(), |at| {
        let (_, claim) = first("claim_review");
        back.file(
            at,
            "G2",
            Content {
                guidelines: claim,
                problem: "Again.".to_owned(),
                repair: None,
                doubt: None,
            },
            None,
            11.0,
        )
        .map(|finding| finding.id.clone())
    });
    assert_eq!(next.ok().as_deref(), Some("F3"));
}

#[test]
fn rr1_the_format_is_held_by_a_fixture() {
    let (review, case) = reviewed();
    let bytes = written(&review, case.document());
    fixture("report-v13-reviewed.json", &bytes);
    let value: Value = serde_json::from_slice(&bytes).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(value["format"], "assurance-forge-review");
    assert_eq!(value["version"], report::VERSION);
    assert_eq!(
        value["findings"][0]["stillApplies"],
        serde_json::json!({ "at": 4.05, "by": null, "client": "Claude Code" })
    );
    assert!(value["findings"][1].get("stillApplies").is_none());
    assert_eq!(value["reviewers"], serde_json::json!(["Ana", "Bo", "Cy"]));
    assert_eq!(value["next"]["request"], 4);
    assert_eq!(value["requests"][0]["status"]["state"], "withdrawn");
    assert_eq!(value["requests"][2]["status"]["state"], "active");
    assert_eq!(
        value["case"]["digest"].as_str().map(str::to_owned),
        report::digest(case.document())
    );
}

/// Every command a proposal may hold, with made-up ids.
fn every_command() -> Vec<Command> {
    let s = |text: &str| text.to_owned();
    vec![
        Command::Add {
            parent: Some(s("G1")),
            kind: ElementKind::Goal,
            package: None,
        },
        Command::SetText {
            element: s("G1"),
            field: TextField::Statement,
            text: s("Safe."),
            language: s("en"),
        },
        Command::Remove { element: s("G2") },
        Command::Move {
            element: s("G2"),
            to: None,
        },
        Command::Connect {
            element: s("Sn1"),
            to: s("G1"),
            as_context: None,
        },
        Command::MoveToLine {
            element: s("CG1"),
            relationship: s("I1"),
            from: s("G1"),
            to: s("G2"),
        },
        Command::SetUndeveloped {
            element: s("G2"),
            undeveloped: true,
        },
        Command::RepairJoin {
            element: s("A1"),
            relationship: s("I2"),
        },
        Command::AddTermContext {
            node: s("G1"),
            term: s("t1"),
        },
        Command::Challenge {
            at: s("I1"),
            line: Some((s("G1"), s("G2"))),
            kind: ElementKind::Goal,
        },
        Command::AddAcp {
            relationship: s("I1"),
            from: s("G1"),
            to: s("G2"),
            kind: AcpKind::Argument,
            package_name: s("ACP1"),
        },
        Command::LinkAcp {
            relationship: s("I1"),
            from: s("G1"),
            to: s("G2"),
            claim: s("G9"),
        },
        Command::RemoveAcp {
            relationship: s("I1"),
            claim: s("G9"),
            with_argument: false,
        },
        Command::RemoveLine {
            relationship: s("I1"),
            from: s("G1"),
            to: s("G2"),
        },
        Command::Renumber {
            elements: vec![s("G2"), s("G3")],
        },
        Command::FoldStrategy { element: s("S1") },
        Command::AddTerm {
            package: None,
            new_package_name: s("Terms"),
            new_package_language: None,
            name: s("Brake"),
            text: s("brake"),
            definition: String::new(),
            language: None,
            categories: Vec::new(),
        },
        Command::SetTermText {
            element: s("t1"),
            field: TermField::Definition,
            text: s("Stops it."),
            language: s("en"),
        },
        Command::SetTermCategories {
            element: s("t1"),
            categories: vec![s("c1")],
        },
        Command::RemoveTerm { element: s("t1") },
        Command::AddCategory {
            package: None,
            new_package_name: s("Terms"),
            new_package_language: None,
            name: s("Parts"),
            language: None,
        },
        Command::SetCategoryName {
            element: s("c1"),
            name: s("Bits"),
            language: None,
        },
        Command::RemoveCategory { element: s("c1") },
        Command::SetEvidenceLocation {
            evidence: s("Sn1"),
            resource: None,
            new_package_name: s("Artifacts"),
            new_package_language: None,
            text: s("r.pdf"),
            language: s("en"),
        },
        Command::RemoveResource {
            resource: s("RES_old"),
        },
        Command::SetEvidenceArtifact {
            evidence: s("Sn1"),
            artifact: None,
            new_package_name: s("Artifacts"),
            new_package_language: None,
            field: af_session::ArtifactField::Version,
            text: s("abc1234"),
            language: None,
        },
        Command::SetUninstantiated {
            element: s("G2"),
            uninstantiated: true,
        },
        Command::SetMultiplicity {
            relationship: s("AI1"),
            from: s("S1"),
            to: s("G2"),
            multiplicity: Some(af_gsn::view::MultiplicityKind::Many),
        },
        Command::AddModule {
            beside: Some(s("AP1")),
            name: s("Module B"),
        },
        Command::RenameModule {
            element: s("AP1"),
            name: s("Module A"),
        },
        Command::RemoveModule { element: s("AP1") },
        Command::AddAway {
            parent: s("G1"),
            kind: ElementKind::Goal,
            cites: s("G2"),
            as_context: true,
            module: None,
        },
        Command::SetPublic {
            element: s("G2"),
            public: true,
            module: None,
        },
        Command::AddModuleReference {
            parent: s("G1"),
            module: s("AP2"),
            as_context: false,
        },
        Command::SetSupportedByContract {
            element: s("G2"),
            supported_by_contract: true,
        },
        Command::AddContractModule {
            name: s("Contract"),
            participants: vec![s("AP1"), s("AP2")],
        },
        Command::AddModuleInside {
            inside: s("AP1"),
            name: s("Module C"),
        },
        Command::SetPatternText {
            topic: PatternTopic::Motivation,
            text: s("Ninety-nine commands are too many to argue one by one."),
            language: s("en"),
        },
        Command::DeclareParameter {
            token: s("{threat}"),
            definition: s("A threat to a command."),
            new_package_name: s("Glossary"),
            new_package_language: None,
        },
        Command::UsePattern {
            pattern: s("<sacm:AssuranceCasePackage isAbstract=\"true\"/>"),
            copy: None,
            goal: Some(s("G1")),
            package: None,
            values: vec![PatternValue {
                token: s("{list}"),
                value: s("the command table"),
            }],
            balls: vec![
                PatternBall::Many {
                    element: s("G2"),
                    within: Vec::new(),
                    instances: vec![vec![PatternValue {
                        token: s("{command}"),
                        value: s("open_case"),
                    }]],
                },
                PatternBall::Optional {
                    element: s("A1"),
                    within: Vec::new(),
                    included: false,
                },
            ],
            choices: Vec::new(),
            take_statement: true,
            language: s("en"),
        },
        Command::RemovePattern { element: s("PP1") },
        Command::AddChoice { element: s("G1") },
        Command::RemoveChoice { element: s("C1") },
        Command::SetDefeated {
            at: s("I1"),
            line: Some((s("G1"), s("G2"))),
            defeated: true,
        },
        Command::ClearDeclaration {
            relationship: s("I1"),
        },
        Command::Instantiate {
            element: s("G2"),
            values: Vec::new(),
            balls: Vec::new(),
            choices: Vec::new(),
            language: s("en"),
        },
        Command::TagUntagged { language: s("de") },
        Command::SetCaseName {
            element: s("CP1"),
            name: s("Braking System"),
            language: Some(s("en")),
        },
        Command::SetStatementLanguage {
            element: s("G2"),
            from: s("en"),
            to: s("de"),
            when_held: af_terms::text::WhenHeld::Swap,
        },
        Command::RemoveStatementText {
            element: s("G2"),
            language: s("fr"),
        },
        Command::ClearAwayText { element: s("G2") },
        Command::ConnectChild {
            parent: s("G1"),
            child: s("BG1"),
            as_context: Some(true),
        },
        Command::AddDescription {
            element: s("G2"),
            text: s("Braking distances are measured on dry asphalt"),
            language: s("en"),
        },
        Command::SetDescriptionText {
            element: s("G2"),
            index: 1,
            text: s("Bremswege auf trockenem Asphalt"),
            language: s("de"),
        },
        Command::RemoveDescription {
            element: s("G2"),
            index: 2,
        },
        Command::CiteEvidence {
            evidence: s("Sn1"),
            element: s("RES_old"),
        },
        Command::SetPackageDescription {
            element: s("CP1"),
            text: s("The braking system's case"),
            language: s("en"),
        },
        Command::RemoveArtifact {
            artifact: s("A_old"),
        },
        Command::StopCiting {
            evidence: s("Sn1"),
            element: s("RES_old"),
        },
        Command::MoveToModule {
            element: s("G2"),
            module: s("AP2"),
        },
        Command::SetCovers {
            artifact: s("A_old"),
            key: s("brake-control-unit"),
            name: Some(s("Brake control unit")),
            language: Some(s("en")),
            version: Some(s("4.2")),
        },
        Command::AddGlossary {
            name: s("Standards"),
            language: Some(s("en")),
        },
        Command::SetGlossaryName {
            element: s("TP1"),
            name: s("Core terms"),
            language: None,
        },
    ]
}

/// How many commands a proposal may hold.
const RUNNABLE: usize = 63;

/// The place of `command` among them; Undo, Redo, Restore, Relink and
/// Accept have none. No `_` arm: a new command must be placed.
fn listed(command: &Command) -> usize {
    match command {
        Command::Add { .. } => 0,
        Command::SetText { .. } => 1,
        Command::Remove { .. } => 2,
        Command::Move { .. } => 3,
        Command::Connect { .. } => 4,
        Command::MoveToLine { .. } => 5,
        Command::SetUndeveloped { .. } => 6,
        Command::RepairJoin { .. } => 7,
        Command::AddTermContext { .. } => 8,
        Command::Challenge { .. } => 9,
        Command::AddAcp { .. } => 10,
        Command::LinkAcp { .. } => 11,
        Command::RemoveAcp { .. } => 12,
        Command::RemoveLine { .. } => 13,
        Command::Renumber { .. } => 14,
        Command::FoldStrategy { .. } => 15,
        Command::AddTerm { .. } => 16,
        Command::SetTermText { .. } => 17,
        Command::SetTermCategories { .. } => 18,
        Command::RemoveTerm { .. } => 19,
        Command::AddCategory { .. } => 20,
        Command::SetCategoryName { .. } => 21,
        Command::RemoveCategory { .. } => 22,
        Command::SetEvidenceLocation { .. } => 23,
        Command::RemoveResource { .. } => 24,
        Command::SetEvidenceArtifact { .. } => 25,
        Command::SetUninstantiated { .. } => 26,
        Command::SetMultiplicity { .. } => 27,
        Command::AddModule { .. } => 28,
        Command::RenameModule { .. } => 29,
        Command::RemoveModule { .. } => 30,
        Command::AddAway { .. } => 31,
        Command::SetPublic { .. } => 32,
        Command::AddModuleReference { .. } => 33,
        Command::SetSupportedByContract { .. } => 34,
        Command::AddContractModule { .. } => 35,
        Command::AddModuleInside { .. } => 36,
        Command::SetPatternText { .. } => 37,
        Command::DeclareParameter { .. } => 38,
        Command::UsePattern { .. } => 39,
        Command::RemovePattern { .. } => 40,
        Command::AddChoice { .. } => 41,
        Command::RemoveChoice { .. } => 42,
        Command::SetDefeated { .. } => 43,
        Command::ClearDeclaration { .. } => 44,
        Command::Instantiate { .. } => 45,
        Command::TagUntagged { .. } => 46,
        Command::SetCaseName { .. } => 47,
        Command::SetStatementLanguage { .. } => 48,
        Command::RemoveStatementText { .. } => 49,
        Command::ClearAwayText { .. } => 50,
        Command::ConnectChild { .. } => 51,
        Command::AddDescription { .. } => 52,
        Command::SetDescriptionText { .. } => 53,
        Command::RemoveDescription { .. } => 54,
        Command::CiteEvidence { .. } => 55,
        Command::SetPackageDescription { .. } => 56,
        Command::RemoveArtifact { .. } => 57,
        Command::StopCiting { .. } => 58,
        Command::MoveToModule { .. } => 59,
        Command::SetCovers { .. } => 60,
        Command::AddGlossary { .. } => 61,
        Command::SetGlossaryName { .. } => 62,
        Command::Restore
        | Command::Relink { .. }
        | Command::Accept { .. }
        | Command::Undo { .. }
        | Command::Redo { .. } => usize::MAX,
    }
}

fn steps() -> Vec<Step> {
    every_command()
        .into_iter()
        .enumerate()
        .map(|(index, command)| Step {
            command,
            created: vec![format!("new{index}")],
        })
        .collect()
}

/// A report whose P3 holds `commands`, as JSON values.
fn with_commands(commands: Vec<Value>) -> Vec<u8> {
    changed(|value| value["proposals"][2]["commands"] = Value::Array(commands))
}

fn command_values() -> Vec<Value> {
    steps()
        .iter()
        .map(|step| {
            let mut value = serde_json::to_value(&step.command).unwrap_or_default();
            value["created"] = serde_json::to_value(&step.created).unwrap_or_default();
            value
        })
        .collect()
}

#[test]
fn rr2_every_command_is_written_by_name_and_reads_back() {
    // The shapes are held: a change to one is a new version.
    let shapes = serde_json::to_vec_pretty(&command_values()).unwrap_or_default();
    fixture("commands-v1.json", &shapes);
    // Each command is read back as it was, by name with its fields.
    let bytes = with_commands(command_values());
    let case = parse();
    let kept = with_case(&case, |at| report::read(&bytes, at))
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let mut back = Review::new();
    back.restore(kept, &case);
    let p3 = back.proposal("P3").unwrap_or_else(|| panic!("P3"));
    assert_eq!(p3.steps, steps());
    // Each command once, and every command a proposal may hold: a new one
    // stops this from compiling until it is listed.
    let names: std::collections::BTreeSet<usize> = every_command().iter().map(listed).collect();
    assert_eq!(names.len(), every_command().len(), "a command twice");
    assert_eq!(names.len(), RUNNABLE);
}

#[test]
fn rr3_each_refusal_fires_and_the_report_reads_without_it() {
    // Made not to: the report as written reads.
    let (review, case) = reviewed();
    let good = written(&review, case.document());
    assert!(with_case(case.document(), |at| report::read(&good, at)).is_ok());

    assert_eq!(refusal(b"{ not json").0, MALFORMED);
    assert_eq!(refusal(br#"{"version": 1}"#).0, NOT_A_REPORT);
    assert_eq!(
        refusal(&changed(
            |value| value["format"] = "assurance-forge-recovery".into()
        ))
        .0,
        NOT_A_REPORT
    );
    // A later version, and one from before the first this build reads.
    for version in [report::VERSION + 1, 3] {
        assert_eq!(
            refusal(&changed(|value| value["version"] = version.into())),
            (VERSION_UNKNOWN, vec![version.to_string()])
        );
    }
    // An unknown field, at the top, in a finding and in a command.
    assert_eq!(
        refusal(&changed(|value| value["comment"] = "hi".into())).0,
        FIELD_UNKNOWN
    );
    let (code, arguments) = refusal(&changed(|value| {
        value["findings"][0]["severity"] = "high".into()
    }));
    assert_eq!(
        (code, arguments.first().map(String::as_str)),
        (FIELD_UNKNOWN, Some("severity"))
    );
    let mut commands = command_values();
    commands[1]["force"] = true.into();
    let (code, arguments) = refusal(&with_commands(commands));
    assert_eq!(
        (code, arguments.first().map(String::as_str)),
        (FIELD_UNKNOWN, Some("force"))
    );
    // A field of the wrong type.
    assert_eq!(
        refusal(&changed(|value| value["savedAt"] = "today".into())).0,
        MALFORMED
    );
    // An id twice: a finding's, a proposal's, and a mark of one pass twice.
    assert_eq!(
        refusal(&changed(|value| value["findings"][1]["id"] = "F1".into())),
        (ID_TWICE, vec!["F1".to_owned()])
    );
    assert_eq!(
        refusal(&changed(|value| value["proposals"][1]["id"] = "P1".into())).0,
        ID_TWICE
    );
    let twice = changed(|value| {
        let mark = value["marks"][0].clone();
        value["marks"]
            .as_array_mut()
            .unwrap_or_else(|| panic!("marks"))
            .push(mark);
    });
    assert_eq!(refusal(&twice).0, ID_TWICE);
    // A command this version does not know, and one no proposal holds.
    let mut commands = command_values();
    commands[0]["command"] = "explode".into();
    assert_eq!(
        refusal(&with_commands(commands)),
        (
            COMMAND_UNKNOWN,
            vec!["P3".to_owned(), "1".to_owned(), "explode".to_owned()]
        )
    );
    let undo = serde_json::json!({"command": "undo", "revision": 3, "created": []});
    assert_eq!(refusal(&with_commands(vec![undo])).0, COMMAND_UNKNOWN);
    // A finding of a pass its profile does not have, in the catalogue's version.
    let (code, arguments) = refusal(&changed(|value| {
        value["findings"][0]["pass"] = "nonsense".into()
    }));
    assert_eq!(
        (code, arguments),
        (
            PASS_NOT_IN_PROFILE,
            vec!["F1".to_owned(), "nonsense".to_owned()]
        )
    );
    // A field beside an open status's state.
    let (code, arguments) = refusal(&changed(|value| {
        value["findings"][0]["status"]["note"] = "fixed".into()
    }));
    assert_eq!(
        (code, arguments.first().map(String::as_str)),
        (FIELD_UNKNOWN, Some("note"))
    );
    assert_eq!(
        refusal(&changed(
            |value| value["proposals"][2]["status"]["by"] = "Ana".into()
        ))
        .0,
        FIELD_UNKNOWN
    );
    // A role the catalogue does not have.
    assert_eq!(
        refusal(&changed(
            |value| value["findings"][0]["filedAgainst"]["role"] = "goal".into()
        ))
        .0,
        MALFORMED
    );
    // A field left out is not read as empty, in the file or in a command.
    let (code, arguments) = refusal(&changed(|value| {
        value["findings"][0]
            .as_object_mut()
            .map(|finding| finding.remove("pass"));
    }));
    assert_eq!(
        (code, arguments),
        (MALFORMED, vec!["/findings/0/pass".to_owned()])
    );
    let moved = serde_json::json!({"command": "move", "element": "G2", "created": []});
    assert_eq!(
        refusal(&with_commands(vec![moved])),
        (MALFORMED, vec!["P3 1 to".to_owned()])
    );
    // A key of a command given twice.
    let twice = String::from_utf8(with_commands(vec![
        serde_json::json!({"command": "remove", "element": "G2", "created": []}),
    ]))
    .unwrap_or_default()
    .replacen(r#""element":"G2""#, r#""element":"G2","element":"G1""#, 1);
    assert_eq!(refusal(twice.as_bytes()).0, MALFORMED);
    // In another version, it is read, and is stale (FI4).
    let other = changed(|value| {
        value["findings"][0]["pass"] = "nonsense".into();
        value["findings"][0]["sccgVersion"] = "0.1.0".into();
    });
    assert!(with_case(case.document(), |at| report::read(&other, at)).is_ok());
}

#[test]
fn rr4_what_comes_back_is_checked_against_the_case_as_it_is() {
    let (review, mut case) = reviewed();
    let bytes = written(&review, case.document());
    // The case changes after the report is saved: G2 reworded.
    set_statement(&mut case, "G2", "Braking loss is mitigated.");
    let back = read_back(&bytes, case.document());
    with_case(case.document(), |at| {
        let f1 = back.finding("F1").unwrap_or_else(|| panic!("F1"));
        assert!(
            matches!(back.state(at, f1), State::Stale(_)),
            "{:?}",
            back.state(at, f1)
        );
        let f2 = back.finding("F2").unwrap_or_else(|| panic!("F2"));
        // G1 was reworded by P1, accepted after F2 was filed.
        assert!(matches!(back.state(at, f2), State::Stale(_)));
        assert!(matches!(f2.status, Status::Resolved { .. }));
        assert_eq!(back.mark_state(at, &back.marks()[0]), State::Current);
    });
    // The open proposal was made on the case before: stale, until made again.
    let p3 = back.proposal("P3").unwrap_or_else(|| panic!("P3"));
    assert_eq!(
        back.proposal_state(p3, case.document()),
        ProposalState::Stale
    );
    // The decided ones keep their status.
    assert!(matches!(
        back.proposal("P1").map(|p| &p.status),
        Some(ProposalStatus::Accepted { .. })
    ));
    assert!(matches!(
        back.proposal("P2").map(|p| &p.status),
        Some(ProposalStatus::Rejected { .. })
    ));

    // A node gone: what was filed on it is orphaned.
    let gone = parse();
    let mut removed = Session::new(gone, 1);
    let now = view(removed.document(), "en");
    if let Err(error) = removed.remove(&now, "Sn1") {
        panic!("{error}");
    }
    let back = read_back(&bytes, removed.document());
    with_case(removed.document(), |at| {
        assert_eq!(back.mark_state(at, &back.marks()[0]), State::Orphaned);
    });
}

#[test]
fn rr4_a_case_strict_writing_refuses_has_a_digest_and_its_proposal_is_current_on_it() {
    // Read tolerantly, a case keeps what a strict write refuses.
    let kept = CASE.replace(
        r#"<argumentPackage xmi:id="p"><name content="P"/>"#,
        r#"<argumentPackage xmi:id="p"><name content="P"/><futureThing xmi:id="f"/>"#,
    );
    let tolerant = match xmi::read(
        kept.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Tolerant),
    ) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {error:?}"),
    };
    assert!(
        xmi::write(&tolerant, &WriteOptions::default()).is_err(),
        "setup: strict writing refuses it"
    );
    let mut review = Review::new();
    review
        .start(&tolerant, None, None, 1.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let mut copy = Session::unbounded(tolerant.clone(), 1);
    set_statement(&mut copy, "G1", "Other.");
    review
        .record(copy.steps())
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    review
        .close(&tolerant, copy.document(), 2.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let bytes = report::write(
        &review,
        &tolerant,
        "kept.sacm.xmi",
        &catalogue().sccg_version,
        3.0,
    );
    let value: Value = serde_json::from_slice(&bytes).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(
        value["case"]["digest"],
        serde_json::json!(report::digest(&tolerant))
    );
    assert!(value["case"]["digest"].is_string());
    // Read against the same case it is current, and against another stale.
    let back = read_back(&bytes, &tolerant);
    let p1 = back.proposal("P1").unwrap_or_else(|| panic!("P1"));
    assert_eq!(back.proposal_state(p1, &tolerant), ProposalState::Current);
    assert_eq!(
        back.proposal_state(p1, copy.document()),
        ProposalState::Stale
    );
}

#[test]
fn mf8_a_findings_client_is_kept() {
    // An agent's finding names its client, and the report keeps it.
    let (mut review, case) = reviewed();
    let (_, claim) = first("claim_review");
    let id = with_case(case.document(), |at| {
        review
            .file_by(
                at,
                "G2",
                Content {
                    guidelines: claim,
                    problem: "Unbounded.".to_owned(),
                    repair: None,
                    doubt: None,
                },
                None,
                Some("Claude Code"),
                11.0,
            )
            .map(|finding| finding.id.clone())
    })
    .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let bytes = written(&review, case.document());
    let value: Value = serde_json::from_slice(&bytes).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(value["findings"][2]["client"], "Claude Code");
    // A person's finding (F2) has none, and writes none.
    assert!(value["findings"][1].get("client").is_none());
    let back = read_back(&bytes, case.document());
    assert_eq!(
        back.finding(&id)
            .and_then(|finding| finding.client.as_deref()),
        Some("Claude Code")
    );
}

#[test]
fn an_unnamed_clients_filing_is_an_agents_and_older_reports_keep_who_filed() {
    // #965: what a client with no name, or a blank one, files is stamped
    // with the stand-in, which the report keeps and reads back.
    let (mut review, case) = reviewed();
    let (_, claim) = first("claim_review");
    let (evidence_pass, _) = first("evidence_review");
    with_case(case.document(), |at| {
        let content = Content {
            guidelines: claim,
            problem: "Unbounded.".to_owned(),
            repair: None,
            doubt: None,
        };
        review
            .file_by(at, "G1", content, None, Some(""), 11.0)
            .map(|_| ())?;
        review
            .mark_nothing_found_by(at, "Sn1", evidence_pass.as_deref(), None, Some("  "), 12.0)
            .map(|_| ())
    })
    .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let unnamed = Some(af_review::UNNAMED_CLIENT);
    assert_eq!(
        review.finding("F3").and_then(|f| f.client.as_deref()),
        unnamed
    );
    let bytes = written(&review, case.document());
    let value: Value = serde_json::from_slice(&bytes).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(value["findings"][2]["client"], af_review::UNNAMED_CLIENT);
    let back = read_back(&bytes, case.document());
    assert_eq!(
        back.finding("F3").and_then(|f| f.client.as_deref()),
        unnamed
    );
    assert!(
        back.marks()
            .iter()
            .any(|mark| mark.node == "Sn1" && mark.client.as_deref() == unnamed),
        "{:?}",
        back.marks()
    );
    // A person's stays a person's: no client is none.
    assert_eq!(back.finding("F2").and_then(|f| f.client.clone()), None);

    // Each older report reads as it was written: a person's finding, mark
    // and proposal with no client, an agent's with its name.
    let base = parse();
    for version in [4, 5, 10, 11, 12, 13] {
        let path = format!(
            "{}/tests/fixtures/report-v{version}.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
        let value: Value = serde_json::from_slice(&bytes).unwrap_or_else(|error| panic!("{error}"));
        let kept = with_case(&base, |at| report::read(&bytes, at))
            .unwrap_or_else(|refusal| panic!("v{version}: {refusal:?}"));
        let given =
            |list: &str, index: usize| value[list][index]["client"].as_str().map(str::to_owned);
        for (index, finding) in kept.findings().iter().enumerate() {
            assert_eq!(
                finding.client,
                given("findings", index),
                "v{version} {}",
                finding.id
            );
        }
        for (index, mark) in kept.marks().iter().enumerate() {
            assert_eq!(
                mark.client,
                given("marks", index),
                "v{version} mark {index}"
            );
        }
        for (index, proposal) in kept.proposals().iter().enumerate() {
            assert_eq!(
                proposal.client,
                given("proposals", index),
                "v{version} {}",
                proposal.id
            );
        }
    }
}

#[test]
fn requests_are_read_strictly() {
    // A report always holds them: left out or null, they are not read as
    // none.
    for (holder, field) in [("", "requests"), ("/next", "request")] {
        let without = changed(|value| {
            value
                .pointer_mut(holder)
                .and_then(Value::as_object_mut)
                .map(|object| object.remove(field));
        });
        assert_eq!(refusal(&without).0, MALFORMED, "{field} left out");
        let null = changed(|value| {
            if let Some(holder) = value.pointer_mut(holder) {
                holder[field] = Value::Null;
            }
        });
        assert_eq!(refusal(&null).0, MALFORMED, "{field} null");
    }
    // Two active, an id twice, a scope or state it does not know.
    let (code, arguments) = refusal(&changed(|value| {
        value["requests"][0]["status"] = serde_json::json!({ "state": "active" });
    }));
    assert_eq!(
        (code, arguments),
        (MALFORMED, vec!["requests.status".to_owned()])
    );
    let (code, arguments) = refusal(&changed(|value| {
        value["requests"][1]["id"] = "R1".into();
    }));
    assert_eq!((code, arguments), (ID_TWICE, vec!["R1".to_owned()]));
    assert_eq!(
        refusal(&changed(
            |value| value["requests"][0]["scope"] = "half".into()
        ))
        .0,
        MALFORMED
    );
    assert_eq!(
        refusal(&changed(|value| {
            value["requests"][0]["status"] = serde_json::json!({ "state": "lost", "at": 1.0 });
        }))
        .0,
        MALFORMED
    );
    assert_eq!(
        refusal(&changed(|value| value["requests"][0]["why"] = "hi".into())).0,
        FIELD_UNKNOWN
    );
    assert_eq!(
        refusal(&changed(
            |value| value["requests"][0]["nodes"] = serde_json::json!([])
        )),
        (MALFORMED, vec!["requests.nodes".to_owned()])
    );
    // The next request's number is above every id, whatever the file says.
    let (review, case) = reviewed();
    let mut value: Value = serde_json::from_slice(&written(&review, case.document()))
        .unwrap_or_else(|error| panic!("{error}"));
    value["next"]["request"] = 1.into();
    let back = read_back(
        &serde_json::to_vec(&value).unwrap_or_default(),
        case.document(),
    );
    assert_eq!(back.next_request(), "R4");
}

#[test]
fn a_report_is_named_after_its_case() {
    for (case, extension, named) in [
        ("brake.sacm.xmi", "json", "brake.review.json"),
        ("brake.xmi", "md", "brake.review.md"),
        ("brake", "json", "brake.review.json"),
        (".sacm.xmi", "json", ".sacm.xmi.review.json"),
        ("Brake.SACM.XMI", "json", "Brake.review.json"),
        ("brake.sacm.xml", "json", "brake.review.json"),
        // A new case's extension (NC6), and the names before it.
        ("brake.sacm", "json", "brake.review.json"),
        ("brake.sacm", "md", "brake.review.md"),
        ("Brake.SACM", "json", "Brake.review.json"),
        (".sacm", "json", ".sacm.review.json"),
        ("brake.xml", "json", "brake.review.json"),
    ] {
        assert_eq!(report::name_beside(case, extension), named);
    }
}

#[test]
fn a_report_over_its_cap_is_refused_and_one_at_it_read() {
    // SD14: a report the cap long, padded with the spaces JSON allows after
    // it, reads; one byte more is refused before it is parsed.
    let (review, case) = reviewed();
    let mut report = written(&review, case.document());
    let cap = usize::try_from(BYTES_MAX).unwrap_or(usize::MAX);
    report.resize(cap, b' ');
    assert!(with_case(case.document(), |at| report::read(&report, at)).is_ok());
    report.push(b' ');
    assert_eq!(
        refusal(&report),
        (
            TOO_LARGE,
            vec![(BYTES_MAX + 1).to_string(), BYTES_MAX.to_string()]
        )
    );
}

#[test]
fn au8_why_is_written_and_reads_back() {
    let (mut review, case) = reviewed();
    review
        .set_why("P3", Some("F1 asks for a softer claim."))
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let bytes = written(&review, case.document());
    let value: Value = serde_json::from_slice(&bytes).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(value["proposals"][2]["why"], "F1 asks for a softer claim.");
    assert!(value["proposals"][1].get("why").is_none());
    // Read back strictly, with nothing lost.
    let back = read_back(&bytes, case.document());
    assert_eq!(
        back.proposal("P3").and_then(|p| p.why.as_deref()),
        Some("F1 asks for a softer claim.")
    );
    assert_eq!(back.proposal("P2").and_then(|p| p.why.clone()), None);
    let again: Value = serde_json::from_slice(&written(&back, case.document()))
        .unwrap_or_else(|error| panic!("{error}"));
    for at in 0..3 {
        assert_eq!(
            again["proposals"][at].get("why"),
            value["proposals"][at].get("why")
        );
    }
    // Blank, it is no why a build wrote.
    for blank in ["", "  "] {
        assert_eq!(
            refusal(&changed(|value| {
                value["proposals"][0]["why"] = blank.into();
            })),
            (MALFORMED, vec!["/proposals/why".to_owned()])
        );
    }
    // Of the wrong type, it is not read.
    assert_eq!(
        refusal(&changed(|value| {
            value["proposals"][0]["why"] = 1.into();
        }))
        .0,
        MALFORMED
    );
}

/// `reviewed`, with challenges (the challenge round, CR3 to CR7): a
/// challenge request R4 of G1's branch, active; F3 a challenge on G1,
/// refuted; F4 one on G2, recorded as CG1; F5 one on Sn1, open; G1 marked
/// as challenged with nothing found after F3 was refuted.
fn challenged() -> (Review, Session) {
    let (mut review, case) = reviewed();
    let su1 = |doubt| Content {
        guidelines: vec!["SU.1".to_owned()],
        problem: "It may not hold.".to_owned(),
        repair: Some("Show it.".to_owned()),
        doubt: Some(doubt),
    };
    let shown = view(case.document(), "en");
    let at = Case {
        document: case.document(),
        view: &shown,
        catalogue: catalogue(),
    };
    let done = (|| {
        review
            .ask_for(
                at,
                RequestKind::Challenge,
                RequestScope::Branch,
                vec!["G1".to_owned(), "G2".to_owned(), "Sn1".to_owned()],
                Some("Ana"),
                12.0,
            )
            .map(|_| ())?;
        review
            .file(at, "G1", su1(Doubt::Rebutting), None, 13.0)
            .map(|_| ())?;
        review
            .file_by(
                at,
                "G2",
                su1(Doubt::Undercutting),
                None,
                Some("Claude Code"),
                14.0,
            )
            .map(|_| ())?;
        review
            .file(at, "Sn1", su1(Doubt::Undermining), Some("Ana"), 15.0)
            .map(|_| ())?;
        review
            .resolve_challenge(
                &shown,
                "F3",
                Ending::Refuted,
                Some("Bo"),
                Some("Tested."),
                16.0,
            )
            .map(|_| ())?;
        review
            .recorded(&shown, "F4", "CG1", Some("Dee"), None, 17.0)
            .map(|_| ())?;
        review
            .mark_challenged(at, "G1", Some("Eve"), 18.0)
            .map(|_| ())
    })();
    done.unwrap_or_else(|refusal| panic!("{refusal:?}"));
    (review, case)
}

#[test]
fn cr3_cr7_a_review_with_challenges_reads_back() {
    let (review, case) = challenged();
    let bytes = written(&review, case.document());
    fixture("report-v13-challenges.json", &bytes);
    let value: Value = serde_json::from_slice(&bytes).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(value["requests"][3]["kind"], "challenge");
    assert!(value["requests"][0].get("kind").is_none());
    assert_eq!(value["findings"][2]["doubt"], "rebutting");
    assert!(value["findings"][0].get("doubt").is_none());
    assert_eq!(value["findings"][2]["status"]["outcome"], "refuted");
    assert_eq!(value["findings"][3]["status"]["outcome"], "recorded");
    assert_eq!(value["findings"][3]["status"]["counterGoal"], "CG1");
    assert_eq!(value["challenged"][0]["node"], "G1");
    assert_eq!(
        value["reviewers"],
        serde_json::json!(["Ana", "Bo", "Cy", "Dee", "Eve"])
    );
    let back = read_back(&bytes, case.document());
    assert_eq!(back.findings(), review.findings());
    assert_eq!(back.requests(), review.requests());
    assert_eq!(back.challenge_marks(), review.challenge_marks());
    // So does one an earlier build wrote, of version 10.
    let held = std::fs::read(format!(
        "{}/tests/fixtures/report-v10.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap_or_else(|error| panic!("{error}"));
    let mut expected = review.findings().to_vec();
    for finding in &mut expected {
        finding.sccg_version = "0.12.2".to_owned();
    }
    assert_eq!(read_back(&held, case.document()).findings(), expected);
}

#[test]
fn cr3_cr7_a_challenge_half_named_or_twice_is_refused() {
    let (review, case) = challenged();
    let bytes = written(&review, case.document());
    let whole: Value = serde_json::from_slice(&bytes).unwrap_or_else(|error| panic!("{error}"));
    // A recorded one names its counter goal, and only a challenge has an
    // outcome.
    for change in [
        |value: &mut Value| {
            value["findings"][3]["status"]
                .as_object_mut()
                .map(|status| status.remove("counterGoal"));
        },
        |value: &mut Value| value["findings"][2]["status"]["counterGoal"] = "CG9".into(),
        |value: &mut Value| {
            value["findings"][2]
                .as_object_mut()
                .map(|finding| finding.remove("doubt"));
        },
        |value: &mut Value| value["findings"][3]["status"]["counterGoal"] = " ".into(),
    ] {
        let mut value = whole.clone();
        change(&mut value);
        let (code, _) = refusal(&serde_json::to_vec(&value).unwrap_or_default());
        assert_eq!(code, MALFORMED);
    }
    // A node challenged twice.
    let mut twice = whole.clone();
    let mark = twice["challenged"][0].clone();
    if let Some(list) = twice["challenged"].as_array_mut() {
        list.push(mark);
    }
    assert_eq!(
        refusal(&serde_json::to_vec(&twice).unwrap_or_default()),
        (ID_TWICE, vec!["G1/challenge".to_owned()])
    );
}

/// [`reviewed`], with F3 on G1 amended twice by its agent and F4 on G2
/// withdrawn by its agent (#997).
fn amended() -> (Review, Session) {
    let (mut review, case) = reviewed();
    let (_, claim) = first("claim_review");
    with_case(case.document(), |at| {
        let content = |problem: &str| Content {
            guidelines: claim.clone(),
            problem: problem.to_owned(),
            repair: Some("Cite clippy.toml.".to_owned()),
            doubt: None,
        };
        review
            .file_by(
                at,
                "G1",
                content("Cites crates/sacm/clippy.toml."),
                None,
                Some("Claude Code"),
                20.0,
            )
            .map(|_| ())?;
        review
            .file_by(
                at,
                "G2",
                content("Filed by mistake."),
                None,
                Some("Claude Code"),
                21.0,
            )
            .map(|_| ())?;
        let amend = |problem: &str| af_review::amend::Amend {
            problem: Some(problem.to_owned()),
            ..af_review::amend::Amend::default()
        };
        review
            .amend_by(
                at,
                "F3",
                amend("Cites clippy.toml at the root."),
                Some("Claude Code"),
                22.0,
            )
            .map(|_| ())?;
        review
            .amend_by(
                at,
                "F3",
                af_review::amend::Amend {
                    repair: Some(String::new()),
                    ..amend("Cites clippy.toml at the repository root.")
                },
                Some("Claude Code"),
                23.0,
            )
            .map(|_| ())?;
        review.withdraw_by("F4", 24.0).map(|_| ())
    })
    .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    (review, case)
}

#[test]
fn a_review_with_findings_amended_or_withdrawn_reads_back() {
    let (review, case) = amended();
    let bytes = written(&review, case.document());
    let value: Value = serde_json::from_slice(&bytes).unwrap_or_else(|error| panic!("{error}"));
    let f3 = &value["findings"][2];
    assert_eq!(f3["problem"], "Cites clippy.toml at the repository root.");
    assert!(f3.get("repair").is_some_and(Value::is_null), "{f3}");
    assert_eq!(
        f3["amended"][0]["problem"],
        "Cites crates/sacm/clippy.toml."
    );
    assert_eq!(f3["amended"][0]["repair"], "Cite clippy.toml.");
    assert_eq!(f3["amended"][0]["at"], 22.0);
    assert_eq!(f3["amended"][0]["client"], "Claude Code");
    assert_eq!(
        f3["amended"][1]["problem"],
        "Cites clippy.toml at the root."
    );
    assert_eq!(value["findings"][3]["status"]["state"], "withdrawn");
    assert_eq!(value["findings"][3]["client"], "Claude Code");
    assert!(value["findings"][0].get("amended").is_none());
    let back = read_back(&bytes, case.document());
    assert_eq!(back.findings(), review.findings());
    // So does one an earlier build wrote, of version 11.
    let held = std::fs::read(format!(
        "{}/tests/fixtures/report-v11.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap_or_else(|error| panic!("{error}"));
    let mut expected = review.findings().to_vec();
    for finding in &mut expected {
        finding.sccg_version = "0.12.2".to_owned();
    }
    assert_eq!(read_back(&held, case.document()).findings(), expected);
}

/// [`amended`], with an agent of a later review saying F1 on G2 no longer
/// applies, for the person named through it (#832).
fn no_longer() -> (Review, Session) {
    let (mut review, case) = amended();
    let pass = review
        .finding("F1")
        .and_then(|finding| finding.pass.clone());
    with_case(case.document(), |at| {
        review
            .no_longer_applies_by(
                at,
                "F1",
                "G2",
                pass.as_deref(),
                "G2 names the hazard now.",
                Some("Cy"),
                Some("Codex"),
                25.0,
            )
            .map(|_| ())
    })
    .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    (review, case)
}

#[test]
fn a_review_with_a_finding_said_no_longer_to_apply_reads_back() {
    let (review, case) = no_longer();
    let bytes = written(&review, case.document());
    let value: Value = serde_json::from_slice(&bytes).unwrap_or_else(|error| panic!("{error}"));
    let f1 = &value["findings"][0];
    assert_eq!(
        f1["noLongerApplies"],
        serde_json::json!({
            "at": 25.0,
            "by": "Cy",
            "client": "Codex",
            "reason": "G2 names the hazard now.",
            "saidAgainst": f1["filedAgainst"],
        })
    );
    // The later word holds: it no longer says it still applies.
    assert!(f1.get("stillApplies").is_none(), "{f1}");
    assert_eq!(f1["status"]["state"], "open");
    assert!(value["findings"][1].get("noLongerApplies").is_none());
    // Who said it, named through the agent, reviewed it.
    assert!(
        value["reviewers"]
            .as_array()
            .is_some_and(|names| names.iter().any(|name| name == "Cy")),
        "{}",
        value["reviewers"]
    );
    let back = read_back(&bytes, case.document());
    assert_eq!(back.findings(), review.findings());
    // So does one an earlier build wrote, of version 12.
    let held = std::fs::read(format!(
        "{}/tests/fixtures/report-v12.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap_or_else(|error| panic!("{error}"));
    // It does not say what the element was when the word was given (#1929).
    let mut expected = review.findings().to_vec();
    for finding in &mut expected {
        finding.sccg_version = "0.12.2".to_owned();
        if let Some(said) = &mut finding.no_longer_applies {
            said.said_against = None;
        }
    }
    assert_eq!(read_back(&held, case.document()).findings(), expected);
}

#[test]
fn a_blank_reason_for_no_longer_applying_is_refused() {
    let (review, case) = no_longer();
    let mut blank: Value = serde_json::from_slice(&written(&review, case.document()))
        .unwrap_or_else(|error| panic!("{error}"));
    // A blank reason is no word this build wrote.
    blank["findings"][0]["noLongerApplies"]["reason"] = " ".into();
    assert_eq!(
        refusal(&serde_json::to_vec(&blank).unwrap_or_default()),
        (MALFORMED, vec!["F1 noLongerApplies".to_owned()])
    );
}

/// [`no_longer`], with F5 a challenge on G1 refuted and recorded in the
/// case as CG1, countered by CG2 (CR8).
fn refuted_recorded() -> (Review, Session) {
    let (mut review, case) = no_longer();
    let shown = view(case.document(), "en");
    let done = (|| {
        with_case(case.document(), |at| {
            review
                .file(
                    at,
                    "G1",
                    Content {
                        guidelines: vec!["SU.1".to_owned()],
                        problem: "It may not hold.".to_owned(),
                        repair: Some("Show it.".to_owned()),
                        doubt: Some(Doubt::Rebutting),
                    },
                    None,
                    26.0,
                )
                .map(|_| ())
        })?;
        review
            .refuted_recorded(
                &shown,
                "F5",
                af_review::Refutation {
                    counter_goal: "CG1".to_owned(),
                    countered_by: "CG2".to_owned(),
                },
                Some("Bo"),
                Some("Tested."),
                27.0,
            )
            .map(|_| ())
    })();
    done.unwrap_or_else(|refusal| panic!("{refusal:?}"));
    (review, case)
}

#[test]
fn cr8_a_review_with_a_refuted_challenge_recorded_reads_back() {
    let (review, case) = refuted_recorded();
    let bytes = written(&review, case.document());
    fixture("report-v13.json", &bytes);
    let value: Value = serde_json::from_slice(&bytes).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(value["version"], report::VERSION);
    let status = &value["findings"][4]["status"];
    assert_eq!(status["outcome"], "refuted");
    assert_eq!(status["counterGoal"], "CG1");
    assert_eq!(status["counteredBy"], "CG2");
    assert_eq!(status["note"], "Tested.");
    let back = read_back(&bytes, case.document());
    assert_eq!(back.findings(), review.findings());
}

#[test]
fn cr8_a_half_named_refutation_is_refused() {
    let (review, case) = refuted_recorded();
    let whole: Value = serde_json::from_slice(&written(&review, case.document()))
        .unwrap_or_else(|error| panic!("{error}"));
    // Both or neither; never on another outcome; never blank.
    for change in [
        |value: &mut Value| {
            value["findings"][4]["status"]
                .as_object_mut()
                .map(|status| status.remove("counterGoal"));
        },
        |value: &mut Value| {
            value["findings"][4]["status"]
                .as_object_mut()
                .map(|status| status.remove("counteredBy"));
        },
        |value: &mut Value| value["findings"][4]["status"]["outcome"] = "recorded".into(),
        |value: &mut Value| value["findings"][4]["status"]["outcome"] = "fixed".into(),
        |value: &mut Value| value["findings"][4]["status"]["counteredBy"] = " ".into(),
    ] {
        let mut value = whole.clone();
        change(&mut value);
        assert_eq!(
            refusal(&serde_json::to_vec(&value).unwrap_or_default()),
            (MALFORMED, vec!["F5 outcome".to_owned()])
        );
    }
}

/// [`refuted_recorded`], with Sn1's first guideline assessed `no_finding`
/// and its second `cannot_judge` for want of its evidence item, by an agent
/// (D3 of the SCCG 0.12 plan).
fn assessed() -> (Review, Session) {
    let (mut review, case) = refuted_recorded();
    let ids = catalogue()
        .review_profiles
        .iter()
        .find(|each| each.id == "evidence_review")
        .map(|profile| profile.guideline_ids.clone())
        .unwrap_or_default();
    with_case(case.document(), |at| {
        review.assess_by(
            at,
            "Sn1",
            &[
                af_review::Assess {
                    guideline: ids[0].clone(),
                    code: "no_finding".to_owned(),
                    ..af_review::Assess::default()
                },
                af_review::Assess {
                    guideline: ids[1].clone(),
                    code: "cannot_judge".to_owned(),
                    package: Some("EVIDENCE_ITEM".to_owned()),
                    reason: Some("The report is not readable.".to_owned()),
                },
            ],
            Some("Di"),
            Some("Claude Code"),
            28.0,
        )
    })
    .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    (review, case)
}

#[test]
fn d3_a_review_with_assessments_reads_back() {
    let (review, case) = assessed();
    let bytes = written(&review, case.document());
    let value: Value = serde_json::from_slice(&bytes).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(value["version"], report::VERSION);
    let assessments = &value["assessments"];
    assert_eq!(assessments[0]["code"], "no_finding");
    assert!(assessments[0].get("cannotJudge").is_none());
    assert_eq!(assessments[1]["code"], "cannot_judge");
    assert_eq!(assessments[1]["cannotJudge"]["package"], "EVIDENCE_ITEM");
    assert!(assessments[1]["cannotJudge"].get("state").is_none());
    assert_eq!(assessments[1]["client"], "Claude Code");
    assert!(
        value["reviewers"]
            .as_array()
            .is_some_and(|names| names.contains(&Value::from("Di")))
    );
    let back = read_back(&bytes, case.document());
    assert_eq!(back.assessments(), review.assessments());
    assert_eq!(back.findings(), review.findings());
    // A review with none is written without the field.
    let (plain, case) = refuted_recorded();
    let value: Value = serde_json::from_slice(&written(&plain, case.document()))
        .unwrap_or_else(|error| panic!("{error}"));
    assert!(value.get("assessments").is_none());
}

#[test]
fn d3_a_malformed_assessment_is_refused() {
    let (review, case) = assessed();
    let held: Value = serde_json::from_slice(&written(&review, case.document()))
        .unwrap_or_else(|error| panic!("{error}"));
    let read = |value: &Value| {
        with_case(case.document(), |at| {
            report::read(&serde_json::to_vec(value).unwrap_or_default(), at)
        })
        .map(|_| ())
        .map_err(|refusal| (refusal.code, refusal.arguments))
    };
    let sn1 = |index: usize| {
        format!(
            "Sn1/{}",
            held["assessments"][index]["guideline"]
                .as_str()
                .unwrap_or_default()
        )
    };
    // cannotJudge with cannot_judge and only with it, never blank; a code
    // `finding` is a finding, not an assessment.
    for (change, at) in [
        (
            (|value: &mut Value| {
                value["assessments"][1]
                    .as_object_mut()
                    .map(|each| each.remove("cannotJudge"));
            }) as fn(&mut Value),
            1,
        ),
        (
            |value: &mut Value| {
                value["assessments"][0]["cannotJudge"] =
                    value["assessments"][1]["cannotJudge"].clone();
            },
            0,
        ),
        (
            |value: &mut Value| value["assessments"][1]["cannotJudge"]["package"] = " ".into(),
            1,
        ),
    ] {
        let mut value = held.clone();
        change(&mut value);
        assert_eq!(
            read(&value),
            Err((MALFORMED, vec![format!("{} cannotJudge", sn1(at))]))
        );
    }
    let mut finding = held.clone();
    finding["assessments"][0]["code"] = "finding".into();
    assert_eq!(read(&finding).map_err(|(code, _)| code), Err(MALFORMED));
    // A package the catalogue does not publish, a guideline not of the pass,
    // a guideline assessed twice.
    let mut package = held.clone();
    package["assessments"][1]["cannotJudge"]["package"] = "NO_SUCH".into();
    assert_eq!(read(&package), Err((MALFORMED, vec![sn1(1)])));
    let mut guideline = held.clone();
    guideline["assessments"][0]["guideline"] = "CL.1".into();
    assert_eq!(
        read(&guideline),
        Err((MALFORMED, vec!["Sn1/CL.1".to_owned()]))
    );
    let mut twice = held.clone();
    twice["assessments"][1]["guideline"] = twice["assessments"][0]["guideline"].clone();
    twice["assessments"][1]["code"] = "no_finding".into();
    if let Some(each) = twice["assessments"][1].as_object_mut() {
        each.remove("cannotJudge");
    }
    assert_eq!(read(&twice), Err((ID_TWICE, vec![sn1(0)])));
    // Of another catalogue, read, and stale.
    let mut older = held.clone();
    older["assessments"][1]["sccgVersion"] = "0.11.0".into();
    older["assessments"][1]["cannotJudge"] =
        serde_json::json!({ "package": "SOMETHING_OLD", "state": "empty" });
    assert_eq!(read(&older), Ok(()));
}

/// D2 of the SCCG 0.12 plan: a report saved before SCCG 0.12 with a finding
/// citing several guidelines, of version 5 and of the version this build
/// writes, reads with each kept, and is written back as it was read. The
/// format holds a list, so it needs no new version: a finding filed or
/// edited since cites one (D1).
#[test]
fn d2_a_finding_saved_citing_several_guidelines_reads_and_writes_as_it_was() {
    let several = serde_json::json!(["CL.1", "CL.2"]);
    // Version 5, of the case it was written for.
    let path = format!(
        "{}/tests/fixtures/report-v5.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let mut older: Value = serde_json::from_slice(
        &std::fs::read(&path).unwrap_or_else(|error| panic!("{path}: {error}")),
    )
    .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(
        older["findings"][0]["guidelines"],
        serde_json::json!(["CL.1"]),
        "setup"
    );
    older["findings"][0]["guidelines"] = several.clone();
    let base = parse();
    let back = read_back(&serde_json::to_vec(&older).unwrap_or_default(), &base);
    assert_eq!(back.findings()[0].guidelines, vec!["CL.1", "CL.2"]);
    let again: Value =
        serde_json::from_slice(&written(&back, &base)).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(again["findings"][0]["guidelines"], several);

    // The version this build writes.
    let (review, case) = refuted_recorded();
    let mut now: Value = serde_json::from_slice(&written(&review, case.document()))
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(now["version"], report::VERSION);
    now["findings"][0]["guidelines"] = several.clone();
    let bytes = serde_json::to_vec(&now).unwrap_or_default();
    let back = read_back(&bytes, case.document());
    assert_eq!(back.findings()[0].guidelines, vec!["CL.1", "CL.2"]);
    let again: Value = serde_json::from_slice(&written(&back, case.document()))
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(again["findings"], now["findings"]);
    assert_eq!(again["version"], report::VERSION);
}

/// Asks for a review of G1 at `at`: the request's id.
fn ask(review: &mut Review, case: &Document, at: f64) -> String {
    with_case(case, |of| {
        review
            .ask(of, RequestScope::Element, vec!["G1".to_owned()], None, at)
            .map(|request| request.id.clone())
            .unwrap_or_else(|refusal| panic!("{refusal:?}"))
    })
}

/// Ids are numbers that go up, so a report whose next one, or one it holds,
/// is near the largest there is would have the review give an id twice:
/// it could then not be saved, or its active request not be cancelled.
#[test]
fn a_report_numbered_near_the_largest_or_not_as_ids_are_is_refused() {
    for next in ["finding", "proposal", "request"] {
        for number in [ID_MAX + 2, u32::MAX - 1, u32::MAX] {
            assert_eq!(
                refusal(&changed(|value| value["next"][next] = number.into())),
                (MALFORMED, vec![format!("next.{next}")]),
                "{number}"
            );
        }
    }
    for (list, prefix) in [("findings", "F"), ("proposals", "P"), ("requests", "R")] {
        for number in [
            (ID_MAX + 1).to_string(),
            u32::MAX.to_string(),
            u64::MAX.to_string(),
            "9".repeat(40),
            // Not digits alone, which Rust reads as a number all the same.
            format!("+{}", u32::MAX),
            format!("+{}", ID_MAX + 1),
            "+5".to_owned(),
            // None the application gives.
            "05".to_owned(),
            "0".to_owned(),
            "-5".to_owned(),
            " 5".to_owned(),
            "5a".to_owned(),
            "\u{FF15}".to_owned(),
            String::new(),
        ] {
            let id = format!("{prefix}{number}");
            let report = changed(|value| {
                let last = value[list].as_array().map_or(0, Vec::len) - 1;
                value[list][last]["id"] = id.as_str().into();
            });
            assert_eq!(refusal(&report), (MALFORMED, vec![id]));
        }
    }
}

/// The highest numbers a report is read with: what is filed, proposed and
/// asked after it has an id of its own, the review is saved and read again
/// as often as asked, and the active request is cancelled.
#[test]
fn a_review_at_the_highest_number_read_still_gives_each_id_once() {
    let (_, case) = reviewed();
    let case = case.document();
    let mut review = read_back(
        &changed(|value| {
            for next in ["finding", "proposal", "request"] {
                value["next"][next] = (ID_MAX + 1).into();
            }
        }),
        case,
    );
    let (_, guidelines) = first("claim_review");
    let mut asked = Vec::new();
    for round in 0..3 {
        let at = 100.0 + f64::from(round);
        let content = Content {
            guidelines: guidelines.clone(),
            problem: format!("Vague, {round}."),
            repair: None,
            doubt: None,
        };
        with_case(case, |of| {
            review
                .file(of, "G1", content, None, at)
                .map(|_| ())
                .unwrap_or_else(|refusal| panic!("{refusal:?}"));
        });
        review
            .propose_pattern("<a/>", &[], None, None, None, at)
            .map(|_| ())
            .unwrap_or_else(|refusal| panic!("{refusal:?}"));
        let next = review.next_request();
        assert_eq!(ask(&mut review, case, at), next);
        asked.push(next);
        // Read strictly, which refuses an id given twice.
        review = read_back(&written(&review, case), case);
    }
    assert_eq!(asked, ["R4", "R5", "R6"], "the lowest free");
    let active = review.active_request().map(|request| request.id.clone());
    assert_eq!(active.as_deref(), Some("R6"));
    review
        .withdraw_request("R6", 200.0)
        .map(|_| ())
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert!(review.active_request().is_none());
}

/// SCCG 0.21.0 took `EVIDENCE_ITEM` from the claim's and the justification's
/// profiles (#2044). A review saved before, whose packets list it and whose
/// assessments name it, is read and written again as it was; one of 0.21.0
/// that names it is refused.
#[test]
fn a_saved_review_that_names_evidence_item_for_a_claim_or_a_justification_opens() {
    let document = xmi::read(
        include_str!("../../../testdata/sacm/review-packets.sacm.xmi").as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    )
    .unwrap_or_else(|error| panic!("setup: {error:?}"))
    .into_document();
    for (node, profile) in [("G1", "claim_review"), ("J1", "justification_review")] {
        let (pass, guidelines) = first(profile);
        let mut review = Review::new();
        let snapshot = with_case(&document, |case| {
            review
                .assess_by(
                    case,
                    node,
                    &[af_review::Assess {
                        guideline: guidelines[0].clone(),
                        code: "cannot_judge".to_owned(),
                        package: Some("EVIDENCE_BASIS".to_owned()),
                        reason: Some("No metadata.".to_owned()),
                    }],
                    Some("Di"),
                    Some("Claude Code"),
                    28.0,
                )
                .unwrap_or_else(|refusal| panic!("{node}: {refusal:?}"));
            af_review::packet(
                case,
                af_review::Sources {
                    glossary: &af_terms::glossary(&document, "en"),
                    current: &Default::default(),
                    review: &review,
                },
                node,
                None,
            )
            .unwrap_or_else(|refusal| panic!("{node}: {refusal:?}"))
            .snapshot()
        });
        assert!(!snapshot.package_availability.contains_key("EVIDENCE_ITEM"));
        review.record_packet(snapshot);
        let saved: Value =
            serde_json::from_slice(&written(&review, &document)).expect("setup: report");
        let bytes = |value: &Value| serde_json::to_vec(value).expect("setup: json");

        let mut old = saved.clone();
        old["sccgVersion"] = "0.20.0".into();
        old["assessments"][0]["cannotJudge"]["package"] = "EVIDENCE_ITEM".into();
        old["assessments"][0]["sccgVersion"] = "0.20.0".into();
        old["snapshots"][0]["packageAvailability"]["EVIDENCE_ITEM"] =
            serde_json::json!({"state": "not_implemented"});
        old["snapshots"][0]["sccgVersion"] = "0.20.0".into();
        let back = read_back(&bytes(&old), &document);
        assert_eq!(back.assessments()[0].pass, pass);
        // The pass asks what it did, so what was judged still stands.
        assert_eq!(
            with_case(&document, |case| back
                .assessment_state(case, &back.assessments()[0])),
            af_review::State::Current,
            "{node}"
        );
        let again: Value =
            serde_json::from_slice(&written(&back, &document)).expect("setup: report");
        assert_eq!(again["assessments"], old["assessments"], "{node}");
        assert_eq!(again["snapshots"], old["snapshots"], "{node}");

        for part in ["assessments", "snapshots"] {
            let mut new = saved.clone();
            new[part] = old[part].clone();
            new[part][0]["sccgVersion"] = saved[part][0]["sccgVersion"].clone();
            let refused = with_case(&document, |at| report::read(&bytes(&new), at))
                .err()
                .map(|refusal| refusal.code);
            assert_eq!(refused, Some(MALFORMED), "{node} {part}");
        }
    }
}

#[test]
fn contract_five_records_all_packages_and_validates_the_selected_element() {
    let document = parse();
    let mut review = Review::new();
    let mut packet = with_case(&document, |case| {
        af_review::packet(
            case,
            af_review::Sources {
                glossary: &af_terms::glossary(&document, "en"),
                current: &Default::default(),
                review: &review,
            },
            "G1",
            None,
        )
        .expect("G1 packet")
    });
    let snapshot = af_review::availability::Snapshot {
        number: 1,
        ..packet.snapshot()
    };
    for pass in &packet.passes {
        let one = packet
            .clone()
            .of_pass(pass.id.as_deref().expect("claim pass"))
            .expect("pass");
        review.record_packet(one.snapshot());
    }
    assert_eq!(review.snapshots(), std::slice::from_ref(&snapshot));
    let bytes = written(&review, &document);
    assert_eq!(read_back(&bytes, &document).snapshots(), review.snapshots());
    let saved: Value = serde_json::from_slice(&bytes).expect("report");
    for change in [
        "missing",
        "empty",
        "withheld",
        "not_implemented",
        "bad_count",
        "bad_field",
        "scalar_field",
    ] {
        let mut value = saved.clone();
        let packages = &mut value["snapshots"][0]["packageAvailability"];
        match change {
            "missing" => {
                packages
                    .as_object_mut()
                    .expect("packages")
                    .remove("PROJECT_GLOSSARY");
            }
            "bad_count" => {
                packages["PARENT"] =
                    serde_json::json!({"state":"partial","omitted":{"parent_elements":0}});
            }
            "scalar_field" => {
                packages["EVIDENCE_BASIS"] =
                    serde_json::json!({"state":"partial","omitted":{"coverage":1}});
            }
            "bad_field" => {
                packages["PARENT"] =
                    serde_json::json!({"state":"partial","omitted":{"no_such_field":1}});
            }
            _ => packages["SELECTED_CLAIM"]["state"] = change.into(),
        }
        assert_eq!(
            refusal(&serde_json::to_vec(&value).expect("json")).0,
            MALFORMED,
            "{change}"
        );
    }
    // The count itself is what was wrong.
    let mut counted = saved.clone();
    counted["snapshots"][0]["packageAvailability"]["PARENT"] =
        serde_json::json!({"state":"partial","omitted":{"parent_elements":1}});
    read_back(&serde_json::to_vec(&counted).expect("json"), &document);
    // A list can have omissions even without a catalogue limit.
    counted["snapshots"][0]["packageAvailability"]["PROJECT_GLOSSARY"] =
        serde_json::json!({"state":"partial","omitted":{"terms":1}});
    read_back(&serde_json::to_vec(&counted).expect("json"), &document);
    // Of another release, whose packages are not known here, a snapshot
    // still says of what profile and what was supplied.
    counted["snapshots"][0]["sccgVersion"] = "0.14.0".into();
    read_back(&serde_json::to_vec(&counted).expect("json"), &document);
    for (field, blank) in [
        ("profile", serde_json::json!("")),
        ("packageAvailability", serde_json::json!({})),
    ] {
        let mut value = counted.clone();
        value["snapshots"][0][field] = blank;
        assert_eq!(
            refusal(&serde_json::to_vec(&value).expect("json")).0,
            MALFORMED,
            "{field}"
        );
    }
    let selected = packet
        .data_packages
        .iter_mut()
        .find(|p| p.id == "SELECTED_CLAIM")
        .expect("selected");
    selected.state = af_review::Availability::Withheld;
    with_case(&document, |case| packet.check_selected(case.catalogue));
    assert_eq!(packet.status, Some("not_performed"));
    assert!(packet.passes.is_empty() && packet.guidelines.is_empty());
    assert_eq!(packet.reason.as_deref(), Some("SELECTED_CLAIM (withheld)"));
    let skipped = packet.snapshot();
    assert!(skipped.not_performed.is_some());
    review.record_packet(skipped);
    assert_eq!(
        read_back(&written(&review, &document), &document)
            .snapshots()
            .len(),
        2
    );
}

#[test]
fn contract_five_refuses_reviewer_state_but_preserves_a_legacy_blocker() {
    let (review, case) = assessed();
    let mut saved: Value =
        serde_json::from_slice(&written(&review, case.document())).expect("report");
    saved["assessments"][1]["cannotJudge"]["state"] = "partial".into();
    assert_eq!(
        refusal(&serde_json::to_vec(&saved).expect("json")).0,
        MALFORMED
    );
    // SCCG 0.14.0 has contract 5 too: a reason, and no state.
    saved["assessments"][1]["sccgVersion"] = "0.14.0".into();
    assert_eq!(
        refusal(&serde_json::to_vec(&saved).expect("json")).0,
        MALFORMED
    );
    let mut reasoned = saved.clone();
    let blocker = reasoned["assessments"][1]["cannotJudge"]
        .as_object_mut()
        .expect("blocker");
    blocker.remove("state");
    read_back(
        &serde_json::to_vec(&reasoned).expect("json"),
        case.document(),
    );
    // Contract 4 has the state, and one without it says too little.
    reasoned["assessments"][1]["sccgVersion"] = "0.12.2".into();
    assert_eq!(
        refusal(&serde_json::to_vec(&reasoned).expect("json")).0,
        MALFORMED
    );
    let old = &mut saved["assessments"][1];
    old["sccgVersion"] = "0.12.2".into();
    old["cannotJudge"]
        .as_object_mut()
        .expect("blocker")
        .remove("reason");
    let again = read_back(&serde_json::to_vec(&saved).expect("json"), case.document());
    let round: Value = serde_json::from_slice(&written(&again, case.document())).expect("report");
    assert_eq!(saved["assessments"], round["assessments"]);
}

/// #1834: a mark an agent filed names a recorded packet of its node, kept as
/// it is; any other is refused.
#[test]
fn a_mark_names_a_recorded_packet_of_its_node_or_is_refused() {
    let named = |change: fn(&mut Value)| {
        changed(|value| {
            let mark = &mut value["marks"][0];
            mark["packet"] = 1.into();
            mark["client"] = "Claude Code".into();
            mark["sccgVersion"] = "0.14.0".into();
            // Of another release, whose packages are not known here.
            let node = mark["node"].clone();
            value["snapshots"] = serde_json::json!([{
                "number": 1, "node": node, "profile": "claim_review",
                "sccgVersion": "0.14.0", "digest": "a".repeat(64),
                "packageAvailability": { "PARENT": { "state": "empty" } },
            }]);
            change(value);
        })
    };
    let read = read_back(&named(|_| ()), &parse());
    assert_eq!(read.marks()[0].packet, Some(1));
    let case = parse();
    assert_eq!(
        read_back(&written(&read, &case), &case).marks(),
        read.marks()
    );
    let wrong: [fn(&mut Value); 7] = [
        |value| value["marks"][0]["sccgVersion"] = "0.13.0".into(),
        |value| value["snapshots"][0]["notPerformed"] = "Selected element unavailable".into(),
        |value| {
            value["snapshots"][0]["number"] = u32::MAX.into();
            value["marks"][0]["packet"] = u32::MAX.into();
        },
        |value| value["marks"][0]["packet"] = 2.into(),
        |value| value["marks"][0]["client"] = Value::Null,
        |value| value["snapshots"][0]["node"] = "elsewhere".into(),
        |value| value["snapshots"][0]["digest"] = "A".repeat(64).into(),
    ];
    for change in wrong {
        assert_eq!(refusal(&named(change)).0, MALFORMED);
    }
    let twice = named(|value| {
        let again = value["snapshots"][0].clone();
        if let Some(all) = value["snapshots"].as_array_mut() {
            all.push(again);
        }
    });
    assert_eq!(refusal(&twice).0, ID_TWICE);
}

#[test]
fn issue_1929_a_proposal_that_answers_several_is_kept_and_one_of_one_is_written_as_before() {
    let of_one = changed(|_| ());
    assert!(!String::from_utf8_lossy(&of_one).contains("alsoAnswers"));
    // The first proposal of the report answers F1.
    let also = |also: Value| changed(|value| value["proposals"][0]["alsoAnswers"] = also);
    let first: Value = serde_json::from_slice(&of_one).unwrap_or_default();
    assert_eq!(first["proposals"][0]["answers"], "F1");
    let case = parse();
    let read = read_back(&also(serde_json::json!(["F2"])), &case);
    assert_eq!(read.proposals()[0].answers, ["F1", "F2"]);
    assert_eq!(
        read_back(&written(&read, &case), &case).proposals()[0].answers,
        ["F1", "F2"]
    );
    // One named twice, none, or others with no first, is not what this
    // writes.
    for wrong in [
        serde_json::json!(["F1"]),
        serde_json::json!([]),
        Value::Null,
    ] {
        assert_eq!(refusal(&also(wrong.clone())).0, MALFORMED, "{wrong}");
    }
    let none_first = changed(|value| {
        value["proposals"][0]["answers"] = Value::Null;
        value["proposals"][0]["alsoAnswers"] = serde_json::json!(["F2"]);
    });
    assert_eq!(refusal(&none_first).0, MALFORMED);
}
