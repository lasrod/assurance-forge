//! The files a case cites by `href`, as the core lists them and holds what
//! the shells hand in (`docs/roadmap/modular-files.md`, SF-1): nothing is
//! read until a shell hands in bytes, which the user chose to read; each
//! opening of a case starts again with nothing read; a file the case does
//! not cite, or cites by an absolute reference, is refused.

use af_api::Core;
use af_api::contract::{LinkResult, LinkedFile, LinkedState, OpenResult};
use af_layout::Style;

fn sample(name: &str) -> Vec<u8> {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

fn opened(name: &str) -> Core {
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(core.open(&sample(name)), OpenResult::Opened { .. }),
        "setup: {name}"
    );
    core
}

/// Each file's document part, its citations, state and code.
fn states(core: &Core) -> Vec<(String, u32, LinkedState, Option<String>)> {
    core.linked_files()
        .into_iter()
        .map(
            |LinkedFile {
                 document,
                 citations,
                 state,
                 code,
                 ..
             }| (document, citations, state, code),
        )
        .collect()
}

#[test]
fn a_case_lists_the_files_it_cites_each_unread_until_a_shell_hands_it_in() {
    let mut core = opened("linked-case.sacm.xmi");
    assert_eq!(
        states(&core),
        [
            (
                "linked-steering.sacm.xmi".to_owned(),
                6,
                LinkedState::Unread,
                None
            ),
            (
                "linked-absent.sacm.xmi".to_owned(),
                1,
                LinkedState::Unread,
                None
            ),
        ]
    );
    let read = core.link_file(
        "linked-steering.sacm.xmi",
        &sample("linked-steering.sacm.xmi"),
    );
    assert!(
        matches!(&read, LinkResult::Read { document, elements } if document == "linked-steering.sacm.xmi" && *elements > 0),
        "{read:?}"
    );
    assert!(core.link_failed("linked-absent.sacm.xmi", "AF-LINKED-001"));
    assert_eq!(
        states(&core),
        [
            (
                "linked-steering.sacm.xmi".to_owned(),
                6,
                LinkedState::Read,
                None
            ),
            (
                "linked-absent.sacm.xmi".to_owned(),
                1,
                LinkedState::Failed,
                Some("AF-LINKED-001".to_owned())
            ),
        ]
    );

    // Each opening asks again: nothing is kept from the last.
    assert!(matches!(
        core.open(&sample("linked-case.sacm.xmi")),
        OpenResult::Opened { .. }
    ));
    assert!(
        states(&core)
            .iter()
            .all(|(_, _, state, _)| *state == LinkedState::Unread)
    );
}

#[test]
fn bytes_that_are_not_sacm_are_refused_with_the_readers_code() {
    let mut core = opened("linked-case.sacm.xmi");
    let refused = core.link_file("linked-steering.sacm.xmi", b"not a case");
    let LinkResult::Refused { code, cause } = refused else {
        panic!("{refused:?}");
    };
    assert_eq!(code, "AF-LINKED-007");
    assert!(cause.is_some_and(|cause| cause.starts_with("SACM-")));
    let listed = core.linked_files();
    assert_eq!(listed[0].state, LinkedState::Failed);
    assert_eq!(listed[0].code.as_deref(), Some("AF-LINKED-007"));
}

#[test]
fn a_file_the_case_does_not_cite_is_refused_and_nothing_is_recorded() {
    let mut core = opened("linked-case.sacm.xmi");
    let refused = core.link_file("other.sacm.xmi", &sample("linked-steering.sacm.xmi"));
    assert_eq!(
        refused,
        LinkResult::Refused {
            code: "AF-LINKED-005".to_owned(),
            cause: None
        }
    );
    assert!(!core.link_failed("other.sacm.xmi", "AF-LINKED-001"));
    // Nor a code that is not a linked file's.
    assert!(!core.link_failed("linked-absent.sacm.xmi", "anything"));
    assert_eq!(core.linked_files().len(), 2);

    // Nothing open: nothing is cited.
    let mut empty = Core::without_fonts(Style::default(), "en");
    assert!(empty.linked_files().is_empty());
    assert!(matches!(
        empty.link_file("linked-steering.sacm.xmi", b""),
        LinkResult::Refused { code, .. } if code == "AF-LINKED-005"
    ));
}

