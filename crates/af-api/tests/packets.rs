//! Review packets through the core (milestone 4, step 3, G2): the packet of
//! a node as the interface shows it and as JSON (PK1, PK6), refusals with a
//! code; the marks of passes that found nothing in the review's answer, with
//! their state (PK7); and the recovery copy's version 4 carrying them (PK8).

use af_api::contract::{
    EditResult, FindingChange, FindingState, OpenResult, PacketResult, ReviewPacket, ReviewResult,
    TextField, Unmarked,
};
use af_api::{Core, FoundRecovery, RecoveryCopy};
use af_layout::Style;

const AT: f64 = 1_764_000_000_000.0;

fn sample() -> Vec<u8> {
    let path = format!(
        "{}/../../testdata/sacm/review-packets.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

fn opened(bytes: &[u8], language: &str) -> Core {
    let mut core = Core::without_fonts(Style::default(), language);
    assert!(
        matches!(core.open(bytes), OpenResult::Opened { .. }),
        "setup"
    );
    core
}

fn packet(core: &Core, node: &str, intent: Option<&str>) -> ReviewPacket {
    match core.packet(node, intent) {
        PacketResult::Packet { packet, .. } => *packet,
        PacketResult::Refused { code, arguments } => panic!("refused {code} {arguments:?}"),
    }
}

fn done(result: ReviewResult) -> u32 {
    match result {
        ReviewResult::Done { revision, .. } => revision,
        ReviewResult::Refused { code, arguments } => panic!("refused {code} {arguments:?}"),
    }
}

fn code(result: ReviewResult) -> String {
    match result {
        ReviewResult::Refused { code, .. } => code,
        ReviewResult::Done { .. } => panic!("not refused"),
    }
}

#[test]
fn pk6_the_packet_as_shown_and_as_json() {
    let core = opened(&sample(), "en");
    let g3 = packet(&core, "G3", None);
    assert_eq!(g3.node.id, "G3");
    assert_eq!(g3.node.identifier.as_deref(), Some("G3"));
    assert_eq!(
        (g3.role.as_str(), g3.element_type.as_str()),
        ("claim", "GSN Goal")
    );
    assert_eq!(g3.profile, "claim_review");
    assert_eq!(g3.sccg_version, "0.12.0");
    assert_eq!(g3.passes.len(), 4);
    let strategy = g3
        .packages
        .iter()
        .find(|package| package.id == "STRATEGY")
        .unwrap_or_else(|| panic!("no STRATEGY"));
    // Both of G3's Strategies, as SCCG 0.12.0 lists them.
    assert_eq!(strategy.state, "available");
    assert_eq!(strategy.display_name, "Connecting strategies");
    let listed: Vec<&str> = strategy
        .data
        .as_ref()
        .and_then(|data| data.get("strategy_elements"))
        .and_then(|list| list.as_array())
        .map(|list| {
            list.iter()
                .filter_map(|item| item["element_id"].as_str())
                .collect()
        })
        .unwrap_or_default();
    assert_eq!(listed, ["S2", "S3"]);
    let parent = g3
        .packages
        .iter()
        .find(|package| package.id == "PARENT")
        .unwrap_or_else(|| panic!("no PARENT"));
    assert_eq!(parent.state, "available");
    assert_eq!(
        parent
            .data
            .as_ref()
            .and_then(|data| data.get("parent_elements"))
            .map(|list| &list[0]["element_id"]),
        Some(&serde_json::json!("S1"))
    );
    // The JSON is the packet as the core built it, snake_case.
    let json: serde_json::Value =
        serde_json::from_str(&g3.json).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(json["element"]["element_id"], "G3");
    assert_eq!(json["profile"]["id"], "claim_review");
    assert!(
        json["review_pass_merge"]
            .as_str()
            .is_some_and(|text| !text.is_empty())
    );
    let precheck = g3
        .prechecks
        .first()
        .unwrap_or_else(|| panic!("no prechecks"));
    // G3's STRATEGY lists both its Strategies; the check that expects it
    // is not run all the same, as SCCG 0.12.0 changed its rule and af-sccg
    // runs 0.11.0's until #1397's L3 (`CHANGED_IN_0_12`).
    assert_eq!(precheck.id, "check-explicit-strategy");
    assert_eq!(precheck.result, "not_run");
    let g1 = packet(&core, "G1", None);
    assert_eq!(g1.prechecks[0].result, "not_run");
}

#[test]
fn pk6_the_intent_is_in_the_packet_and_refusals_are_codes() {
    let core = opened(&sample(), "en");
    let with = packet(&core, "G2", Some("Wet roads?"));
    let intent = with
        .packages
        .last()
        .unwrap_or_else(|| panic!("no packages"));
    assert_eq!(
        (intent.id.as_str(), intent.state.as_str()),
        ("USER_REVIEW_INTENT", "available")
    );
    assert!(with.json.contains("Wet roads?"));
    assert!(matches!(
        core.packet("nothing", None),
        PacketResult::Refused { code, .. } if code == "AF-REVIEW-001"
    ));
    let closed = Core::without_fonts(Style::default(), "en");
    assert!(matches!(
        closed.packet("G1", None),
        PacketResult::Refused { code, .. } if code == "AF-REVIEW-010"
    ));
}

#[test]
fn pk2_the_packet_follows_the_interface_language() {
    let mut core = opened(&sample(), "en");
    core.set_language("ja");
    let g1 = packet(&core, "G1", None);
    assert!(
        g1.json
            .contains("AEB 機能はその ODD の範囲で十分に安全である。"),
        "{}",
        g1.json
    );
}

#[test]
fn pk7_marks_in_the_review_with_their_state() {
    let mut core = opened(&sample(), "en");
    let before = core.review().map(|review| review.revision);
    let revision = done(core.mark_nothing_found("G2", Some("wording"), Some("Ada"), AT));
    assert!(Some(revision) > before);
    assert_eq!(core.revision(), 1, "a mark is not a change of the case");
    let review = core.review().unwrap_or_else(|| panic!("open"));
    assert_eq!(review.marks.len(), 1);
    let mark = &review.marks[0];
    assert_eq!(
        (
            mark.node.id.as_str(),
            mark.node.identifier.as_deref(),
            mark.pass.as_deref(),
            mark.by.as_deref()
        ),
        ("G2", Some("G2"), Some("wording"), Some("Ada"))
    );
    assert_eq!(mark.state, FindingState::Current);
    assert_eq!(
        code(core.mark_nothing_found("G2", Some("nonsense"), None, AT)),
        "AF-REVIEW-027"
    );
    // The node changes: stale.
    let edited = core.set_text(
        "G2",
        TextField::Statement,
        "Unintended braking is prevented.",
    );
    assert!(matches!(edited, EditResult::Applied { .. }), "{edited:?}");
    let review = core.review().unwrap_or_else(|| panic!("open"));
    assert_eq!(
        review.marks[0].state,
        FindingState::Stale {
            changes: vec![FindingChange::Statement]
        }
    );
    done(core.remove_mark("G2", Some("wording")));
    assert!(core.review().is_some_and(|review| review.marks.is_empty()));
    assert_eq!(
        code(core.remove_mark("G2", Some("wording"))),
        "AF-REVIEW-023"
    );
}

#[test]
fn pk8_a_copy_with_marks_is_version_4_and_restores_them() {
    let bytes = sample();
    let mut core = opened(&bytes, "en");
    done(core.mark_nothing_found("Sn1", None, None, AT));
    assert!(core.has_findings(), "a mark is kept as findings are");
    let RecoveryCopy::Keep { copy, .. } = core.recovery_copy("case.sacm.xmi", AT) else {
        panic!("no copy for a mark");
    };
    assert!(copy.contains("\"version\":4"), "{copy}");
    let mut again = opened(&bytes, "en");
    assert!(matches!(
        again.read_recovery(copy.as_bytes()),
        FoundRecovery::Found {
            marks: 1,
            findings: 0,
            proposals: 0,
            ..
        }
    ));
    again.restore(copy.as_bytes());
    let review = again.review().unwrap_or_else(|| panic!("open"));
    assert_eq!(review.marks.len(), 1);
    assert_eq!(review.marks[0].pass, None);
    // Written as version 3, which holds no marks, it is set aside.
    let as_three = copy.replace("\"version\":4", "\"version\":3");
    assert!(matches!(
        again.read_recovery(as_three.as_bytes()),
        FoundRecovery::Unreadable { .. }
    ));
}

#[test]
fn pk7_the_result_names_the_marks_a_finding_took_away() {
    let mut core = opened(&sample(), "en");
    done(core.mark_nothing_found("G2", Some("wording"), None, AT));
    done(core.mark_nothing_found("G2", Some("structure"), None, AT));
    let filed = core.file_finding("G2", &["CL.1".to_owned()], "Vague.", None, None, AT);
    let ReviewResult::Done { unmarked, .. } = filed else {
        panic!("refused");
    };
    assert_eq!(
        unmarked,
        [Unmarked {
            node: "G2".to_owned(),
            pass: Some("wording".to_owned()),
            challenge: None,
        }]
    );
    // A change that takes none away names none.
    let ReviewResult::Done { unmarked, .. } = core.resolve_finding("F1", None, None, AT) else {
        panic!("refused");
    };
    assert!(unmarked.is_empty());
}