#[test]
fn an_absolute_reference_is_listed_as_not_read_and_never_read() {
    let case = String::from_utf8(sample("linked-case.sacm.xmi"))
        .unwrap_or_default()
        .replace(
            "linked-absent.sacm.xmi#AG1",
            "https://example.org/absent.sacm.xmi#AG1",
        );
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(matches!(
        core.open(case.as_bytes()),
        OpenResult::Opened { .. }
    ));
    let listed = core.linked_files();
    let absolute = listed
        .iter()
        .find(|file| file.document.starts_with("https:"))
        .unwrap_or_else(|| panic!("{listed:?}"));
    assert_eq!(absolute.state, LinkedState::Failed);
    assert_eq!(absolute.code.as_deref(), Some("AF-LINKED-004"));
    assert!(matches!(
        core.link_file("https://example.org/absent.sacm.xmi", &sample("linked-steering.sacm.xmi")),
        LinkResult::Refused { code, .. } if code == "AF-LINKED-004"
    ));
}

#[test]
fn a_case_that_cites_no_file_lists_none() {
    let core = opened("sample.sacm.xmi");
    assert!(core.linked_files().is_empty());
}

/// The codes the core gives for the element `id`.
fn codes(core: &Core, id: &str) -> Vec<String> {
    core.element(id)
        .unwrap_or_else(|| panic!("no {id}"))
        .codes
        .into_iter()
        .map(|code| code.code)
        .collect()
}

#[test]
fn sf2_once_a_linked_file_is_read_its_away_elements_read_through_to_it() {
    let mut core = opened("linked-case.sacm.xmi");
    let revision = core.revision();
    // Not read yet: R21's neutral drawing, AF-VIEW-020.
    assert_eq!(codes(&core, "away_SG1"), ["AF-VIEW-020"]);
    assert!(core.element("away_SG1").and_then(|e| e.away).is_none());

    let _ = core.link_file(
        "linked-steering.sacm.xmi",
        &sample("linked-steering.sacm.xmi"),
    );
    // Read through as soon as the file is read.
    assert!(core.element("away_SG1").and_then(|e| e.away).is_some());
    assert_eq!(codes(&core, "cites_no_file"), ["AF-VIEW-020"]);
    assert!(core.link_failed("linked-absent.sacm.xmi", "AF-LINKED-001"));
    // The document has not changed: its revision stays.
    assert_eq!(core.revision(), revision);
    let details = core
        .element("away_SG1")
        .unwrap_or_else(|| panic!("no away_SG1"));
    assert!(details.codes.is_empty(), "{:?}", details.codes);
    let away = details.away.unwrap_or_else(|| panic!("not away"));
    assert_eq!(away.module, "Steering");
    assert_eq!(away.cites, "linked-steering.sacm.xmi#SG1");
    assert_eq!(away.file.as_deref(), Some("linked-steering.sacm.xmi"));
    assert_eq!(
        core.element("away_SG2")
            .and_then(|e| e.away)
            .map(|a| a.module),
        Some("SteeringInterface".to_owned())
    );
    assert_eq!(codes(&core, "cites_no_element"), ["AF-VIEW-027"]);
    assert_eq!(codes(&core, "cites_no_file"), ["AF-VIEW-026"]);

    // The problem list says the same.
    let problems = core.problems().unwrap_or_else(|| panic!("no problems"));
    let listed: Vec<&str> = problems.problems.iter().map(|p| p.code.as_str()).collect();
    assert!(
        listed.contains(&"AF-VIEW-026") && listed.contains(&"AF-VIEW-027"),
        "{listed:?}"
    );
    assert!(!listed.contains(&"AF-VIEW-020"), "{listed:?}");

    // Another language reads them in it.
    core.set_language("ja");
    assert_eq!(
        core.element("away_SG1").map(|e| e.statement),
        Some(Some(
            "操舵システムは許容できる程度に安全である。".to_owned()
        ))
    );
}

/// The XMI the core writes of the open case.
fn written(core: &mut Core) -> String {
    match core.write() {
        af_api::contract::WriteResult::Written { xmi, .. } => xmi,
        af_api::contract::WriteResult::Refused { code } => panic!("not written: {code}"),
    }
}

#[test]
fn sf4_the_away_dialog_offers_a_linked_files_module_and_cites_it_by_href_as_one_step() {
    use af_api::contract::{EditResult, ElementKind};
    let mut core = opened("linked-case.sacm.xmi");
    // Not offered until the file is read.
    let before = core.away_choices("G1").expect("open");
    assert!(before.modules.iter().all(|module| module.file.is_none()));
    core.link_file(
        "linked-steering.sacm.xmi",
        &sample("linked-steering.sacm.xmi"),
    );
    let choices = core.away_choices("G1").expect("open");
    let module = choices
        .modules
        .iter()
        .find(|module| module.file.as_deref() == Some("linked-steering.sacm.xmi"))
        .expect("the linked file's module");
    assert_eq!(module.identifier, "Steering");
    let candidates: Vec<(&str, &str, Option<&str>)> = module
        .elements
        .iter()
        .map(|element| {
            (
                element.id.as_str(),
                element.identifier.as_str(),
                element.statement.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        candidates,
        [(
            "linked-steering.sacm.xmi#SG2",
            "SG2",
            Some("Lane keeping holds the vehicle within its lane.")
        )]
    );

    let saved = written(&mut core);
    let revision = choices.revision;
    let EditResult::Applied {
        revision: after,
        element: Some(away),
        ..
    } = core.add_away(
        "G1",
        ElementKind::Goal,
        "linked-steering.sacm.xmi#SG2",
        false,
        revision,
    )
    else {
        panic!("not added");
    };
    assert_eq!(after, revision + 1);
    let xmi = written(&mut core);
    assert!(
        xmi.contains("<citedElement href=\"linked-steering.sacm.xmi#SG2\" />"),
        "{xmi}"
    );
    // Read through to the linked file at once.
    assert!(codes(&core, &away).is_empty());
    // One undo step takes it back.
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert_eq!(written(&mut core), saved);
}

/// SF8: a save to another folder is refused for a file that a proxy names
/// too, which no edit rewrites (AF-SAVE-012), and goes ahead without one.
#[test]
fn sf8_a_file_a_proxy_names_is_not_named_anew() {
    use af_api::contract::{Relinked, WriteResult};
    let to = [Relinked {
        from: "linked-steering.sacm.xmi".to_owned(),
        to: "../src/linked-steering.sacm.xmi".to_owned(),
    }];
    let mut core = opened("linked-case.sacm.xmi");
    assert_eq!(core.relink_blocked(&to), None);
    assert!(matches!(
        core.write_relinked(&to),
        WriteResult::Written { .. }
    ));

    let text = String::from_utf8(sample("linked-case.sacm.xmi")).unwrap_or_default();
    let at = text.find("<argumentPackage ").expect("setup: a package");
    let close = at + text[at..].find('>').expect("setup") + 1;
    let proxied = format!(
        "{}<argumentElement href=\"linked-steering.sacm.xmi#SG2\" />{}",
        &text[..close],
        &text[close..]
    );
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(core.open(proxied.as_bytes()), OpenResult::Opened { .. }),
        "setup"
    );
    assert_eq!(
        core.relink_blocked(&to).as_deref(),
        Some("linked-steering.sacm.xmi")
    );
    assert_eq!(
        core.write_relinked(&to),
        WriteResult::Refused {
            code: "AF-SAVE-012".to_owned()
        }
    );
}

const AT: f64 = 1_764_000_000_000.0;
const STEERING: &str = "linked-steering.sacm.xmi";

/// P1's state and why it is stale, as the review gives them.
fn p1(
    core: &Core,
) -> (
    af_api::contract::ProposalState,
    Option<(String, Vec<String>)>,
) {
    let review = core.review().expect("a review");
    let proposal = review
        .proposals
        .iter()
        .find(|proposal| proposal.id == "P1")
        .expect("P1");
    (
        proposal.state,
        proposal
            .held
            .as_ref()
            .map(|held| (held.code.clone(), held.arguments.clone())),
    )
}

/// A core with linked-steering read and P1 made with it, closed.
fn proposed_with_steering() -> Core {
    use af_api::contract::{EditResult, TextField};
    let mut core = opened("linked-case.sacm.xmi");
    assert!(
        matches!(
            core.link_file(STEERING, &sample(STEERING)),
            LinkResult::Read { .. }
        ),
        "setup"
    );
    assert!(
        matches!(
            core.start_proposal(None, None, AT),
            EditResult::Shown { .. }
        ),
        "setup"
    );
    assert!(
        matches!(
            core.set_text("G1", TextField::Statement, "The vehicle is safe."),
            EditResult::Applied { .. }
        ),
        "setup"
    );
    assert!(
        matches!(core.close_proposal(AT + 1.0), EditResult::Shown { .. }),
        "setup"
    );
    core
}

/// The steering file with one statement changed: the same file, edited by
/// its author while the case is open.
fn steering_changed() -> Vec<u8> {
    String::from_utf8(sample(STEERING))
        .unwrap_or_default()
        .replace(
            "The steering system is acceptably safe.",
            "The steering system is safe.",
        )
        .into_bytes()
}

/// SF6: a proposal is current only while every linked file it was made with
/// is read with the bytes it was read with then; changing a linked file,
/// the open file unchanged, makes it stale, saying which file.
#[test]
fn sf6_a_linked_file_changed_with_the_case_unchanged_makes_a_proposal_stale() {
    use af_api::contract::ProposalState;
    let mut core = proposed_with_steering();
    let revision = core.revision();
    assert_eq!(p1(&core), (ProposalState::Current, None));

    assert!(matches!(
        core.link_file(STEERING, &steering_changed()),
        LinkResult::Read { .. }
    ));
    assert_eq!(core.revision(), revision, "the case is unchanged");
    let stale = (
        ProposalState::Stale,
        Some((
            "AF-REVIEW-044".to_owned(),
            vec!["P1".to_owned(), STEERING.to_owned()],
        )),
    );
    assert_eq!(p1(&core), stale);
    // Read again as it was, it is current again.
    assert!(matches!(
        core.link_file(STEERING, &sample(STEERING)),
        LinkResult::Read { .. }
    ));
    assert_eq!(p1(&core), (ProposalState::Current, None));
    // Not there, it cannot be verified.
    assert!(core.link_failed(STEERING, "AF-LINKED-001"));
    assert_eq!(p1(&core), stale);
}

/// #1765: while the proposals wait to be made again after a save to another
/// folder and an undo (RS6), each is as current as it was: the case it was
/// made against is named from the new folder with the case.
#[test]
fn sf8_a_proposal_that_waits_after_a_save_elsewhere_is_still_current() {
    use af_api::contract::{EditResult, ElementKind, ProposalState, Relinked};
    let mut core = proposed_with_steering();
    core.rebase_in_slices(true);
    let to = |part: &str| Relinked {
        from: part.to_owned(),
        to: format!("../src/{part}"),
    };
    // Nothing the proposal, which sets G1's statement, names.
    let revision = core.revision();
    assert!(
        matches!(
            core.add(None, ElementKind::Goal, revision),
            EditResult::Applied { .. }
        ),
        "setup"
    );
    while core.history().rebasing > 0 {
        let _ = core.rebase_next();
    }
    assert_eq!(p1(&core), (ProposalState::Current, None));
    let known = [to(STEERING), to("linked-absent.sacm.xmi")];
    assert!(core.mark_saved_relinked(core.revision(), &known, AT));
    assert_eq!(p1(&core), (ProposalState::Current, None));
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert_eq!(p1(&core), (ProposalState::Current, None));
    while core.history().rebasing > 0 {
        let _ = core.rebase_next();
    }
    assert_eq!(p1(&core), (ProposalState::Current, None));
}

/// #1765: a state undo returns to that names a file by a proxy too, which no
/// edit rewrites, is forgotten by a save to another folder; one whose files
/// keep their names from there is not.
#[test]
fn sf8_undo_gives_back_no_reference_a_save_elsewhere_could_not_rewrite() {
    use af_api::contract::{EditResult, ElementKind, Relinked};
    let text = String::from_utf8(sample("linked-case.sacm.xmi")).unwrap_or_default();
    let at = text.find("<argumentPackage ").expect("setup: a package");
    let close = at + text[at..].find('>').expect("setup") + 1;
    let proxied = format!(
        "{}<argumentElement href=\"proxied.sacm#SG2\" />{}",
        &text[..close],
        &text[close..]
    );
    let named = |part: &str, to: &str| Relinked {
        from: part.to_owned(),
        to: to.to_owned(),
    };
    for (proxy, kept) in [("proxied.sacm", true), ("../src/proxied.sacm", false)] {
        let mut core = Core::without_fonts(Style::default(), "en");
        assert!(
            matches!(core.open(proxied.as_bytes()), OpenResult::Opened { .. }),
            "setup"
        );
        let revision = core.revision();
        assert!(
            matches!(
                core.add(Some("G1"), ElementKind::Goal, revision),
                EditResult::Applied { .. }
            ),
            "setup"
        );
        assert_eq!(core.kept_documents().len(), 3, "the proxy's too");
        let known = [
            named(STEERING, "../src/linked-steering.sacm.xmi"),
            named("linked-absent.sacm.xmi", "../src/linked-absent.sacm.xmi"),
            named("proxied.sacm", proxy),
        ];
        assert!(core.mark_saved_relinked(core.revision(), &known, AT));
        assert_eq!(core.history().can_undo, kept, "{proxy}");
    }
}

/// SF6: the review report records each linked file read and those each
/// proposal was made with, as version 9; read back, the proposal waits
/// until the file is read again with the same bytes, and a file read with
/// other bytes is listed as changed since.
#[test]
fn sf6_a_review_report_records_the_linked_files_and_their_digests() {
    use af_api::contract::{ProposalState, ReviewOpened, ReviewWrite};
    let core = proposed_with_steering();
    let ReviewWrite::Written { json, .. } = core.write_review("linked-case.sacm.xmi", AT + 2.0)
    else {
        panic!("not written");
    };
    let report: serde_json::Value = serde_json::from_str(&json).expect("JSON");
    let digest = report["case"]["linked"][0]["digest"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    assert!(
        digest.starts_with("sha256:") && digest.len() == 7 + 64,
        "{digest}"
    );
    assert_eq!(report["case"]["linked"][0]["document"], STEERING);
    assert_eq!(report["proposals"][0]["linked"], report["case"]["linked"]);
    // The interface's fixture (ui/e2e/linked-review.spec.ts) is this report.
    let path = format!(
        "{}/../../ui/e2e/fixtures/linked.review.json",
        env!("CARGO_MANIFEST_DIR")
    );
    if std::env::var_os("AF_UPDATE_FIXTURES").is_some() {
        std::fs::write(&path, &json).unwrap_or_else(|error| panic!("{path}: {error}"));
    }
    let held = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
    assert_eq!(
        held.replace("\r\n", "\n"),
        json,
        "the fixture is the report"
    );

    let mut again = opened("linked-case.sacm.xmi");
    assert!(matches!(
        again.open_review(json.as_bytes(), AT + 3.0),
        ReviewOpened::Opened { .. }
    ));
    assert_eq!(p1(&again).0, ProposalState::Stale, "not read yet");
    assert!(matches!(
        again.link_file(STEERING, &sample(STEERING)),
        LinkResult::Read { .. }
    ));
    assert_eq!(p1(&again), (ProposalState::Current, None));
    assert!(again.linked_files().iter().all(|file| !file.changed));
    assert!(matches!(
        again.link_file(STEERING, &steering_changed()),
        LinkResult::Read { .. }
    ));
    let listed = again.linked_files();
    let steering = listed
        .iter()
        .find(|file| file.document == STEERING)
        .expect("listed");
    assert!(steering.changed, "changed since the report recorded it");
}

/// SF6: the recovery copy records the linked files read, as version 12;
/// restored, a proposal made with one waits until it is read again with
/// the same bytes, and one read with other bytes is listed as changed.
#[test]
fn sf6_a_recovery_copy_records_the_linked_files_and_says_which_changed() {
    use af_api::RecoveryCopy;
    use af_api::contract::ProposalState;
    let core = proposed_with_steering();
    let RecoveryCopy::Keep { copy, .. } = core.recovery_copy("linked-case.sacm.xmi", AT + 2.0)
    else {
        panic!("no copy");
    };
    let envelope: serde_json::Value = serde_json::from_str(&copy).expect("JSON");
    assert_eq!(envelope["linked"][0]["document"], STEERING);

    let mut restored = opened("linked-case.sacm.xmi");
    let _ = restored.restore(copy.as_bytes());
    assert_eq!(p1(&restored).0, ProposalState::Stale, "not read yet");
    assert!(matches!(
        restored.link_file(STEERING, &steering_changed()),
        LinkResult::Read { .. }
    ));
    assert_eq!(p1(&restored).0, ProposalState::Stale);
    assert!(
        restored
            .linked_files()
            .iter()
            .any(|file| file.document == STEERING && file.changed),
        "says it changed since the copy"
    );
    assert!(matches!(
        restored.link_file(STEERING, &sample(STEERING)),
        LinkResult::Read { .. }
    ));
    assert_eq!(p1(&restored), (ProposalState::Current, None));
}

/// SF6 (#969 PROPOSED 5): an agent's `element` and `review_packet` refuse
/// an element of a linked file, qualified `file#id` as an away element's
/// `cites` gives it, with AF-MCP-027: that file is read-only here, and not
/// reviewed in this case. An id of this file is read as before.
#[test]
fn sf6_an_agent_is_told_a_linked_files_element_is_not_read_here() {
    use af_agent::{PacketRequest, Request};
    let mut core = opened("linked-case.sacm.xmi");
    let _ = core.link_file(STEERING, &sample(STEERING));
    let context = af_api::AgentContext {
        answerer: "file-1",
        case: "linked-case.sacm.xmi",
        client: Some("Claude Code"),
        session: "s1",
        at: AT,
        mode: af_agent::modes::FILE,
    };
    let qualified = format!("{STEERING}#SG1");
    for request in [
        Request::Element(af_agent::ElementRequest {
            id: qualified.clone(),
        }),
        Request::ReviewPacket(PacketRequest {
            node: qualified.clone(),
            intent: None,
            pass: None,
            passes_only: None,
        }),
    ] {
        let refusal = core.answer(request, context).expect_err("refused");
        assert_eq!(
            (refusal.code.as_str(), refusal.arguments.clone()),
            ("AF-MCP-027", vec![qualified.clone()])
        );
    }
    assert!(
        core.answer(
            Request::Element(af_agent::ElementRequest {
                id: "away_SG1".to_owned()
            }),
            context
        )
        .is_ok()
    );
}

/// SF6: a recovery copy of a case with no review records the linked files
/// too, and a report saved records them as read then: each is what a file
/// read later is said changed against.
#[test]
fn sf6_a_file_changed_is_said_against_a_copy_with_no_review_and_the_report_saved() {
    use af_api::RecoveryCopy;
    use af_api::contract::{EditResult, ReviewWrite, TextField};
    let changed = |core: &Core| {
        core.linked_files()
            .iter()
            .any(|file| file.document == STEERING && file.changed)
    };
    let mut core = opened("linked-case.sacm.xmi");
    let _ = core.link_file(STEERING, &sample(STEERING));
    assert!(matches!(
        core.set_text("G1", TextField::Statement, "The vehicle is safe."),
        EditResult::Applied { .. }
    ));
    let RecoveryCopy::Keep { copy, .. } = core.recovery_copy("linked-case.sacm.xmi", AT) else {
        panic!("no copy");
    };
    assert!(!copy.contains("\"review\""), "setup: no review");
    let mut restored = opened("linked-case.sacm.xmi");
    let _ = restored.restore(copy.as_bytes());
    let _ = restored.link_file(STEERING, &steering_changed());
    assert!(changed(&restored), "changed since the copy");

    // Nothing recorded until a report is saved; then what was read.
    let _ = core.link_file(STEERING, &steering_changed());
    assert!(!changed(&core));
    let ReviewWrite::Written {
        review_revision, ..
    } = core.write_review("linked-case.sacm.xmi", AT)
    else {
        panic!("not written");
    };
    assert!(core.mark_review_saved(review_revision, 0.0));
    let _ = core.link_file(STEERING, &sample(STEERING));
    assert!(changed(&core), "changed since the report saved");
}
