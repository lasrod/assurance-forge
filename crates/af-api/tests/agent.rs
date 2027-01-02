//! An agent's requests answered on the open case (milestone 5, step 1;
//! MF1 to MF17): each tool's answer on a sample, paging and its caps, a
//! finding filed from its packet and stamped with its client, a session's
//! own review not read back by its pass reviewers until it ends, and every
//! refusal made to fire.

mod shown;

use af_agent::{
    Answer, FileFinding, GuidelinesRequest, MarkRequest, PacketRequest, ProblemsRequest, Refusal,
    Request, ReviewRequest, TreeRequest,
};
use af_api::contract::{EditResult, ElementKind, OpenResult};
use af_api::{AgentContext, Core};
use af_layout::Style;

const AT: f64 = 1_764_000_000_000.0;

fn context() -> AgentContext<'static> {
    AgentContext {
        answerer: "file-1",
        case: "prechecks.sacm.xmi",
        client: Some("Claude Code"),
        session: "s1",
        at: AT,
        mode: af_agent::modes::FILE,
    }
}

fn opened() -> Core {
    let path = format!(
        "{}/../../testdata/sacm/prechecks.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(core.open(&bytes), OpenResult::Opened { .. }),
        "setup"
    );
    core
}

fn answer(core: &mut Core, request: Request) -> Answer {
    core.answer(request, context())
        .unwrap_or_else(|refusal| panic!("{refusal:?}"))
}

fn refusal(core: &mut Core, request: Request) -> Refusal {
    match core.answer(request, context()) {
        Ok(answer) => panic!("answered: {answer:?}"),
        Err(refusal) => refusal,
    }
}

fn claim_pass() -> (String, Vec<String>) {
    let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
    let profile = catalogue
        .review_profiles
        .iter()
        .find(|profile| profile.id == "claim_review")
        .unwrap_or_else(|| panic!("claim_review"));
    let pass = &profile.review_passes[0];
    (pass.id.clone(), pass.guideline_ids.clone())
}

fn packet_ref(core: &mut Core, node: &str) -> String {
    match answer(
        core,
        Request::ReviewPacket(PacketRequest {
            node: node.to_owned(),
            intent: None,
            pass: None,
            passes_only: None,
        }),
    ) {
        Answer::Packet(packet) => {
            assert!(
                packet.packet["sccg_version"].is_string(),
                "{:?}",
                packet.packet
            );
            packet.packet_ref
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn nothing_open_is_said() {
    let mut core = Core::without_fonts(Style::default(), "en");
    assert_eq!(refusal(&mut core, Request::CaseOverview).code, "AF-MCP-001");
}

#[test]
fn the_overview_and_an_element_name_their_case() {
    let mut core = opened();
    let Answer::Overview(overview) = answer(&mut core, Request::CaseOverview) else {
        panic!("overview");
    };
    assert_eq!(overview.of.case, "prechecks.sacm.xmi");
    assert!(overview.of.state.starts_with("file-1."));
    assert!(
        overview
            .nodes
            .iter()
            .any(|count| count.name == "goal" && count.count > 0)
    );
    assert_eq!(overview.findings_open, 0);

    let Answer::Element(element) = answer(
        &mut core,
        Request::Element(af_agent::ElementRequest {
            id: "G3".to_owned(),
        }),
    ) else {
        panic!("element");
    };
    assert_eq!(element.node.identifier.as_deref(), Some("G3"));
    assert_eq!(element.node.kind.as_deref(), Some("goal"));
    assert!(element.above.iter().any(|line| line.kind == "supportedBy"));
    // The case's text is data, in its field.
    assert!(element.statement.is_some());
    assert_eq!(
        refusal(
            &mut core,
            Request::Element(af_agent::ElementRequest {
                id: "nothing".to_owned()
            })
        )
        .code,
        "AF-REVIEW-001"
    );
}

#[test]
fn the_tree_is_cut_to_its_depth_and_paged_and_a_cap_is_refused() {
    let mut core = opened();
    let tree =
        |core: &mut Core, asked: TreeRequest| match answer(core, Request::ArgumentTree(asked)) {
            Answer::Tree(tree) => tree,
            other => panic!("{other:?}"),
        };
    let top = tree(
        &mut core,
        TreeRequest {
            depth: Some(1),
            ..TreeRequest::default()
        },
    );
    // Depth counts the levels below the start: the roots and their children.
    assert!(top.rows.iter().all(|row| row.level <= 2), "{:?}", top.rows);
    assert!(top.rows.iter().any(|row| row.level == 2), "{:?}", top.rows);
    let from = tree(
        &mut core,
        TreeRequest {
            from: Some("G2".to_owned()),
            depth: Some(1),
            ..TreeRequest::default()
        },
    );
    assert_eq!(from.rows[0].node.id, "G2");
    assert_eq!(from.rows[0].level, 1);
    assert!(from.rows.len() > 1, "{:?}", from.rows);
    assert!(
        from.rows.iter().skip(1).all(|row| row.level == 2),
        "{:?}",
        from.rows
    );
    // Paged, two at a time, the cursor going on where it left off.
    let first = tree(
        &mut core,
        TreeRequest {
            depth: Some(6),
            limit: Some(2),
            ..TreeRequest::default()
        },
    );
    assert_eq!(first.rows.len(), 2);
    let next = first.next.clone().unwrap_or_else(|| panic!("more rows"));
    let second = tree(
        &mut core,
        TreeRequest {
            depth: Some(6),
            limit: Some(2),
            cursor: Some(next.clone()),
            ..TreeRequest::default()
        },
    );
    assert_ne!(second.rows[0].node.id, first.rows[0].node.id);
    // A cursor is of its tool: the tree's is refused by the problems.
    assert_eq!(
        refusal(
            &mut core,
            Request::Problems(ProblemsRequest {
                cursor: Some(next.clone()),
                ..ProblemsRequest::default()
            })
        )
        .code,
        "AF-MCP-012"
    );
    // Over the caps: refused, not cut down (MF6).
    let over = refusal(
        &mut core,
        Request::ArgumentTree(TreeRequest {
            depth: Some(7),
            ..TreeRequest::default()
        }),
    );
    assert_eq!(
        (over.code.as_str(), over.arguments[0].as_str()),
        ("AF-MCP-011", "depth")
    );
    assert_eq!(
        refusal(
            &mut core,
            Request::ArgumentTree(TreeRequest {
                limit: Some(500),
                ..TreeRequest::default()
            })
        )
        .code,
        "AF-MCP-011"
    );
    // The case changed: the cursor is of another state (MF13).
    let revision = core.revision();
    assert!(matches!(
        core.add(None, ElementKind::Goal, revision),
        EditResult::Applied { .. }
    ));
    assert_eq!(
        refusal(
            &mut core,
            Request::ArgumentTree(TreeRequest {
                depth: Some(6),
                limit: Some(2),
                cursor: Some(next),
                ..TreeRequest::default()
            })
        )
        .code,
        "AF-MCP-012"
    );
}

/// A severity or source no problem has is refused, naming the argument and
/// the value (#592): filtered by it, the list would be empty, and an agent
/// would read that as no such problem.
#[test]
fn problems_refuses_a_severity_or_source_it_does_not_know() {
    let mut core = opened();
    for (severity, source, argument, value) in [
        (Some("information"), None, "severity", "information"),
        (None, Some("nowhere"), "source", "nowhere"),
    ] {
        let refused = refusal(
            &mut core,
            Request::Problems(ProblemsRequest {
                severity: severity.map(|word| vec!["warning".to_owned(), word.to_owned()]),
                source: source.map(|word| vec!["gsn".to_owned(), word.to_owned()]),
                ..ProblemsRequest::default()
            }),
        );
        assert_eq!(refused.code, "AF-MCP-011", "{argument}");
        assert_eq!(refused.arguments, vec![argument, value], "{argument}");
    }
    // Each word an answer gives is taken.
    let Answer::Problems(all) = answer(&mut core, Request::Problems(ProblemsRequest::default()))
    else {
        panic!("problems");
    };
    let severities: Vec<String> = ["error", "warning", "info"].map(str::to_owned).to_vec();
    let sources: Vec<String> = [
        "gsn",
        "sacm",
        "read",
        "diagram",
        "evidence",
        "glossary",
        "guidelines",
        "review",
    ]
    .map(str::to_owned)
    .to_vec();
    assert!(
        all.rows
            .iter()
            .all(|row| severities.contains(&row.severity) && sources.contains(&row.source))
    );
    let Answer::Problems(taken) = answer(
        &mut core,
        Request::Problems(ProblemsRequest {
            severity: Some(severities),
            source: Some(sources),
            ..ProblemsRequest::default()
        }),
    ) else {
        panic!("problems");
    };
    assert_eq!(taken.rows.len(), all.rows.len().min(50));
}

#[test]
fn problems_are_filtered_and_guidelines_given_by_profile_and_pass() {
    let mut core = opened();
    let Answer::Problems(all) = answer(&mut core, Request::Problems(ProblemsRequest::default()))
    else {
        panic!("problems");
    };
    let Answer::Problems(warnings) = answer(
        &mut core,
        Request::Problems(ProblemsRequest {
            severity: Some(vec!["warning".to_owned()]),
            ..ProblemsRequest::default()
        }),
    ) else {
        panic!("problems");
    };
    assert!(
        warnings
            .rows
            .iter()
            .all(|problem| problem.severity == "warning")
    );
    assert!(warnings.rows.len() <= all.rows.len());

    let (pass, ids) = claim_pass();
    let Answer::Guidelines(guidelines) = answer(
        &mut core,
        Request::Guidelines(GuidelinesRequest {
            profile: Some("claim_review".to_owned()),
            pass: Some(pass),
            ids: None,
        }),
    ) else {
        panic!("guidelines");
    };
    let got: Vec<String> = guidelines
        .guidelines
        .iter()
        .filter_map(|each| each["id"].as_str().map(str::to_owned))
        .collect();
    assert_eq!(got.len(), ids.len());
    assert!(got.iter().all(|id| ids.contains(id)));
    // A pass names nothing without its profile.
    let lone = refusal(
        &mut core,
        Request::Guidelines(GuidelinesRequest {
            pass: Some("wording".to_owned()),
            ..GuidelinesRequest::default()
        }),
    );
    assert_eq!(lone.code, "AF-MCP-011");
}

#[test]
fn a_finding_is_filed_from_its_packet_with_its_client_and_checked_against_it() {
    let mut core = opened();
    let (pass, ids) = claim_pass();
    let packet = packet_ref(&mut core, "G3");
    let file = |packet: &str, guideline: String| {
        Request::FileFinding(FileFinding {
            packet: packet.to_owned(),
            pass: Some(pass.clone()),
            guideline,
            problem: "Vague.".to_owned(),
            repair: None,
            reviewer: None,
            doubt: None,
        })
    };
    let Answer::Filed(filed) = answer(&mut core, file(&packet, ids[0].clone())) else {
        panic!("filed");
    };
    assert_eq!(filed.finding.as_deref(), Some("F1"));
    let Answer::Review(review) = answer(&mut core, Request::Review(ReviewRequest::default()))
    else {
        panic!("review");
    };
    assert_eq!(review.findings[0].client.as_deref(), Some("Claude Code"));
    assert_eq!(review.findings[0].node.id, "G3");
    // The interface is told too, so a person sees an agent's finding as one
    // (RA3).
    let shown = core.review().unwrap_or_else(|| panic!("review"));
    assert_eq!(shown.findings[0].client.as_deref(), Some("Claude Code"));
    // The open finding is a problem, its arguments by name and as plain
    // text, not quoted as JSON.
    let Answer::Problems(problems) =
        answer(&mut core, Request::Problems(ProblemsRequest::default()))
    else {
        panic!("problems");
    };
    let arguments: Vec<(&str, &str)> = problems
        .rows
        .iter()
        .filter(|problem| problem.source == "review")
        .flat_map(|problem| &problem.arguments)
        .map(|argument| (argument.name.as_str(), argument.value.as_str()))
        .collect();
    assert!(arguments.contains(&("finding", "F1")), "{arguments:?}");
    assert!(arguments.contains(&("problem", "Vague.")), "{arguments:?}");
    // And which agent filed it, for the Problems panel to say (FI5).
    assert!(
        arguments.contains(&("client", "Claude Code")),
        "{arguments:?}"
    );

    // A page of the review is of the review as it was: after a filing, its
    // cursor is refused, and the agent reads again (MF13).
    assert!(matches!(
        answer(&mut core, file(&packet, ids[0].clone())),
        Answer::Filed(_)
    ));
    let Answer::Review(paged) = answer(
        &mut core,
        Request::Review(ReviewRequest {
            limit: Some(1),
            cursor: None,
        }),
    ) else {
        panic!("review");
    };
    let next = paged.next.unwrap_or_else(|| panic!("a second page"));
    assert!(matches!(
        answer(&mut core, file(&packet, ids[0].clone())),
        Answer::Filed(_)
    ));
    assert_eq!(
        refusal(
            &mut core,
            Request::Review(ReviewRequest {
                limit: Some(1),
                cursor: Some(next),
            })
        )
        .code,
        "AF-MCP-012"
    );

    // A guideline of another pass is refused against the packet (PK9).
    let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
    let other = catalogue
        .review_profiles
        .iter()
        .find(|profile| profile.id == "claim_review")
        .map(|profile| profile.review_passes[1].guideline_ids[0].clone())
        .unwrap_or_default();
    assert_eq!(
        refusal(&mut core, file(&packet, other)).code,
        "AF-REVIEW-025"
    );
    // A packet reference that is not one.
    assert_eq!(
        refusal(&mut core, file("{\"node\":\"G3\"}", ids[0].clone())).code,
        "AF-MCP-011"
    );
    // The case changed since the packet: read again first (MF13).
    let revision = core.revision();
    assert!(matches!(
        core.add(None, ElementKind::Goal, revision),
        EditResult::Applied { .. }
    ));
    assert_eq!(
        refusal(&mut core, file(&packet, ids[0].clone())).code,
        "AF-MCP-006"
    );
}

/// A pass reviewer is not shown what the other passes of its review found
/// (DI5, MF17; #804): what its session filed is left out of `review_packet`'s
/// `prior_findings` and of `element`'s findings, marks and problems, on the
/// node and on its neighbours. Findings of an earlier review, a person's or
/// another session's, are still there, as SCCG's `prior_findings` are; and
/// `review` lists everything.
#[test]
fn a_sessions_own_review_is_not_shown_back_to_its_pass_reviewers() {
    let mut core = opened();
    let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
    let passes = &catalogue
        .review_profiles
        .iter()
        .find(|profile| profile.id == "claim_review")
        .unwrap_or_else(|| panic!("claim_review"))
        .review_passes;
    let (first, second, third) = (&passes[0], &passes[1], &passes[2]);
    let in_session = |session: &'static str| AgentContext {
        session,
        ..context()
    };
    let ask = |core: &mut Core, session: &'static str, request: Request| {
        core.answer(request, in_session(session))
            .unwrap_or_else(|refusal| panic!("{refusal:?}"))
    };
    let packet = |core: &mut Core, session: &'static str, node: &str| match ask(
        core,
        session,
        Request::ReviewPacket(PacketRequest {
            node: node.to_owned(),
            intent: None,
            pass: None,
            passes_only: None,
        }),
    ) {
        Answer::Packet(packet) => packet,
        other => panic!("{other:?}"),
    };
    let prior = |packet: &af_agent::Packet| -> Vec<String> {
        packet.packet["data_packages"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|package| package["id"] == "CHANGE_HISTORY")
            .flat_map(|package| package["data"]["prior_findings"].as_array().cloned())
            .flatten()
            .map(|finding| {
                finding["finding_id"]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned()
            })
            .collect()
    };
    let element = |core: &mut Core, session: &'static str, id: &str| match ask(
        core,
        session,
        Request::Element(af_agent::ElementRequest { id: id.to_owned() }),
    ) {
        Answer::Element(element) => element,
        other => panic!("{other:?}"),
    };
    let findings = |element: &af_agent::Element| -> Vec<String> {
        element
            .findings
            .iter()
            .map(|finding| finding.id.clone())
            .collect()
    };
    let in_problems = |element: &af_agent::Element| -> Vec<String> {
        element
            .problems
            .iter()
            .filter(|problem| problem.source == "review")
            .flat_map(|problem| &problem.arguments)
            .filter(|argument| argument.name == "finding")
            .map(|argument| argument.value.clone())
            .collect()
    };

    // An earlier review: a person's finding, in the third pass.
    assert!(matches!(
        core.file_finding(
            "G3",
            &third.guideline_ids[..1],
            "Raised before.",
            None,
            Some("Ada"),
            AT
        ),
        af_api::contract::ReviewResult::Done { .. }
    ));
    // This review's first pass files F2 on G3 in session s1.
    let read = packet(&mut core, "s1", "G3");
    assert_eq!(prior(&read), ["F1"]);
    let Answer::Filed(filed) = ask(
        &mut core,
        "s1",
        Request::FileFinding(FileFinding {
            packet: read.packet_ref.clone(),
            pass: Some(first.id.clone()),
            guideline: first.guideline_ids[0].clone(),
            problem: "Found by the first pass.".to_owned(),
            repair: None,
            reviewer: None,
            doubt: None,
        }),
    ) else {
        panic!("filed");
    };
    assert_eq!(filed.finding.as_deref(), Some("F2"));
    // Its second pass marks G3 as having found nothing.
    assert!(matches!(
        ask(
            &mut core,
            "s1",
            Request::MarkNothingFound(MarkRequest {
                packet: read.packet_ref.clone(),
                pass: Some(second.id.clone()),
                reviewer: None,
                challenge: None,
            })
        ),
        Answer::Filed(_)
    ));

    // The next pass of s1 reads the packet and the element: the earlier
    // review's finding, not this one's finding or mark.
    assert_eq!(prior(&packet(&mut core, "s1", "G3")), ["F1"]);
    let g3 = element(&mut core, "s1", "G3");
    assert_eq!(findings(&g3), ["F1"]);
    assert!(g3.marks.is_empty(), "{:?}", g3.marks);
    assert_eq!(in_problems(&g3), ["F1"]);
    // Nor on a neighbour: G3 is in its parent's packet (#804's `ar_1`).
    let parent = g3
        .above
        .iter()
        .find(|line| line.kind == "supportedBy")
        .map(|line| line.node.id.clone())
        .unwrap_or_else(|| panic!("G3 has a parent"));
    assert_eq!(prior(&packet(&mut core, "s1", &parent)), ["F1"]);
    assert_eq!(prior(&packet(&mut core, "s2", &parent)), ["F1", "F2"]);

    // Another session, a later review, has both as history.
    assert_eq!(prior(&packet(&mut core, "s2", "G3")), ["F1", "F2"]);
    let g3 = element(&mut core, "s2", "G3");
    assert_eq!(findings(&g3), ["F1", "F2"]);
    assert_eq!(g3.marks.len(), 1);
    assert_eq!(in_problems(&g3), ["F1", "F2"]);
    // The review lists all of it to the session that filed it.
    let Answer::Review(review) = ask(&mut core, "s1", Request::Review(ReviewRequest::default()))
    else {
        panic!("review");
    };
    assert_eq!(review.findings.len(), 2);
    assert_eq!(review.marks.len(), 1);
    // A person's packet is the whole review's.
    let af_api::contract::PacketResult::Packet { packet: shown, .. } = core.packet("G3", None)
    else {
        panic!("packet");
    };
    assert!(shown.json.contains("\"F2\""), "{}", shown.json);
}

/// A review put in the place of the open one, by a recovery copy, is not
/// what a session filed: its F1 is another finding, read as history (MF17).
#[test]
fn a_restored_review_is_not_the_sessions_own() {
    let (pass, ids) = claim_pass();
    // The copy: a person's finding F1 on G3, from before a crash.
    let mut before = opened();
    assert!(matches!(
        before.file_finding("G3", &ids[..1], "From before.", None, Some("Ada"), AT),
        af_api::contract::ReviewResult::Done { .. }
    ));
    let af_api::contract::RecoveryCopy::Keep { copy, .. } =
        before.recovery_copy("prechecks.sacm.xmi", AT)
    else {
        panic!("no copy");
    };
    // The session files its own F1 before the copy is restored.
    let mut core = opened();
    let packet = packet_ref(&mut core, "G3");
    let Answer::Filed(filed) = answer(
        &mut core,
        Request::FileFinding(FileFinding {
            packet,
            pass: Some(pass),
            guideline: ids[0].clone(),
            problem: "Found now.".to_owned(),
            repair: None,
            reviewer: None,
            doubt: None,
        }),
    ) else {
        panic!("filed");
    };
    assert_eq!(filed.finding.as_deref(), Some("F1"));
    core.restore(copy.as_bytes());
    let Answer::Element(element) = answer(
        &mut core,
        Request::Element(af_agent::ElementRequest {
            id: "G3".to_owned(),
        }),
    ) else {
        panic!("element");
    };
    let problems: Vec<&str> = element
        .findings
        .iter()
        .map(|finding| finding.problem.as_str())
        .collect();
    assert_eq!(problems, ["From before."]);
}

/// The ids of `CHANGE_HISTORY.prior_findings` in an agent's packet.
fn prior_of(packet: &af_agent::Packet) -> Vec<String> {
    packet.packet["data_packages"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|package| package["id"] == "CHANGE_HISTORY")
        .flat_map(|package| package["data"]["prior_findings"].as_array().cloned())
        .flatten()
        .map(|finding| {
            finding["finding_id"]
                .as_str()
                .unwrap_or_default()
                .to_owned()
        })
        .collect()
}

/// G3's packet as the session `session` reads it.
fn g3_packet(core: &mut Core, session: &'static str) -> af_agent::Packet {
    let asked = Request::ReviewPacket(PacketRequest {
        node: "G3".to_owned(),
        intent: None,
        pass: None,
        passes_only: None,
    });
    match core.answer(
        asked,
        AgentContext {
            session,
            ..context()
        },
    ) {
        Ok(Answer::Packet(packet)) => packet,
        other => panic!("{other:?}"),
    }
}

/// The prior findings of G3's packet as the session `session` reads it.
fn g3_prior(core: &mut Core, session: &'static str) -> Vec<String> {
    prior_of(&g3_packet(core, session))
}

/// Files a finding on G3 in the session `session`, in the pass of
/// `claim_review` at `pass`, from a packet read just before: its id.
fn file_on_g3(core: &mut Core, session: &'static str, pass: usize, problem: &str) -> String {
    let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
    let pass = &catalogue
        .review_profiles
        .iter()
        .find(|profile| profile.id == "claim_review")
        .unwrap_or_else(|| panic!("claim_review"))
        .review_passes[pass];
    let packet = g3_packet(core, session).packet_ref;
    let filed = core.answer(
        Request::FileFinding(FileFinding {
            packet,
            pass: Some(pass.id.clone()),
            guideline: pass.guideline_ids[0].clone(),
            problem: problem.to_owned(),
            repair: None,
            reviewer: None,
            doubt: None,
        }),
        AgentContext {
            session,
            ..context()
        },
    );
    match filed {
        Ok(Answer::Filed(filed)) => filed.finding.unwrap_or_default(),
        other => panic!("{other:?}"),
    }
}

/// A review ends when af-mcp saves it on a file (MF17, decided by the user
/// on 7 December 2026): a review after it in the same session reads what it
/// filed as prior findings, while its own passes still do not read each
/// other's.
#[test]
fn after_save_review_the_same_session_reads_the_saved_reviews_findings_as_prior() {
    let mut core = opened();
    // The first review: its first pass files F1; its next pass reads none.
    assert_eq!(file_on_g3(&mut core, "s1", 0, "Found first."), "F1");
    assert_eq!(g3_prior(&mut core, "s1"), Vec::<String>::new());
    // Saved (af-mcp's `save_review`): the review ends.
    core.review_saved_by_agent();
    // The second review, in the same session: F1 is an earlier review's.
    assert_eq!(g3_prior(&mut core, "s1"), ["F1"]);
    assert_eq!(file_on_g3(&mut core, "s1", 0, "Found again."), "F2");
    // Its next pass reads F1, not its sibling's F2.
    assert_eq!(g3_prior(&mut core, "s1"), ["F1"]);
    let Answer::Element(element) = answer(
        &mut core,
        Request::Element(af_agent::ElementRequest {
            id: "G3".to_owned(),
        }),
    ) else {
        panic!("element");
    };
    let findings: Vec<&str> = element.findings.iter().map(|f| f.id.as_str()).collect();
    assert_eq!(findings, ["F1"]);
}

/// A review ends when a new review request starts in the application (MF17,
/// decided by the user on 7 December 2026): what the session filed for R1,
/// findings and marks, is an earlier review's to the review of R2, in the
/// same session; R2's passes still do not read each other's.
#[test]
fn a_new_review_request_makes_the_last_reviews_findings_prior_in_the_same_session() {
    let mut core = opened();
    let ask = |core: &mut Core| {
        core.ask_review(
            af_api::contract::ReviewScope::Element,
            vec!["G3".to_owned()],
            None,
            AT,
        )
    };
    assert!(matches!(
        ask(&mut core),
        af_api::contract::ReviewResult::Done { .. }
    ));
    // R1: the first pass files F1, the second marks G3 as having found
    // nothing; the third pass reads neither.
    assert_eq!(file_on_g3(&mut core, "s1", 0, "Found for R1."), "F1");
    let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
    let second = catalogue
        .review_profiles
        .iter()
        .find(|profile| profile.id == "claim_review")
        .unwrap_or_else(|| panic!("claim_review"))
        .review_passes[1]
        .id
        .clone();
    let packet = g3_packet(&mut core, "s1").packet_ref;
    assert!(matches!(
        answer(
            &mut core,
            Request::MarkNothingFound(MarkRequest {
                packet,
                pass: Some(second),
                reviewer: None,
                challenge: None,
            })
        ),
        Answer::Filed(_)
    ));
    assert_eq!(g3_prior(&mut core, "s1"), Vec::<String>::new());
    let element = |core: &mut Core| match answer(
        core,
        Request::Element(af_agent::ElementRequest {
            id: "G3".to_owned(),
        }),
    ) {
        Answer::Element(element) => element,
        other => panic!("{other:?}"),
    };
    assert!(element(&mut core).marks.is_empty());
    // The user asks again: R2 replaces R1, and R1's review ended.
    assert!(matches!(
        ask(&mut core),
        af_api::contract::ReviewResult::Done { .. }
    ));
    assert_eq!(g3_prior(&mut core, "s1"), ["F1"]);
    let g3 = element(&mut core);
    assert_eq!(g3.findings.len(), 1);
    assert_eq!(g3.marks.len(), 1);
    // R2's first pass files F2; its next pass reads F1, not F2.
    assert_eq!(file_on_g3(&mut core, "s1", 0, "Found for R2."), "F2");
    assert_eq!(g3_prior(&mut core, "s1"), ["F1"]);
}

/// A finding a person resolved or edited is a prior finding at once (MF17,
/// decided by the user on 7 December 2026), in the session that filed it,
/// while the review is under way; and stays one when opened again. One
/// resolved by accepting a proposal that answers it is too.
#[test]
fn a_finding_a_person_resolved_or_edited_is_prior_at_once() {
    let mut core = opened();
    for (pass, problem) in [(0, "First."), (1, "Second."), (2, "Third.")] {
        file_on_g3(&mut core, "s1", pass, problem);
    }
    assert_eq!(g3_prior(&mut core, "s1"), Vec::<String>::new());
    // Resolved by a person: prior at once, and still when opened again.
    assert!(matches!(
        core.resolve_finding("F1", None, Some("Ada"), Some("Fixed."), AT),
        af_api::contract::ReviewResult::Done { .. }
    ));
    assert_eq!(g3_prior(&mut core, "s1"), ["F1"]);
    assert!(matches!(
        core.reopen_finding("F1"),
        af_api::contract::ReviewResult::Done { .. }
    ));
    assert_eq!(g3_prior(&mut core, "s1"), ["F1"]);
    // Edited by a person: its words.
    let cited = core
        .review()
        .and_then(|review| {
            review
                .findings
                .iter()
                .find(|finding| finding.id == "F2")
                .map(|finding| finding.guidelines.clone())
        })
        .unwrap_or_else(|| panic!("F2"));
    assert!(matches!(
        core.edit_finding("F2", None, &cited, "Second, reworded.", None, AT),
        af_api::contract::ReviewResult::Done { .. }
    ));
    assert_eq!(g3_prior(&mut core, "s1"), ["F1", "F2"]);
    // Resolved by accepting the proposal that answers it.
    let state = state(&mut core);
    let commands = vec![af_agent::ProposedCommand(
        serde_json::json!({
            "command": "setText", "element": "G3", "field": "Statement",
            "text": "The brake stops the car within 40 m.", "language": "en"
        })
        .as_object()
        .cloned()
        .unwrap_or_default(),
    )];
    let Ok(Answer::Proposed(proposed)) = core.answer(
        Request::Propose(af_agent::ProposeRequest {
            commands,
            answers: vec!["F3".to_owned()],
            state,
            preview: Some(false),
            reviewer: None,
            after: None,
            new_pattern: None,
            why: None,
        }),
        context(),
    ) else {
        panic!("proposed");
    };
    let proposal = proposed.proposal.unwrap_or_default();
    assert_eq!(g3_prior(&mut core, "s1"), ["F1", "F2"]);
    assert!(matches!(
        core.accept_proposal(&proposal, Some("Done."), Some("Ada"), AT),
        EditResult::Applied { .. }
    ));
    assert_eq!(g3_prior(&mut core, "s1"), ["F1", "F2", "F3"]);
}

/// `cite_finding` on G3 in the session `session`: the finding cited, or
/// the refusal's code and arguments.
fn cite_on_g3(
    core: &mut Core,
    session: &'static str,
    pass: usize,
    finding: &str,
) -> Result<Option<String>, (String, Vec<String>)> {
    let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
    let pass = catalogue
        .review_profiles
        .iter()
        .find(|profile| profile.id == "claim_review")
        .unwrap_or_else(|| panic!("claim_review"))
        .review_passes[pass]
        .id
        .clone();
    let packet = g3_packet(core, session).packet_ref;
    match core.answer(
        Request::CiteFinding(af_agent::CiteRequest {
            packet,
            pass: Some(pass),
            finding: finding.to_owned(),
            reviewer: None,
        }),
        AgentContext {
            session,
            ..context()
        },
    ) {
        Ok(Answer::Filed(filed)) => Ok(filed.finding),
        Ok(other) => panic!("{other:?}"),
        Err(refusal) => Err((refusal.code, refusal.arguments)),
    }
}

/// A later review cites an open prior finding that still applies instead
/// of filing it again (MF18, #815): kept on the finding with the client
/// and when, in the review a person reads, the finding's words and the
/// case as they were. Only a prior finding, open, of the packet's node and
/// the pass named, is cited.
#[test]
fn mf18_a_later_review_cites_an_open_prior_finding_that_still_applies() {
    let mut core = opened();
    let revision = core.history().revision;
    // An earlier review: F1 in the first pass, F2 in the second; saved.
    assert_eq!(file_on_g3(&mut core, "s1", 0, "Vague."), "F1");
    assert_eq!(file_on_g3(&mut core, "s1", 1, "Unsupported."), "F2");
    // Before the review ends, they are this session's own: not cited.
    assert_eq!(
        cite_on_g3(&mut core, "s1", 0, "F1"),
        Err(("AF-MCP-023".to_owned(), vec!["F1".to_owned()]))
    );
    core.review_saved_by_agent();
    let before = core.review().map(|review| review.findings);

    // The later review's first pass cites F1.
    assert_eq!(
        cite_on_g3(&mut core, "s1", 0, "F1"),
        Ok(Some("F1".to_owned()))
    );
    let findings = core
        .review()
        .map(|review| review.findings)
        .unwrap_or_default();
    let f1 = findings.iter().find(|finding| finding.id == "F1");
    assert_eq!(
        f1.and_then(|finding| finding.still_applies.clone()),
        Some(af_api::contract::StillApplies {
            at: AT,
            by: None,
            client: Some("Claude Code".to_owned()),
        })
    );
    // Nothing else of it changed, nor the case.
    let as_before = before
        .unwrap_or_default()
        .into_iter()
        .find(|finding| finding.id == "F1");
    assert_eq!(
        f1.cloned().map(|finding| af_api::contract::ReviewFinding {
            still_applies: None,
            ..finding
        }),
        as_before
    );
    assert_eq!(core.history().revision, revision);
    // The citation is the review's to save.
    assert!(core.history().review_modified);
    // Cited, F1 is still a prior finding to the later review's next pass.
    assert_eq!(g3_prior(&mut core, "s1"), ["F1", "F2"]);

    // Refused: F2 from the first pass, another node's, one unknown.
    let second = claim_pass_at(1);
    assert_eq!(
        cite_on_g3(&mut core, "s1", 0, "F2"),
        Err(("AF-REVIEW-039".to_owned(), vec!["F2".to_owned(), second]))
    );
    assert_eq!(
        cite_on_g3(&mut core, "s1", 0, "F9"),
        Err(("AF-REVIEW-009".to_owned(), vec!["F9".to_owned()]))
    );
    // A resolved finding is not cited: its problem, back, is filed again.
    assert!(matches!(
        core.resolve_finding("F2", None, Some("Ada"), Some("Reworded."), AT),
        af_api::contract::ReviewResult::Done { .. }
    ));
    assert_eq!(
        cite_on_g3(&mut core, "s1", 1, "F2"),
        Err(("AF-REVIEW-038".to_owned(), vec!["F2".to_owned()]))
    );
    // A finding on another node, from G3's packet.
    let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
    let goal_pass = &catalogue
        .review_profiles
        .iter()
        .find(|profile| profile.id == "claim_review")
        .unwrap_or_else(|| panic!("claim_review"))
        .review_passes[0];
    let other = packet_ref(&mut core, "G1");
    let Answer::Filed(on_g1) = answer(
        &mut core,
        Request::FileFinding(FileFinding {
            packet: other,
            pass: Some(goal_pass.id.clone()),
            guideline: goal_pass.guideline_ids[0].clone(),
            problem: "Elsewhere.".to_owned(),
            repair: None,
            reviewer: None,
            doubt: None,
        }),
    ) else {
        panic!("filed");
    };
    core.review_saved_by_agent();
    let g1 = on_g1.finding.unwrap_or_default();
    assert_eq!(
        cite_on_g3(&mut core, "s1", 0, &g1),
        Err((
            "AF-REVIEW-024".to_owned(),
            vec!["G1".to_owned(), "G3".to_owned()]
        ))
    );
}

/// Another agent's word that a finding still applies (MF18) is not a
/// person's judgement of it: the finding stays the review of the session
/// that filed it, left out of what that session reads (MF17).
#[test]
fn mf18_another_sessions_citation_leaves_a_finding_as_filed() {
    let mut core = opened();
    assert_eq!(file_on_g3(&mut core, "s1", 0, "Vague."), "F1");
    // s2 reads F1 as prior, and cites it.
    assert_eq!(g3_prior(&mut core, "s2"), ["F1"]);
    assert_eq!(
        cite_on_g3(&mut core, "s2", 0, "F1"),
        Ok(Some("F1".to_owned()))
    );
    // s1's review is still under way: F1 is still its own.
    assert_eq!(g3_prior(&mut core, "s1"), Vec::<String>::new());
}

/// A recovery copy keeps what an agent said still applies (MF18) as version
/// 8, and a build before it, which would drop it, sets it aside.
#[test]
fn mf18_a_recovery_copy_keeps_the_word() {
    let mut core = opened();
    assert_eq!(file_on_g3(&mut core, "s1", 0, "Vague."), "F1");
    core.review_saved_by_agent();
    assert_eq!(
        cite_on_g3(&mut core, "s1", 0, "F1"),
        Ok(Some("F1".to_owned()))
    );
    let copy = match core.recovery_copy("prechecks.sacm.xmi", AT + 1.0) {
        af_api::RecoveryCopy::Keep { copy, .. } => copy,
        other => panic!("{other:?}"),
    };
    let mut again = opened();
    assert!(!matches!(
        again.restore(copy.as_bytes()),
        EditResult::Refused { .. }
    ));
    let said = again.review().and_then(|review| {
        review
            .findings
            .into_iter()
            .find(|finding| finding.id == "F1")
            .and_then(|finding| finding.still_applies)
    });
    assert_eq!(
        said.and_then(|said| said.client).as_deref(),
        Some("Claude Code")
    );
}

/// The id of `claim_review`'s pass at `index`.
fn claim_pass_at(index: usize) -> String {
    let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
    catalogue
        .review_profiles
        .iter()
        .find(|profile| profile.id == "claim_review")
        .unwrap_or_else(|| panic!("claim_review"))
        .review_passes[index]
        .id
        .clone()
}

#[test]
fn a_pass_is_marked_from_its_packet_and_an_unknown_pass_refused() {
    let mut core = opened();
    let (pass, _) = claim_pass();
    let packet = packet_ref(&mut core, "G3");
    let mark = |pass: Option<String>| {
        Request::MarkNothingFound(MarkRequest {
            packet: packet.clone(),
            pass,
            reviewer: None,
            challenge: None,
        })
    };
    assert!(matches!(
        answer(&mut core, mark(Some(pass))),
        Answer::Filed(_)
    ));
    let Answer::Review(review) = answer(&mut core, Request::Review(ReviewRequest::default()))
    else {
        panic!("review");
    };
    assert_eq!(review.marks[0].client.as_deref(), Some("Claude Code"));
    let shown = core.review().unwrap_or_else(|| panic!("review"));
    assert_eq!(shown.marks[0].client.as_deref(), Some("Claude Code"));
    assert_eq!(
        refusal(&mut core, mark(Some("nonsense".to_owned()))).code,
        "AF-REVIEW-027"
    );
}

#[test]
fn an_element_says_the_acps_on_its_lines() {
    let path = format!(
        "{}/../../testdata/sacm/acps.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(core.open(&bytes), OpenResult::Opened { .. }),
        "setup"
    );
    let Answer::Element(element) = answer(
        &mut core,
        Request::Element(af_agent::ElementRequest {
            id: "G1".to_owned(),
        }),
    ) else {
        panic!("element");
    };
    let acp = element
        .acps
        .iter()
        .find(|acp| acp.claim == "ACP1")
        .unwrap_or_else(|| panic!("{:?}", element.acps));
    assert_eq!(acp.relationship, "I1");
    assert_eq!(acp.label, "ACP1");
}

/// #847 (AD1, AD2): an ACP's description (R17), a claim the view keeps out
/// of its nodes, is read with `element` as a node is: its text, the ACP it
/// shows, its kind `goal` as the view builds it, and the mark that it is a
/// description. Each `acps` entry says whether its claim is one. ACP1 of
/// `acps.sacm.xmi` is the description of I1, from G1; ACP4, of X1, is a
/// confidence claim drawn as a node.
#[test]
fn an_acps_description_is_read_with_element_and_marked() {
    let mut core = opened_sample("acps.sacm.xmi");
    let element = |core: &mut Core, id: &str| {
        let Answer::Element(element) = answer(
            core,
            Request::Element(af_agent::ElementRequest { id: id.to_owned() }),
        ) else {
            panic!("element");
        };
        element
    };
    let description = element(&mut core, "ACP1");
    assert!(description.node.description, "{:?}", description.node);
    assert_eq!(description.node.kind.as_deref(), Some("goal"));
    assert_eq!(description.node.identifier.as_deref(), Some("ACP1"));
    let text = description.statement.as_deref().unwrap_or_default();
    assert!(text.contains("HAZOP"), "{text}");
    assert_eq!(
        description
            .acp_of
            .iter()
            .map(|acp| (acp.relationship.as_str(), acp.description))
            .collect::<std::collections::BTreeSet<_>>(),
        [("I1", true)].into_iter().collect()
    );
    // No line reaches it, and it has no profile, so no finding or mark.
    assert!(description.above.is_empty() && description.below.is_empty());
    assert!(description.acps.is_empty());
    assert!(description.findings.is_empty() && description.marks.is_empty());

    // A confidence claim drawn as a node is no description.
    let drawn = element(&mut core, "ACP4");
    assert!(!drawn.node.description, "{:?}", drawn.node);
    assert!(drawn.acp_of.iter().all(|acp| !acp.description));
    let json = Answer::Element(drawn).to_value();
    assert!(
        json["node"].get("description").is_none(),
        "{}",
        json["node"]
    );
    assert!(json["acp_of"][0].get("description").is_none(), "{json}");

    // The lines' ends say which of their ACPs' claims is a description.
    let goal = element(&mut core, "G1");
    let marked = |claim: &str| {
        goal.acps
            .iter()
            .find(|acp| acp.claim == claim)
            .unwrap_or_else(|| panic!("{claim}: {:?}", goal.acps))
            .description
    };
    assert!(marked("ACP1"));
    assert!(!marked("ACP4"));
    let json = Answer::Element(goal.clone()).to_value();
    let entries = json["acps"].as_array().cloned().unwrap_or_default();
    assert!(
        entries
            .iter()
            .any(|acp| acp["claim"] == "ACP1" && acp["description"] == true),
        "{entries:?}"
    );
}

/// A finding a review holds on a claim from when it was drawn as a goal,
/// read back once the claim is a description, is still that claim's
/// (V14): stale, its role a justification's now.
#[test]
fn a_description_keeps_the_finding_filed_when_it_was_drawn_as_a_node() {
    let sample = std::fs::read_to_string(format!(
        "{}/../../testdata/sacm/acps.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap_or_else(|error| panic!("setup: {error}"));
    // ACP1 without its tag: a confidence claim drawn as a node.
    let tag = r#"<taggedValue xmi:id="tv_ACP1_acp"><key><value content="assuranceForge.gsn.acp" /></key><content><value content="description" /></content></taggedValue>"#;
    assert!(sample.contains(tag), "setup");
    let drawn = sample.replace(tag, "");
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(matches!(
        core.open(drawn.as_bytes()),
        OpenResult::Opened { .. }
    ));
    let (_, guidelines) = claim_pass();
    assert!(matches!(
        core.file_finding("ACP1", &guidelines[..1], "Vague.", None, None, AT),
        af_api::contract::ReviewResult::Done { .. }
    ));
    let af_api::contract::ReviewWrite::Written { json, .. } =
        core.write_review("acps.sacm.xmi", AT)
    else {
        panic!("not written");
    };

    let mut core = opened_sample("acps.sacm.xmi");
    let opened = core.open_review(json.as_bytes(), AT);
    assert!(
        matches!(opened, af_api::contract::ReviewOpened::Opened { .. }),
        "{opened:?}"
    );
    let Answer::Element(element) = answer(
        &mut core,
        Request::Element(af_agent::ElementRequest {
            id: "ACP1".to_owned(),
        }),
    ) else {
        panic!("element");
    };
    assert!(element.node.description);
    // Its role changed with the claim's (V14): the finding is still its own.
    assert_eq!(element.findings.len(), 1, "{:?}", element.findings);
    let Answer::Review(review) = answer(&mut core, Request::Review(ReviewRequest::default()))
    else {
        panic!("review");
    };
    let id = review
        .findings
        .iter()
        .find(|finding| finding.node.id == "ACP1")
        .map(|finding| finding.id.clone())
        .unwrap_or_else(|| panic!("{:?}", review.findings));
    // Stale by its role, and cited from a claim's profile: confirming it, or
    // citing another guideline a justification's profile does not have, is
    // refused by that guideline; one it has is taken.
    let refused = |result: af_api::contract::ReviewResult| match result {
        af_api::contract::ReviewResult::Refused { code, arguments } => (code, arguments),
        other => panic!("{other:?}"),
    };
    let (code, arguments) = {
        let shown = shown::shown(&core, &id).unwrap_or_else(|| panic!("no {id}"));
        refused(core.confirm_finding(&id, &shown))
    };
    assert_eq!(code, "AF-REVIEW-005");
    assert_eq!(
        arguments.last().map(String::as_str),
        Some("justification_review")
    );
    let edited = core.edit_finding(
        &id,
        None,
        &["AR.9".to_owned()],
        "Of another line.",
        None,
        AT,
    );
    assert!(
        matches!(edited, af_api::contract::ReviewResult::Done { .. }),
        "{edited:?}"
    );
}

/// D4 of the SCCG 0.12 plan: a description is reviewed as a node is, as a
/// justification of SCCG's type `GSN Confidence Argument`. Its packet names
/// the line it is about and reads that line's scope; it takes findings
/// and a review request, from an agent and from the interface.
#[test]
fn an_acps_description_is_reviewed_as_a_justification() {
    let mut core = opened_sample("acps.sacm.xmi");
    let asked = Request::ReviewPacket(PacketRequest {
        node: "ACP1".to_owned(),
        intent: None,
        pass: None,
        passes_only: None,
    });
    let Answer::Packet(read) = answer(&mut core, asked) else {
        panic!("not a packet");
    };
    let packet = &read.packet;
    assert_eq!(packet["profile"]["id"], "justification_review");
    assert_eq!(packet["element"]["element_role"], "justification");
    assert_eq!(packet["element"]["element_type"], "GSN Confidence Argument");
    let data = |id: &str| {
        packet["data_packages"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|package| package["id"] == id)
            .cloned()
            .unwrap_or_else(|| panic!("no {id}"))
    };
    let selected = data("SELECTED_JUSTIFICATION");
    assert_eq!(selected["data"]["element_type"], "GSN Confidence Argument");
    assert!(
        selected["data"]["text"]
            .as_str()
            .is_some_and(|text| text.contains("HAZOP")),
        "{selected}"
    );
    let points = &data("CONFIDENCE_OF")["data"]["assurance_claim_points"];
    assert_eq!(points.as_array().map(Vec::len), Some(1), "{points}");
    assert_eq!(points[0]["relationship"], "I1");
    assert_eq!(data("PARENT")["state"], "empty");

    // An agent files on it as on a node.
    let file = Request::FileFinding(FileFinding {
        packet: read.packet_ref.clone(),
        pass: None,
        guideline: "SU.3".to_owned(),
        problem: "It rests on opinion.".to_owned(),
        repair: None,
        reviewer: None,
        doubt: None,
    });
    assert!(matches!(answer(&mut core, file), Answer::Filed(_)));
    let findings = core
        .review()
        .map(|review| review.findings)
        .unwrap_or_default();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].node.id, "ACP1");
    assert_eq!(findings[0].node.identifier.as_deref(), Some("ACP1"));
    // Not said to be a goal: the diagram draws it as none.
    assert_eq!(findings[0].node.kind, None);
    assert_eq!(findings[0].profile.as_deref(), Some("justification_review"));

    // The interface's own paths take it alike.
    let done = |result: af_api::contract::ReviewResult| {
        assert!(
            matches!(result, af_api::contract::ReviewResult::Done { .. }),
            "{result:?}"
        );
    };
    done(core.file_finding(
        "ACP1",
        &["AR.9".to_owned()],
        "Of another line.",
        None,
        None,
        AT,
    ));
    done(core.ask_review(
        af_api::contract::ReviewScope::Element,
        vec!["ACP1".to_owned()],
        None,
        AT,
    ));

    // A challenge of it is not recorded in the case as a counter goal, which
    // stands on a node: refused, and the finding left as it was.
    let filed = core.file_challenge(
        "ACP1",
        &["SU.1".to_owned()],
        "The study may have missed a hazard.",
        None,
        af_api::contract::Doubt::Rebutting,
        None,
        AT,
    );
    done(filed);
    let doubt = core
        .review()
        .and_then(|review| review.findings.last().map(|finding| finding.id.clone()))
        .unwrap_or_default();
    let revision = core.revision();
    let recorded = core.record_challenge(&doubt, None, None, None, AT, revision);
    assert!(
        matches!(recorded, af_api::contract::RecordResult::Refused { .. }),
        "{recorded:?}"
    );
    assert_eq!(core.revision(), revision);

    // The outline has no row for it (R17), and says so; nor for an id the
    // case does not have.
    let said = |refusal: Refusal| (refusal.code, refusal.arguments);
    let tree = |from: &str| {
        Request::ArgumentTree(TreeRequest {
            from: Some(from.to_owned()),
            ..TreeRequest::default()
        })
    };
    assert_eq!(
        said(refusal(&mut core, tree("ACP1"))),
        (
            "AF-REVIEW-040".to_owned(),
            vec!["ACP1".to_owned(), "I1".to_owned()]
        )
    );
    assert_eq!(
        said(refusal(&mut core, tree("nothing"))),
        ("AF-REVIEW-001".to_owned(), vec!["nothing".to_owned()])
    );
}

/// #847 (AD2): clicking an ACP selects its description, so "review the
/// selection" can name one, and a request held by the shell may too: each
/// is marked, with no profile, though the view builds it as a goal's node.
#[test]
fn a_review_request_marks_a_description_selected_or_requested() {
    let mut core = opened_sample("acps.sacm.xmi");
    let asked = af_agent::AskedReview {
        id: "R1".to_owned(),
        scope: af_agent::scopes::ELEMENT.to_owned(),
        nodes: vec!["ACP1".to_owned(), "G1".to_owned()],
        at: 1_764_000_000_000,
    };
    let Answer::ReviewRequested(read) =
        answer(&mut core, review_request(Some(asked), Some("ACP1")))
    else {
        panic!("not a review request's answer");
    };
    let selected = read.selected.unwrap_or_else(|| panic!("no selection"));
    assert!(selected.description, "{selected:?}");
    assert_eq!(selected.kind.as_deref(), Some("goal"));
    let request = read.request.unwrap_or_else(|| panic!("no request"));
    let nodes: Vec<(&str, Option<&str>, Option<&str>, bool)> = request
        .nodes
        .iter()
        .map(|node| {
            (
                node.id.as_str(),
                node.kind.as_deref(),
                node.profile.as_deref(),
                node.description,
            )
        })
        .collect();
    assert_eq!(
        nodes,
        [
            ("ACP1", Some("goal"), Some("justification_review"), true),
            ("G1", Some("goal"), Some("claim_review"), false),
        ]
    );
}

/// #805: a confidence claim's `element` and packet name the relationship it
/// is the ACP of (GSN v3 §1:5; E11, V33), with its kind and the ends of its
/// line. ACP2 of `assurance-forge-example.sacm.xmi`, in its own module
/// FmeaConfidence, is the `metaClaim` of E1, from Sn1 to G2: drawn as the
/// `SupportedBy` line from G2 to Sn1.
#[test]
fn a_confidence_claim_names_the_relationship_it_is_the_acp_of() {
    let mut core = opened_sample("assurance-forge-example.sacm.xmi");
    let element = |core: &mut Core, id: &str| {
        let Answer::Element(element) = answer(
            core,
            Request::Element(af_agent::ElementRequest { id: id.to_owned() }),
        ) else {
            panic!("element");
        };
        element
    };
    let claim = element(&mut core, "ACP2");
    assert_eq!(claim.acp_of.len(), 1, "{:?}", claim.acp_of);
    let acp = &claim.acp_of[0];
    assert_eq!(
        (
            acp.relationship.as_str(),
            acp.kind.as_str(),
            acp.from.as_str(),
            acp.to.as_str(),
            acp.claim.as_str(),
        ),
        ("E1", "supportedBy", "G2", "Sn1", "ACP2")
    );
    // The goal's own ACP list is as it was, with the kind now.
    let goal = element(&mut core, "G2");
    assert!(goal.acp_of.is_empty(), "{:?}", goal.acp_of);
    assert!(
        goal.acps
            .iter()
            .any(|acp| acp.relationship == "E1" && acp.kind == "supportedBy"),
        "{:?}",
        goal.acps
    );
    let Answer::Element(json) = answer(
        &mut core,
        Request::Element(af_agent::ElementRequest {
            id: "G2".to_owned(),
        }),
    ) else {
        panic!("element");
    };
    assert!(
        Answer::Element(json).to_value().get("acp_of").is_none(),
        "absent for a node no ACP shows"
    );

    let packet = |core: &mut Core, node: &str| {
        let Answer::Packet(packet) = answer(
            core,
            Request::ReviewPacket(PacketRequest {
                node: node.to_owned(),
                intent: None,
                pass: None,
                passes_only: None,
            }),
        ) else {
            panic!("packet");
        };
        packet.packet
    };
    let of_claim = packet(&mut core, "ACP2");
    let acps = of_claim["element"]["acp_of"]
        .as_array()
        .unwrap_or_else(|| panic!("{}", of_claim["element"]));
    assert_eq!(acps.len(), 1, "{acps:?}");
    assert_eq!(acps[0]["relationship"], "E1");
    assert_eq!(acps[0]["relationship_type"], "SupportedBy");
    assert_eq!(acps[0]["from"]["element_id"], "G2");
    assert_eq!(acps[0]["from"]["element_type"], "GSN Goal");
    assert_eq!(acps[0]["to"]["element_id"], "Sn1");
    assert_eq!(acps[0]["to"]["element_type"], "GSN Solution");
    let sn1 = acps[0]["to"]["text"].as_str().unwrap_or_default();
    assert!(sn1.contains("FMEA"), "{sn1}");
    // Not its parent: SCCG's PARENT is an element, and GSN v3 gives the
    // claim no line to the relationship (V33).
    let parent = of_claim["data_packages"]
        .as_array()
        .and_then(|packages| packages.iter().find(|each| each["id"] == "PARENT"))
        .unwrap_or_else(|| panic!("PARENT"));
    assert_eq!(parent["state"], "empty", "{parent}");
    let of_goal = packet(&mut core, "G2");
    assert!(
        of_goal["element"].get("acp_of").is_none(),
        "{}",
        of_goal["element"]
    );

    // The ends of the line are the packet's elements (V28, V29): a finding
    // an earlier review filed on Sn1 is among ACP2's prior findings.
    let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
    let evidence = catalogue
        .review_profiles
        .iter()
        .find(|profile| profile.id == "evidence_review")
        .unwrap_or_else(|| panic!("evidence_review"));
    let sn1 = packet_ref(&mut core, "Sn1");
    let filed = answer(
        &mut core,
        Request::FileFinding(FileFinding {
            packet: sn1,
            pass: None,
            guideline: evidence.guideline_ids[0].clone(),
            problem: "A problem.".to_owned(),
            repair: None,
            reviewer: None,
            doubt: None,
        }),
    );
    let Answer::Filed(af_agent::Filed {
        finding: Some(finding),
        ..
    }) = filed
    else {
        panic!("{filed:?}");
    };
    let Ok(Answer::Packet(later)) = core.answer(
        Request::ReviewPacket(PacketRequest {
            node: "ACP2".to_owned(),
            intent: None,
            pass: None,
            passes_only: None,
        }),
        AgentContext {
            session: "s2",
            ..context()
        },
    ) else {
        panic!("packet");
    };
    assert_eq!(prior_of(&later), [finding]);

    // A confidence argument made in the editor (W34) is a goal of its own
    // module, and names its ACP as ACP2 does.
    let revision = core.revision();
    let EditResult::Applied {
        element: Some(goal),
        ..
    } = core.add_acp(
        "E2",
        "G2",
        "Sn2",
        af_api::contract::AcpKind::Argument,
        "Confidence",
        revision,
    )
    else {
        panic!("not added");
    };
    let made = element(&mut core, &goal);
    assert_eq!(made.acp_of.len(), 1, "{:?}", made.acp_of);
    assert_eq!(
        (
            made.acp_of[0].relationship.as_str(),
            made.acp_of[0].to.as_str()
        ),
        ("E2", "Sn2")
    );
    let of_made = packet(&mut core, &goal);
    assert_eq!(of_made["element"]["acp_of"][0]["relationship"], "E2");
    assert_eq!(of_made["element"]["acp_of"][0]["to"]["element_id"], "Sn2");
}

/// The size of an answer, as af-mcp sends it.
fn size(answer: Answer) -> usize {
    answer.to_value().to_string().len()
}

/// #807: a packet for one pass holds only that pass, with its instruction,
/// and only its guidelines; its reference is the whole packet's, so a
/// finding filed from it is checked as before. `passes_only` gives the
/// passes without the guidelines, and a pass the profile does not have is
/// refused.
#[test]
fn a_packet_for_one_pass_holds_only_its_guidelines_with_the_same_reference() {
    let mut core = opened();
    let asked = |pass: Option<&str>, passes_only: Option<bool>| {
        Request::ReviewPacket(PacketRequest {
            node: "G3".to_owned(),
            intent: None,
            pass: pass.map(str::to_owned),
            passes_only,
        })
    };
    let Answer::Packet(whole) = answer(&mut core, asked(None, None)) else {
        panic!("packet");
    };
    let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
    let profile = catalogue
        .review_profiles
        .iter()
        .find(|profile| profile.id == "claim_review")
        .unwrap_or_else(|| panic!("claim_review"));
    assert_eq!(profile.review_passes.len(), 4, "setup: a four-pass goal");
    let ids = |packet: &serde_json::Value| -> Vec<String> {
        packet["guidelines"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|guideline| guideline["id"].as_str().map(str::to_owned))
            .collect()
    };
    let whole_size = size(Answer::Packet(whole.clone()));
    eprintln!("#807 G3 of prechecks.sacm.xmi: whole packet {whole_size} bytes");
    let mut sizes = 0;
    let mut prechecks_kept = 0;
    let related_len =
        |packet: &serde_json::Value| packet["prechecks"].as_array().map_or(0, Vec::len);
    for pass in &profile.review_passes {
        let Answer::Packet(one) = answer(&mut core, asked(Some(&pass.id), None)) else {
            panic!("packet");
        };
        assert_eq!(one.packet_ref, whole.packet_ref, "{}", pass.id);
        let passes = one.packet["passes"].as_array().cloned().unwrap_or_default();
        assert_eq!(passes.len(), 1, "{}", pass.id);
        assert_eq!(passes[0]["id"], pass.id.as_str());
        assert!(passes[0]["instruction"].is_string(), "{}", pass.id);
        // Its guidelines, in the profile's order, and no other pass's.
        let kept: Vec<String> = profile
            .guideline_ids
            .iter()
            .filter(|id| pass.guideline_ids.contains(id))
            .cloned()
            .collect();
        assert_eq!(ids(&one.packet), kept, "{}", pass.id);
        for part in ["element", "profile", "data_packages"] {
            assert_eq!(one.packet[part], whole.packet[part], "{} {part}", pass.id);
        }
        // Only the pre-checks that point to a guideline of the pass: one of
        // another pass's could not be cited from it (AF-REVIEW-025).
        let related: Vec<serde_json::Value> = whole.packet["prechecks"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|precheck| {
                precheck["related_guideline_ids"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .any(|id| {
                        id.as_str()
                            .is_some_and(|id| pass.guideline_ids.iter().any(|own| own == id))
                    })
            })
            .cloned()
            .collect();
        assert_eq!(
            one.packet["prechecks"],
            serde_json::Value::Array(related),
            "{}",
            pass.id
        );
        prechecks_kept += related_len(&one.packet);
        let one_size = size(Answer::Packet(one));
        eprintln!("#807   pass {}: {one_size} bytes", pass.id);
        // SCCG 0.21.0's sufficiency pass holds 11 of the 36 guidelines, and
        // every pass all the data.
        assert!(one_size * 3 < whole_size * 2, "{} {one_size}", pass.id);
        sizes += one_size;
    }
    // Each pass drops the pre-checks of the others.
    assert!(
        prechecks_kept < profile.review_passes.len() * related_len(&whole.packet),
        "{prechecks_kept}"
    );
    // A finding filed from a pass's packet cites the same reference.
    let (pass, guidelines) = claim_pass();
    let filed = answer(
        &mut core,
        Request::FileFinding(FileFinding {
            packet: whole.packet_ref.clone(),
            pass: Some(pass),
            guideline: guidelines[0].clone(),
            problem: "A problem.".to_owned(),
            repair: None,
            reviewer: None,
            doubt: None,
        }),
    );
    assert!(matches!(filed, Answer::Filed(_)), "{filed:?}");

    let Answer::Packet(passes) = answer(&mut core, asked(None, Some(true))) else {
        panic!("packet");
    };
    let mut kept: Vec<&String> = passes
        .packet
        .as_object()
        .map(|fields| fields.keys().collect())
        .unwrap_or_default();
    kept.sort();
    assert_eq!(
        kept,
        [
            "element",
            "passes",
            "profile",
            "review_pass_merge",
            "review_result",
            "sccg_version",
            "schema_version"
        ]
    );
    assert!(passes.packet["profile"].get("data_rationale").is_none());
    // #1788: a claim's packet says why it sends only what a reviewer must
    // know to use it, in SCCG's words.
    let said = |list: &[af_sccg::catalogue::Rationale], ids: &[&str]| {
        let named = |id: &str| ids.contains(&id);
        let found: Vec<_> = list.iter().filter(|each| named(&each.id)).collect();
        assert_eq!(found.len(), ids.len(), "setup: {ids:?}");
        serde_json::json!(found)
    };
    let rationale = &profile.data_rationale;
    assert_eq!(
        whole.packet["profile"]["data_rationale"],
        serde_json::json!({
            "required": said(&rationale.required, &["PARENT", "EVIDENCE_PATH"]),
            "optional": said(&rationale.optional, &["CHALLENGES", "SIBLING_CLAIMS"]),
        })
    );
    assert_eq!(passes.packet["passes"], whole.packet["passes"]);
    assert_eq!(
        passes.packet["review_result"],
        whole.packet["review_result"]
    );
    let passes_size = size(Answer::Packet(passes));
    eprintln!(
        "#807   passes_only: {passes_size} bytes; four passes and passes_only: {} bytes, was {} (five whole packets)",
        sizes + passes_size,
        5 * whole_size
    );
    assert!(passes_size * 5 < whole_size, "{passes_size}");

    let unknown = refusal(&mut core, asked(Some("nonsense"), None));
    assert_eq!(unknown.code, "AF-REVIEW-027");
    assert_eq!(unknown.arguments, ["nonsense", "claim_review"]);
    // A profile without passes has none to name.
    let evidence = refusal(
        &mut core,
        Request::ReviewPacket(PacketRequest {
            node: "Sn1".to_owned(),
            intent: None,
            pass: Some(profile.review_passes[0].id.clone()),
            passes_only: None,
        }),
    );
    assert_eq!(evidence.code, "AF-REVIEW-027");
}

// ===== Found trying af-mcp with Claude Code (MF14 to MF16) =====

/// Every sample case, opened, with its file name.
fn samples() -> Vec<(String, Core)> {
    let folder = format!("{}/../../testdata/sacm", env!("CARGO_MANIFEST_DIR"));
    let mut names: Vec<String> = std::fs::read_dir(&folder)
        .unwrap_or_else(|error| panic!("setup: {folder}: {error}"))
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".sacm.xmi"))
        .collect();
    names.sort();
    assert!(names.len() > 10, "setup: {names:?}");
    names
        .into_iter()
        .filter_map(|name| {
            let bytes = std::fs::read(format!("{folder}/{name}")).ok()?;
            let mut core = Core::without_fonts(Style::default(), "en");
            matches!(core.open(&bytes), OpenResult::Opened { .. }).then_some((name, core))
        })
        .collect()
}

/// The most an answer that an agent cannot page may be. A packet's evidence
/// path is the case's and grows with it (11 KB for the top goal of the
/// largest sample), so a case of a user's may hold a larger one: it is
/// refused whole and read a pass at a time.
const AN_ANSWER: usize = af_agent::PACKET_BYTES_MAX;

/// #1788: a whole packet too large for an answer is refused with its passes,
/// and each of those answers, with the reference to file from. A profile
/// without passes has nothing smaller to ask for, so its packet is sent.
#[test]
fn a_packet_too_large_is_refused_whole_and_read_a_pass_at_a_time() {
    let mut core = opened();
    let asked = |node: &str, pass: Option<&str>, passes_only: Option<bool>| {
        Request::ReviewPacket(PacketRequest {
            node: node.to_owned(),
            intent: Some("Look at the evidence. ".repeat(3_000)),
            pass: pass.map(str::to_owned),
            passes_only,
        })
    };
    let refused = refusal(&mut core, asked("G3", None, None));
    assert_eq!(refused.code, "AF-MCP-052");
    let (size, passes) = refused.arguments.split_first().expect("arguments");
    assert!(size.parse::<usize>().expect("a size") > AN_ANSWER);
    let Answer::Packet(alone) = answer(&mut core, asked("G3", None, Some(true))) else {
        panic!("the passes alone");
    };
    // They hold nothing to review on, so nothing is filed from them.
    assert_eq!(alone.packet_ref, "");
    assert!(serde_json::to_value(&alone).is_ok_and(|sent| sent.get("packet_ref").is_none()));
    let named: Vec<&str> = alone.packet["passes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|pass| pass["id"].as_str())
        .collect();
    assert_eq!(passes, named);
    assert_eq!(passes.len(), 4);
    let mut references = Vec::new();
    for pass in passes {
        let Answer::Packet(one) = answer(&mut core, asked("G3", Some(pass), None)) else {
            panic!("{pass}");
        };
        assert!(one.packet["data_packages"].is_array(), "{pass}");
        references.push(one.packet_ref);
    }
    assert!(!references[0].is_empty());
    assert!(references.iter().all(|each| *each == references[0]));
    let Answer::Packet(evidence) = answer(&mut core, asked("Sn1", None, None)) else {
        panic!("a profile without passes");
    };
    assert!(size_of_packet(evidence) > AN_ANSWER);
}

fn size_of_packet(packet: af_agent::Packet) -> usize {
    Answer::Packet(packet).to_value().to_string().len()
}

#[test]
fn every_packet_of_every_sample_fits_an_agents_answer() {
    let mut largest = (0, String::new());
    let mut packets = 0;
    for (name, mut core) in samples() {
        let nodes: Vec<String> = core
            .outline()
            .map(|outline| {
                outline
                    .rows
                    .into_iter()
                    .filter(|row| !row.reference)
                    .map(|row| row.id)
                    .collect()
            })
            .unwrap_or_default();
        for node in nodes {
            let asked = Request::ReviewPacket(PacketRequest {
                node: node.clone(),
                intent: None,
                pass: None,
                passes_only: None,
            });
            let Ok(Answer::Packet(packet)) = core.answer(asked, context()) else {
                continue;
            };
            packets += 1;
            for guideline in packet.packet["guidelines"].as_array().into_iter().flatten() {
                let fields: Vec<&String> = guideline
                    .as_object()
                    .map(|fields| fields.keys().collect())
                    .unwrap_or_default();
                assert!(
                    fields
                        .iter()
                        .all(|field| af_agent::PACKET_GUIDELINE_FIELDS.contains(&field.as_str())),
                    "{name} {node}: {fields:?}"
                );
                assert!(guideline["short_rule"].is_string(), "{name} {node}");
            }
            assert_eq!(
                packet.guideline_fields,
                af_agent::PACKET_GUIDELINE_FIELDS.to_vec()
            );
            let size = Answer::Packet(packet).to_value().to_string().len();
            if size > largest.0 {
                largest = (size, format!("{name} {node}"));
            }
        }
    }
    assert!(packets > 50, "{packets}");
    assert!(largest.0 < AN_ANSWER, "{largest:?}");
}

/// What SCCG says of a guideline reaches the agent as published: each field a
/// packet gives is the catalogue's, and SCCG 0.21.0's word that a missing
/// strategy alone is no finding is in the structure pass of a goal supported
/// directly by a goal (prechecks.sacm.xmi's G2).
#[test]
fn a_packet_gives_the_guidelines_as_the_catalogue_words_them() {
    let (_, mut core) = samples()
        .into_iter()
        .find(|(name, _)| name.contains("prechecks"))
        .expect("the prechecks sample");
    let asked = Request::ReviewPacket(PacketRequest {
        node: "G2".to_owned(),
        intent: None,
        pass: Some("structure".to_owned()),
        passes_only: None,
    });
    let Answer::Packet(packet) = answer(&mut core, asked) else {
        panic!("packet");
    };
    let given = packet.packet["guidelines"].as_array().expect("guidelines");
    let ids: Vec<String> = given
        .iter()
        .map(|one| one["id"].as_str().expect("id").to_owned())
        .collect();
    for id in ["AR.2", "EV.1"] {
        assert!(ids.iter().any(|one| one == id), "{ids:?}");
    }
    let published: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../external/safety-case-core-guidelines/dist/sccg.full.json"
        ))
        .expect("the catalogue"),
    )
    .expect("json");
    let published = published["guidelines"].as_array().expect("guidelines");
    for one in given {
        let whole = published
            .iter()
            .find(|each| each["id"] == one["id"])
            .expect("published");
        for field in af_agent::PACKET_GUIDELINE_FIELDS {
            // A guideline told apart from none has no such field.
            assert_eq!(one.get(field), whole.get(field), "{} {field}", one["id"]);
        }
    }
    let ar2 = given.iter().find(|one| one["id"] == "AR.2").expect("AR.2");
    assert!(
        ar2["review_prompts"][0]
            .as_str()
            .is_some_and(|prompt| prompt.contains("A missing strategy alone is not a finding.")),
        "{ar2}"
    );
}

#[test]
fn guidelines_are_whole_only_by_id_and_given_before_a_case() {
    // Of the catalogue, not a case: answered with nothing open.
    let mut core = Core::without_fonts(Style::default(), "en");
    let Answer::Guidelines(all) =
        answer(&mut core, Request::Guidelines(GuidelinesRequest::default()))
    else {
        panic!("guidelines");
    };
    assert!(!all.whole);
    assert!(all.guidelines.len() > 30);
    assert!(
        all.guidelines
            .iter()
            .all(|guideline| guideline.get("rationale").is_none()
                && guideline["review_prompts"].is_array())
    );
    assert!(
        Answer::Guidelines(all).to_value().to_string().len() < AN_ANSWER,
        "the whole catalogue, short"
    );
    // By id, whole.
    let Answer::Guidelines(by_id) = answer(
        &mut core,
        Request::Guidelines(GuidelinesRequest {
            ids: Some(vec!["CL.1".to_owned()]),
            ..GuidelinesRequest::default()
        }),
    ) else {
        panic!("guidelines");
    };
    assert!(by_id.whole);
    assert!(by_id.guideline_fields.is_empty());
    assert!(by_id.guidelines[0]["rationale"].is_string());
    // More than ten whole is refused, never cut down.
    let ids: Vec<String> = (1..=11).map(|n| format!("SU.{n}")).collect();
    let over = refusal(
        &mut core,
        Request::Guidelines(GuidelinesRequest {
            ids: Some(ids),
            ..GuidelinesRequest::default()
        }),
    );
    assert_eq!(over.code, "AF-MCP-011");
    assert_eq!(over.arguments, vec!["ids", "11"]);
    // An id given again is the same guideline, not one more.
    let Answer::Guidelines(again) = answer(
        &mut core,
        Request::Guidelines(GuidelinesRequest {
            ids: Some(vec!["CL.1".to_owned(); 11]),
            ..GuidelinesRequest::default()
        }),
    ) else {
        panic!("guidelines");
    };
    assert_eq!(again.guidelines.len(), 1);
}

#[test]
fn the_tree_gives_each_nodes_statement_beside_its_name() {
    let path = format!(
        "{}/../../testdata/sacm/sacm_example_core_argument.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(matches!(core.open(&bytes), OpenResult::Opened { .. }));
    let Answer::Tree(tree) = answer(&mut core, Request::ArgumentTree(TreeRequest::default()))
    else {
        panic!("tree");
    };
    let top = &tree.rows[0];
    assert_eq!(top.text.as_deref(), Some("TopClaim"));
    assert_eq!(
        top.statement.as_deref(),
        Some("The braking function is acceptably safe in the defined operational context.")
    );
    // A node whose name is its identifier shows its statement as its text,
    // and it is not given twice.
    let mut core = opened();
    let Answer::Tree(tree) = answer(&mut core, Request::ArgumentTree(TreeRequest::default()))
    else {
        panic!("tree");
    };
    let shown = tree
        .rows
        .iter()
        .find(|row| row.statement.is_none() && row.text.is_some())
        .unwrap_or_else(|| panic!("{:?}", tree.rows));
    assert_ne!(shown.text.as_deref(), shown.node.identifier.as_deref());
}

#[test]
fn every_problem_of_every_sample_has_a_meaning() {
    let mut codes = std::collections::BTreeSet::new();
    for (name, mut core) in samples() {
        let asked = Request::Problems(ProblemsRequest {
            limit: Some(af_agent::MAX_LIMIT),
            ..ProblemsRequest::default()
        });
        let mut next = Some(asked);
        while let Some(asked) = next.take() {
            let Answer::Problems(page) = answer(&mut core, asked) else {
                panic!("{name}: problems");
            };
            for problem in &page.rows {
                assert!(problem.meaning.is_none(), "the core words nothing");
                codes.insert((problem.code.clone(), name.clone()));
            }
            next = page.next.map(|cursor| {
                Request::Problems(ProblemsRequest {
                    limit: Some(af_agent::MAX_LIMIT),
                    cursor: Some(cursor),
                    ..ProblemsRequest::default()
                })
            });
        }
    }
    assert!(codes.len() > 10, "{codes:?}");
    let unworded: Vec<&(String, String)> = codes
        .iter()
        .filter(|(code, _)| af_agent::meaning(code).is_none())
        .collect();
    assert!(unworded.is_empty(), "{unworded:?}");
}

#[test]
fn k4_an_agent_sees_support_between_modules_with_its_meaning() {
    let mut core = opened_sample("cross-module-checks.sacm.xmi");
    let Answer::Problems(errors) = answer(
        &mut core,
        Request::Problems(ProblemsRequest {
            severity: Some(vec!["error".to_owned()]),
            ..ProblemsRequest::default()
        }),
    ) else {
        panic!("problems");
    };
    let codes: Vec<&str> = errors.rows.iter().map(|row| row.code.as_str()).collect();
    assert!(codes.contains(&"AF-GSN-025"), "{codes:?}");
    assert!(codes.contains(&"AF-GSN-026"), "{codes:?}");
    let contract = errors
        .rows
        .iter()
        .find(|row| row.code == "AF-GSN-026")
        .expect("found");
    assert!(
        contract
            .arguments
            .iter()
            .any(|argument| argument.name == "contract" && argument.value == "SteeringContract"),
        "{contract:?}"
    );
    // af-mcp adds each code's meaning (MF15).
    let mut sent = serde_json::to_value(&errors).expect("serialized");
    af_agent::explain(&mut sent);
    for row in sent["rows"].as_array().expect("rows") {
        if row["code"] == "AF-GSN-025" || row["code"] == "AF-GSN-026" {
            assert!(
                row["meaning"]
                    .as_str()
                    .is_some_and(|meaning| meaning.contains("1:4.")),
                "{row}"
            );
        }
    }
}

fn overview(core: &mut Core) -> af_agent::Overview {
    let Answer::Overview(overview) = answer(core, Request::CaseOverview) else {
        panic!("overview");
    };
    overview
}

#[test]
fn k5_case_overview_lists_modules_contracts_and_their_relationships() {
    let mut core = opened_sample("architecture.sacm.xmi");
    let overview = overview(&mut core);
    let whole = &overview.architecture[0];
    assert!(whole.module.is_none(), "the whole case's first");
    let ids = |names: &[af_agent::Names]| -> Vec<String> {
        names.iter().map(|names| names.id.clone()).collect()
    };
    assert_eq!(
        ids(&whole.modules),
        [
            "pkg_vehicle",
            "pkg_steering",
            "pkg_environment",
            "pkg_platform",
            "pkg_braking",
            "pkg_confidence"
        ]
    );
    assert_eq!(ids(&whole.contracts), ["contract_braking"]);
    let relationship = |from: &str, to: &str| {
        whole
            .relationships
            .iter()
            .find(|link| {
                (link.from == from && link.to == to) || (link.from == to && link.to == from)
            })
            .unwrap_or_else(|| panic!("{from} {to}: {:?}", whole.relationships))
    };
    // Support through an away goal citing directly: no interface.
    let steering = relationship("pkg_vehicle", "pkg_steering");
    assert_eq!(
        (steering.kind.as_str(), steering.back.as_deref()),
        ("supportedBy", None)
    );
    assert!(steering.interfaces.is_empty());
    // Context through the environment's interface, and support back.
    let environment = relationship("pkg_vehicle", "pkg_environment");
    assert_eq!(environment.from, "pkg_vehicle");
    assert_eq!(
        (environment.kind.as_str(), environment.back.as_deref()),
        ("inContextOf", Some("supportedBy"))
    );
    assert!(
        environment
            .interfaces
            .contains(&"api_environment".to_owned())
    );
    // Through the contract: the vehicle to it, it to the braking module.
    relationship("pkg_vehicle", "contract_braking");
    relationship("contract_braking", "pkg_braking");
    // The module of modules has its own view.
    let platform = overview
        .architecture
        .iter()
        .find(|shown| {
            shown
                .module
                .as_ref()
                .is_some_and(|module| module.id == "pkg_platform")
        })
        .expect("the platform's view");
    assert_eq!(ids(&platform.modules), ["pkg_sensors", "pkg_compute"]);
    assert_eq!(platform.relationships.len(), 1);
    // And the contract's table.
    assert_eq!(overview.contracts.len(), 1);
    assert_eq!(overview.contracts[0].contract.name, "BrakingContract");
}

#[test]
fn k5_case_overview_gives_each_contract_module_as_its_table() {
    let mut core = opened_sample("contract-table.sacm.xmi");
    let overview = overview(&mut core);
    assert_eq!(overview.contracts.len(), 1);
    let table = &overview.contracts[0];
    assert_eq!(table.contract.id, "contract_vehicle");
    let participants: Vec<(&str, Option<&str>)> = table
        .participants
        .iter()
        .map(|participant| {
            (
                participant.interface.name.as_str(),
                participant
                    .module
                    .as_ref()
                    .map(|module| module.name.as_str()),
            )
        })
        .collect();
    assert_eq!(
        participants,
        [
            ("VehicleInterface", Some("Vehicle")),
            ("BrakingInterface", Some("Braking")),
            ("SensingInterface", Some("Sensing"))
        ]
    );
    let matched: Vec<(&str, Option<&str>)> = table
        .matched
        .iter()
        .map(|row| {
            (
                row.required.element.as_str(),
                row.addressed
                    .as_ref()
                    .map(|addressed| addressed.element.as_str()),
            )
        })
        .collect();
    assert_eq!(
        matched,
        [
            ("v_G2", Some("b_G1")),
            ("v_G2", Some("s_G1")),
            ("v_G3", None)
        ]
    );
    assert_eq!(table.matched[0].required.kind, "goal");
    let consistent: Vec<(&str, &str)> = table
        .consistent
        .iter()
        .map(|row| (row.element.element.as_str(), row.element.kind.as_str()))
        .collect();
    assert_eq!(
        consistent,
        [
            ("v_A1", "assumption"),
            ("b_C1", "context"),
            ("b_Sn1", "solution")
        ]
    );
    let references: Vec<(&str, &str, bool)> = table
        .references
        .iter()
        .map(|row| {
            (
                row.element.element.as_str(),
                row.referenced_from.name.as_str(),
                row.published,
            )
        })
        .collect();
    assert_eq!(
        references,
        [("b_G1", "Sensing", true), ("v_C1", "Sensing", false)]
    );
    // An element the table names is one `element` reads.
    let Answer::Element(element) = answer(
        &mut core,
        Request::Element(af_agent::ElementRequest {
            id: table.matched[0].required.away.clone(),
        }),
    ) else {
        panic!("element");
    };
    assert_eq!(
        element
            .contract_module
            .as_ref()
            .map(|names| names.id.as_str()),
        Some("contract_vehicle")
    );
}

#[test]
fn k5_a_case_of_one_module_has_no_architecture_and_no_contracts_in_its_overview() {
    let mut core = opened();
    let overview = overview(&mut core);
    assert!(overview.architecture.is_empty());
    assert!(overview.contracts.is_empty());
    let sent = serde_json::to_value(&overview).expect("serialized");
    assert!(
        sent.get("architecture").is_none() && sent.get("contracts").is_none(),
        "{sent}"
    );
}

// ===== Proposals from an agent (milestone 5, step 2, DL8, DL9) =====

/// The `state` of the case as an agent reads it (MF13).
fn state(core: &mut Core) -> String {
    let Answer::Overview(overview) = answer(core, Request::CaseOverview) else {
        panic!("overview");
    };
    overview.of.state
}

fn propose(
    core: &mut Core,
    commands: serde_json::Value,
    preview: bool,
    state: &str,
) -> Result<Answer, Refusal> {
    let commands = commands
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .map(|command| af_agent::ProposedCommand(command.as_object().cloned().unwrap_or_default()))
        .collect();
    core.answer(
        Request::Propose(af_agent::ProposeRequest {
            commands,
            answers: Vec::new(),
            state: state.to_owned(),
            preview: Some(preview),
            reviewer: None,
            after: None,
            new_pattern: None,
            why: None,
        }),
        context(),
    )
}

fn statement(core: &mut Core, id: &str) -> Option<String> {
    match answer(
        core,
        Request::Element(af_agent::ElementRequest { id: id.to_owned() }),
    ) {
        Answer::Element(element) => element.statement,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_proposal_is_previewed_then_filed_with_its_client_and_the_case_stays() {
    let mut core = opened();
    let state = state(&mut core);
    let before = statement(&mut core, "G3");
    let set = serde_json::json!([{
        "command": "setText", "element": "G3", "field": "Statement",
        "text": "The brake stops the car within 40 m.", "language": "en"
    }]);
    let Ok(Answer::Proposed(preview)) = propose(&mut core, set.clone(), true, &state) else {
        panic!("preview");
    };
    assert_eq!(preview.proposal, None);
    assert_eq!(preview.changed, vec!["G3"]);
    assert!(preview.added.is_empty() && preview.removed.is_empty());
    // A preview files nothing.
    assert!(
        core.review()
            .is_none_or(|review| review.proposals.is_empty())
    );

    let Ok(Answer::Proposed(filed)) = propose(&mut core, set, false, &state) else {
        panic!("filed");
    };
    assert_eq!(filed.proposal.as_deref(), Some("P1"));
    assert_eq!(filed.changed, vec!["G3"]);
    let shown = core.review().unwrap_or_else(|| panic!("review"));
    assert_eq!(shown.proposals[0].client.as_deref(), Some("Claude Code"));
    assert!(matches!(
        shown.proposals[0].status,
        af_api::contract::ProposalStatus::Open
    ));
    // Nothing is applied: the case is as it was, until the user accepts.
    assert_eq!(statement(&mut core, "G3"), before);
    // The agent reads its proposal back in the review.
    let Answer::Review(review) = answer(&mut core, Request::Review(ReviewRequest::default()))
    else {
        panic!("review");
    };
    assert_eq!(review.proposals[0].commands, vec!["setText"]);
    assert_eq!(review.proposals[0].client.as_deref(), Some("Claude Code"));
}

#[test]
fn a_node_added_in_a_proposal_is_named_by_the_created_a_preview_gave() {
    let mut core = opened();
    let state = state(&mut core);
    let add =
        serde_json::json!({ "command": "add", "parent": "G3", "kind": "Goal", "package": null });
    // The preview says what the add creates: the goal first.
    let Ok(Answer::Proposed(preview)) = propose(&mut core, serde_json::json!([add]), true, &state)
    else {
        panic!("preview");
    };
    let made = preview.created[0].clone();
    let goal = made[0].clone();
    // The goal and the line to it, as the diagram draws them (PP4).
    assert_eq!(preview.added.len(), 2, "{preview:?}");
    assert!(preview.added.contains(&goal), "{preview:?}");

    // Named without being given in `created`, a new element is refused,
    // never guessed at.
    let unnamed = serde_json::json!([
        add,
        { "command": "setText", "element": goal, "field": "Statement",
          "text": "The brake fails safe.", "language": "en" }
    ]);
    let Err(refusal) = propose(&mut core, unnamed, false, &state) else {
        panic!("filed");
    };
    assert_eq!(refusal.code, "AF-REVIEW-029");
    assert_eq!(refusal.arguments, vec!["2".to_owned(), goal.clone()]);

    // Given in `created`, it stands for what that command makes, even with
    // another add put in front, which takes the id the preview gave.
    let mut given = add.clone();
    given["created"] = serde_json::json!(made);
    let commands = serde_json::json!([
        { "command": "add", "parent": "G2", "kind": "Goal", "package": null },
        given,
        { "command": "setText", "element": goal, "field": "Statement",
          "text": "The brake fails safe.", "language": "en" }
    ]);
    let Ok(Answer::Proposed(filed)) = propose(&mut core, commands, false, &state) else {
        panic!("filed");
    };
    let first = filed.created[0][0].clone();
    let second = filed.created[1][0].clone();
    assert_eq!(first, goal, "the add in front took the previewed id");
    let id = filed.proposal.unwrap_or_default();
    // Accepted by the user, the goal under G3 has the statement, and the one
    // in front of it does not.
    assert!(matches!(
        core.accept_proposal(&id, None, None, AT),
        EditResult::Applied { .. }
    ));
    assert_eq!(
        statement(&mut core, &second).as_deref(),
        Some("The brake fails safe.")
    );
    assert_ne!(
        statement(&mut core, &first).as_deref(),
        Some("The brake fails safe.")
    );
}

#[test]
fn ids_a_command_gives_as_created_stand_for_those_it_makes() {
    let mut core = opened();
    let state = state(&mut core);
    // As a report's proposal is made again (PP7): each id given is the one
    // made in its place, in order.
    let commands = serde_json::json!([
        { "command": "add", "parent": "G3", "kind": "Goal", "package": null,
          "created": ["mine", "my-value", "my-line"] },
        { "command": "setText", "element": "mine", "field": "Statement",
          "text": "The brake fails safe.", "language": "en" }
    ]);
    let Ok(Answer::Proposed(preview)) = propose(&mut core, commands, true, &state) else {
        panic!("preview");
    };
    assert_eq!(preview.created[0].len(), 3);
    assert_ne!(preview.created[0][0], "mine");
    assert!(
        preview.added.contains(&preview.created[0][0]),
        "{preview:?}"
    );
}

#[test]
fn a_proposal_is_refused_whole_naming_what_is_wrong() {
    let mut core = opened();
    let state = state(&mut core);
    let code = |result: Result<Answer, Refusal>| match result {
        Ok(answer) => panic!("answered: {answer:?}"),
        Err(refusal) => (refusal.code, refusal.arguments),
    };
    // Read strictly, as a report's commands are (RR2): each wrong field named.
    // A field that is not optional, named as one that is.
    assert_eq!(
        code(propose(
            &mut core,
            serde_json::json!([{ "command": "connect", "element": "G3" }]),
            true,
            &state
        )),
        ("AF-MCP-011".to_owned(), vec!["commands.1.to".to_owned()])
    );
    assert_eq!(
        code(propose(
            &mut core,
            serde_json::json!([{ "command": "move", "element": "G3" }]),
            true,
            &state
        )),
        ("AF-MCP-011".to_owned(), vec!["commands.1.to".to_owned()])
    );
    assert_eq!(
        code(propose(
            &mut core,
            serde_json::json!([{ "command": "remove", "element": "G3" }, { "command": "remove", "element": "G2", "why": 1 }]),
            true,
            &state
        )),
        ("AF-MCP-011".to_owned(), vec!["commands.2.why".to_owned()])
    );
    assert_eq!(
        code(propose(
            &mut core,
            serde_json::json!([{ "command": "undo", "revision": 1 }]),
            true,
            &state
        )),
        (
            "AF-MCP-011".to_owned(),
            vec!["commands.1.command".to_owned(), "undo".to_owned()]
        )
    );
    // An element the case has not: refused before anything runs.
    assert_eq!(
        code(propose(
            &mut core,
            serde_json::json!([{ "command": "remove", "element": "nothing" }]),
            false,
            &state,
        )),
        (
            "AF-REVIEW-029".to_owned(),
            vec!["1".to_owned(), "nothing".to_owned()]
        )
    );
    // A command the rules refuse: its place and their code, nothing filed.
    let (refused, arguments) = code(propose(
        &mut core,
        serde_json::json!([{ "command": "move", "element": "G3", "to": "G3" }]),
        false,
        &state,
    ));
    assert_eq!(refused, "AF-REVIEW-028");
    assert_eq!(arguments[0], "1");
    assert!(
        arguments.get(1).is_some_and(|code| code.starts_with("AF-")),
        "{arguments:?}"
    );
    // A placeholder named by a later command, but not created: refused.
    let (refused, arguments) = code(propose(
        &mut core,
        serde_json::json!([
            { "command": "setText", "element": "G3", "field": "Name", "text": "Brake", "language": "en", "created": ["x"] },
            { "command": "remove", "element": "x" }
        ]),
        false,
        &state,
    ));
    assert_eq!(
        (refused.as_str(), arguments[0].as_str()),
        ("AF-REVIEW-028", "1")
    );
    // A change to nothing.
    let same = statement(&mut core, "G3").unwrap_or_default();
    assert_eq!(
        code(propose(
            &mut core,
            serde_json::json!([{ "command": "setText", "element": "G3", "field": "Statement", "text": same, "language": "en" }]),
            false,
            &state
        ))
        .0,
        "AF-REVIEW-017"
    );
    // Made from a case that has changed since (MF13).
    assert_eq!(
        code(propose(
            &mut core,
            serde_json::json!([{ "command": "remove", "element": "G3" }]),
            false,
            "file-1.0"
        ))
        .0,
        "AF-MCP-006"
    );
    // Answering a finding the review has not.
    let asked = af_agent::ProposeRequest {
        commands: vec![af_agent::ProposedCommand(
            serde_json::json!({ "command": "remove", "element": "G3" })
                .as_object()
                .cloned()
                .unwrap_or_default(),
        )],
        answers: vec!["F9".to_owned()],
        state: state.clone(),
        preview: None,
        reviewer: None,
        after: None,
        new_pattern: None,
        why: None,
    };
    assert_eq!(
        refusal(&mut core, Request::Propose(asked.clone())).code,
        "AF-REVIEW-009"
    );
    // So is a preview: it says what filing would.
    let preview = af_agent::ProposeRequest {
        preview: Some(true),
        ..asked
    };
    assert_eq!(
        refusal(&mut core, Request::Propose(preview)).code,
        "AF-REVIEW-009"
    );
    assert!(
        core.review()
            .is_none_or(|review| review.proposals.is_empty())
    );
}

#[test]
fn an_agent_files_against_the_case_while_the_user_has_a_proposal_open() {
    let mut core = opened();
    let before = statement(&mut core, "G3");
    let (pass, ids) = claim_pass();
    // The user opens a proposal and changes G3 in it (PP3).
    assert!(!matches!(
        core.start_proposal(None, None, AT),
        EditResult::Refused { .. }
    ));
    assert!(matches!(
        core.set_text(
            "G3",
            af_api::contract::TextField::Statement,
            "Changed in the proposal."
        ),
        EditResult::Applied { .. }
    ));
    let shown_before = core.proposing();
    let problems_before = core.problems().map(|problems| problems.review_revision);
    // An agent reads the case and files against it (DL11, AU5): a
    // finding on G3, a mark on G1, and a proposal.
    let state = state(&mut core);
    let packet = packet_ref(&mut core, "G3");
    let Answer::Filed(filed) = answer(
        &mut core,
        Request::FileFinding(FileFinding {
            packet,
            pass: Some(pass.clone()),
            guideline: ids[0].clone(),
            problem: "Vague.".to_owned(),
            repair: None,
            reviewer: None,
            doubt: None,
        }),
    ) else {
        panic!("not filed");
    };
    assert_eq!(filed.finding.as_deref(), Some("F1"));
    let packet = packet_ref(&mut core, "G1");
    let g2 = packet_ref(&mut core, "G2");
    assert!(matches!(
        answer(
            &mut core,
            Request::MarkNothingFound(MarkRequest {
                packet,
                pass: Some(pass.clone()),
                reviewer: None,
                challenge: None,
            }),
        ),
        Answer::Filed(_)
    ));
    let proposing = propose(
        &mut core,
        serde_json::json!([{ "command": "setText", "element": "G1", "field": "Statement",
            "text": "Proposed by the agent.", "language": "en" }]),
        false,
        &state,
    );
    let Ok(Answer::Proposed(proposed)) = proposing else {
        panic!("not proposed: {proposing:?}");
    };
    assert_eq!(proposed.proposal.as_deref(), Some("P2"));
    // The open proposal is not touched: still open, still showing its
    // change, and the case is as it was.
    assert_eq!(core.proposing(), shown_before);
    assert_eq!(statement(&mut core, "G3"), before);
    let review = core.review().unwrap_or_else(|| panic!("review"));
    assert_eq!(review.open.as_deref(), Some("P1"));
    assert_eq!(review.findings.len(), 1);
    assert_eq!(review.marks.len(), 1);
    // The problem list the application shows has the agent's finding.
    let problems = core.problems().unwrap_or_else(|| panic!("problems"));
    assert_ne!(Some(problems.review_revision), problems_before);
    assert_eq!(problems.review_revision, review.revision);
    // The user's own filing waits until the proposal is closed (PP8).
    assert!(matches!(
        core.file_finding("G2", &ids[..1], "Mine.", None, None, AT),
        af_api::contract::ReviewResult::Refused { code, .. } if code == "AF-REVIEW-018"
    ));
    assert!(matches!(
        core.mark_nothing_found("G2", Some(&pass), None, AT),
        af_api::contract::ReviewResult::Refused { code, .. } if code == "AF-REVIEW-018"
    ));
    // Closed, P1 keeps its change, and P2 was made against the case: both
    // current, and P2 holds only the agent's change.
    assert!(!matches!(
        core.close_proposal(AT),
        EditResult::Refused { .. }
    ));
    let review = core.review().unwrap_or_else(|| panic!("review"));
    let states: Vec<(&str, af_api::contract::ProposalState)> = review
        .proposals
        .iter()
        .map(|proposal| (proposal.id.as_str(), proposal.state))
        .collect();
    assert_eq!(
        states,
        [
            ("P1", af_api::contract::ProposalState::Current),
            ("P2", af_api::contract::ProposalState::Current)
        ]
    );
    let p2 = &review.proposals[1];
    assert_eq!(p2.changes.len(), 1, "{:?}", p2.changes);
    assert_eq!(p2.client.as_deref(), Some("Claude Code"));
    // A packet read during the preview still files once it is closed: the
    // case did not change, so neither did its state.
    let Answer::Filed(after) = answer(
        &mut core,
        Request::FileFinding(FileFinding {
            packet: g2,
            pass: Some(pass),
            guideline: ids[0].clone(),
            problem: "Read while the user looked.".to_owned(),
            repair: None,
            reviewer: None,
            doubt: None,
        }),
    ) else {
        panic!("not filed after the close");
    };
    assert_eq!(after.finding.as_deref(), Some("F2"));
}

#[test]
fn an_agent_reads_the_case_while_the_user_has_a_proposal_open() {
    let mut core = opened();
    let before = statement(&mut core, "G3");
    assert!(!matches!(
        core.start_proposal(None, None, AT),
        EditResult::Refused { .. }
    ));
    assert!(matches!(
        core.set_text(
            "G3",
            af_api::contract::TextField::Statement,
            "Changed in the proposal."
        ),
        EditResult::Applied { .. }
    ));
    // The agent reads the case, not the proposal the user is editing (DL11).
    assert_eq!(statement(&mut core, "G3"), before);
    // And the application still shows the proposal.
    let shown = core
        .outline()
        .and_then(|outline| outline.rows.into_iter().find(|row| row.id == "G3"))
        .and_then(|row| row.statement);
    assert_eq!(shown.as_deref(), Some("Changed in the proposal."));
}

fn review_request(asked: Option<af_agent::AskedReview>, selected: Option<&str>) -> Request {
    Request::ReviewRequest(
        af_agent::InApplication {
            asked,
            selected: selected.map(str::to_owned),
        },
        af_agent::WhichRequest::default(),
    )
}

#[test]
fn a_review_request_names_its_nodes_with_their_kinds_and_profiles() {
    let mut core = Core::without_fonts(Style::default(), "en");
    // Of a case: nothing open is said, as for every case tool.
    assert_eq!(
        refusal(&mut core, review_request(None, None)).code,
        "AF-MCP-001"
    );
    let mut core = opened();
    let Answer::ReviewRequested(none) = answer(&mut core, review_request(None, None)) else {
        panic!("not a review request's answer");
    };
    assert_eq!(none.request, None);
    assert_eq!(none.selected, None);
    assert_eq!(none.of.case, "prechecks.sacm.xmi");
    // The page's request, as the shell holds it, with a node since removed.
    let asked = af_agent::AskedReview {
        id: "R2".to_owned(),
        scope: af_agent::scopes::CASE.to_owned(),
        nodes: vec!["G1".to_owned(), "S1".to_owned(), "gone".to_owned()],
        at: 1_764_000_000_000,
    };
    let Answer::ReviewRequested(read) = answer(&mut core, review_request(Some(asked), Some("Sn1")))
    else {
        panic!("not a review request's answer");
    };
    let request = read.request.unwrap_or_else(|| panic!("no request"));
    assert_eq!(request.id, "R2");
    assert_eq!(request.scope, "case");
    // Each as `id identifier kind profile`, a dash for none.
    let nodes: Vec<String> = request
        .nodes
        .iter()
        .map(|node| {
            [
                Some(node.id.as_str()),
                node.identifier.as_deref(),
                node.kind.as_deref(),
                node.profile.as_deref(),
            ]
            .map(|part| part.unwrap_or("-"))
            .join(" ")
        })
        .collect();
    assert_eq!(
        nodes,
        [
            "G1 G1 goal claim_review",
            "S1 S1 strategy strategy_review",
            "gone - - -",
        ]
    );
    let selected = read.selected.unwrap_or_else(|| panic!("no selection"));
    assert_eq!(
        (selected.identifier.as_deref(), selected.kind.as_deref()),
        (Some("Sn1"), Some("solution"))
    );
}

#[test]
fn a_review_request_named_is_answered_only_while_it_is_active() {
    // The user asked for R1, then asked again: R2. An agent told R1 after
    // that must not review R2's nodes (DL17).
    let mut core = opened();
    let held = |id: Option<&str>| af_agent::InApplication {
        asked: id.map(|id| af_agent::AskedReview {
            id: id.to_owned(),
            scope: af_agent::scopes::BRANCH.to_owned(),
            nodes: vec!["G1".to_owned()],
            at: 1_764_000_000_000,
        }),
        selected: None,
    };
    let named = |id: &str| af_agent::WhichRequest {
        request: Some(id.to_owned()),
        reading: None,
        all_nodes: None,
    };
    let replaced = refusal(
        &mut core,
        Request::ReviewRequest(held(Some("R2")), named("R1")),
    );
    assert_eq!(
        (replaced.code.as_str(), replaced.arguments.as_slice()),
        ("AF-MCP-018", ["R1".to_owned(), "R2".to_owned()].as_slice())
    );
    // Withdrawn, or dropped with the case opened or closed since: none is active.
    let dropped = refusal(&mut core, Request::ReviewRequest(held(None), named("R1")));
    assert_eq!(
        (dropped.code.as_str(), dropped.arguments.as_slice()),
        ("AF-MCP-018", ["R1".to_owned()].as_slice())
    );
    // The active one named, or none named, is answered.
    for which in [named("R2"), af_agent::WhichRequest::default()] {
        let Answer::ReviewRequested(read) =
            answer(&mut core, Request::ReviewRequest(held(Some("R2")), which))
        else {
            panic!("not a review request's answer");
        };
        assert_eq!(
            read.request.map(|request| request.id).as_deref(),
            Some("R2")
        );
    }
}

#[test]
fn an_element_says_whether_it_is_uninstantiated() {
    // The view no longer codes an abstract node (AF-VIEW-005 is a
    // relationship's): the element answer carries the mark (R13, W54), set
    // in a pattern file (W65).
    let path = format!(
        "{}/../../testdata/sacm/prechecks.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let text = String::from_utf8(bytes).unwrap_or_default();
    let pattern = text.replacen(
        "<sacm:AssuranceCasePackage ",
        "<sacm:AssuranceCasePackage isAbstract=\"true\" ",
        1,
    );
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(matches!(
        core.open(pattern.as_bytes()),
        OpenResult::Opened {
            pattern: Some(_),
            ..
        }
    ));
    let element = |core: &mut Core| match answer(
        core,
        Request::Element(af_agent::ElementRequest {
            id: "G3".to_owned(),
        }),
    ) {
        Answer::Element(element) => element,
        other => panic!("{other:?}"),
    };
    let before = element(&mut core);
    assert!(!before.uninstantiated);
    let revision = core.revision();
    assert!(matches!(
        core.set_uninstantiated(&before.node.id, true, revision),
        EditResult::Applied { .. }
    ));
    let after = element(&mut core);
    assert!(after.uninstantiated);
    assert!(
        !after
            .problems
            .iter()
            .any(|problem| problem.code == "AF-VIEW-005"),
        "{:?}",
        after.problems
    );
}

#[test]
fn case_overview_says_a_pattern_file_is_one_with_its_identifier_and_version() {
    // TP18 (a): an agent reads a pattern as one.
    let overview = |core: &mut Core| match answer(core, Request::CaseOverview) {
        Answer::Overview(overview) => overview,
        other => panic!("{other:?}"),
    };
    let mut core = opened_sample("pattern-file.sacm.xmi");
    assert_eq!(
        overview(&mut core).pattern,
        Some(af_agent::PatternSummary {
            name: Some("Argument over each command".to_owned()),
            identifier: Some("argument-over-each-command".to_owned()),
            version: Some("1.0".to_owned()),
            // T2 (R33): the topics of its description it has, in GSN's
            // order.
            description: vec![
                af_agent::PatternText {
                    topic: af_session::PatternTopic::Intent,
                    text: "Argue that each command of a shell is safe by one branch per command."
                        .to_owned(),
                },
                af_agent::PatternText {
                    topic: af_session::PatternTopic::Applicability,
                    text: "A shell whose commands are listed, each with the arguments it accepts."
                        .to_owned(),
                },
                af_agent::PatternText {
                    topic: af_session::PatternTopic::Consequences,
                    text: "Each command's tests of refused arguments are to be found or written."
                        .to_owned(),
                },
            ],
            // T3 (TP5): its one parameter, with the nodes that use it.
            parameters: vec![af_agent::PatternParameter {
                token: "{command}".to_owned(),
                term: Some("term_command".to_owned()),
                definition: Some("A command the desktop shell offers its interface.".to_owned()),
                nodes: ["G2", "C2", "G3", "G4", "Sn1"].map(str::to_owned).to_vec(),
            }],
        })
    );
    let json = serde_json::to_value(overview(&mut core)).unwrap_or_default();
    assert_eq!(json["pattern"]["identifier"], "argument-over-each-command");
    assert_eq!(json["pattern"]["description"][1]["topic"], "Applicability");
    // A case says nothing of it: the field is absent.
    let mut case = opened_sample("pattern.sacm.xmi");
    assert_eq!(overview(&mut case).pattern, None);
    let json = serde_json::to_value(overview(&mut case)).unwrap_or_default();
    assert!(json.get("pattern").is_none(), "{json}");
}

#[test]
fn element_carries_a_pattern_nodes_tokens_with_their_parameters() {
    // TP18 (a), T3: an agent reads each node's tokens, and which parameter
    // declares each; a case's braces are plain text.
    let element = |core: &mut Core, id: &str| match answer(
        core,
        Request::Element(af_agent::ElementRequest { id: id.to_owned() }),
    ) {
        Answer::Element(element) => element,
        other => panic!("{other:?}"),
    };
    let mut core = opened_sample("pattern-file.sacm.xmi");
    let g2 = element(&mut core, "G2");
    assert_eq!(
        g2.tokens,
        [af_agent::NodeToken {
            token: "{command}".to_owned(),
            term: Some("term_command".to_owned()),
            definition: Some("A command the desktop shell offers its interface.".to_owned()),
        }]
    );
    assert!(element(&mut core, "G1").tokens.is_empty());
    let json = serde_json::to_value(element(&mut core, "G1")).unwrap_or_default();
    assert!(json.get("tokens").is_none(), "{json}");
    // A token no parameter declares has no term.
    assert!(matches!(
        core.set_text(
            "G3",
            af_api::contract::TextField::Statement,
            "{command} refuses {argument}."
        ),
        EditResult::Applied { .. }
    ));
    let g3 = element(&mut core, "G3");
    let tokens: Vec<(&str, Option<&str>)> = g3
        .tokens
        .iter()
        .map(|token| (token.token.as_str(), token.term.as_deref()))
        .collect();
    assert_eq!(
        tokens,
        [("{command}", Some("term_command")), ("{argument}", None)]
    );
    assert!(
        g3.problems
            .iter()
            .any(|problem| problem.code == "AF-GSN-027"),
        "{:?}",
        g3.problems
    );
    // In a case, none.
    let mut case = opened_sample("pattern.sacm.xmi");
    assert!(element(&mut case, "G2").tokens.is_empty());
}

// ===== Multiplicity and optionality (R18, E13; pattern plan G2) =====

/// A11 (G8 of the ACP plan): `element` says which assurance claim points
/// a node is the confidence argument of: the claim an ACP names and what is
/// under it. A node of the risk argument has none, and the field is left out.
#[test]
fn element_says_which_acps_a_node_is_the_confidence_argument_of() {
    let element = |core: &mut Core, id: &str| match answer(
        core,
        Request::Element(af_agent::ElementRequest { id: id.to_owned() }),
    ) {
        Answer::Element(element) => element,
        other => panic!("{other:?}"),
    };
    let mut core = opened_sample("acps.sacm.xmi");
    let labels = |element: &af_agent::Element| -> Vec<(String, String)> {
        element
            .confidence_for
            .iter()
            .map(|acp| (acp.relationship.clone(), acp.label.clone()))
            .collect()
    };
    // The claim, and a node under it.
    let claim = element(&mut core, "ACP2");
    assert_eq!(
        labels(&claim),
        [("E1".to_owned(), "ACP2[Confidence]".to_owned())]
    );
    let below = element(&mut core, "Sn3");
    assert_eq!(labels(&below), labels(&claim));
    assert_eq!(below.confidence_for[0].kind, "supportedBy");
    assert_eq!(
        (
            below.confidence_for[0].from.as_str(),
            below.confidence_for[0].to.as_str()
        ),
        ("G2", "Sn1")
    );
    // A goal of the line's own package, and what is under it.
    assert_eq!(
        labels(&element(&mut core, "Sn4")),
        [("X1".to_owned(), "ACP4".to_owned())]
    );
    // The risk argument: none, and nothing in the JSON.
    let risk = element(&mut core, "G2");
    assert!(risk.confidence_for.is_empty());
    assert!(
        Answer::Element(risk)
            .to_value()
            .get("confidence_for")
            .is_none()
    );
    // An ACP's description is text, read with acp_of.
    assert!(element(&mut core, "ACP1").confidence_for.is_empty());
}

fn opened_sample(name: &str) -> Core {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(core.open(&bytes), OpenResult::Opened { .. }),
        "setup"
    );
    core
}

#[test]
fn an_element_and_the_tree_say_the_balls_the_diagram_draws() {
    // MF15: an agent reads what the diagram shows, as data.
    let mut core = opened_sample("pattern.sacm.xmi");
    let element = |core: &mut Core, id: &str| match answer(
        core,
        Request::Element(af_agent::ElementRequest { id: id.to_owned() }),
    ) {
        Answer::Element(element) => element,
        other => panic!("{other:?}"),
    };
    let ball = |kind: &str, label: Option<&str>| {
        Some(af_agent::Multiplicity {
            kind: kind.to_owned(),
            label: label.map(str::to_owned),
        })
    };
    let g2 = element(&mut core, "G2");
    assert!(g2.uninstantiated);
    let above: Vec<_> = g2
        .above
        .iter()
        .map(|line| (line.node.id.as_str(), line.multiplicity.clone()))
        .collect();
    assert_eq!(above, [("S1", ball("many", Some("one per command (99)")))]);
    let mut below: Vec<_> = g2
        .below
        .iter()
        .map(|line| (line.node.id.as_str(), line.multiplicity.clone()))
        .collect();
    below.sort_by_key(|(id, _)| *id);
    assert_eq!(
        below,
        [
            ("C2", ball("many", Some("one per threat"))),
            ("G3", None),
            ("G4", ball("optional", None)),
        ]
    );
    // The line from the Strategy's side says the same.
    let s1 = element(&mut core, "S1");
    let to_g2 = s1
        .below
        .iter()
        .find(|line| line.node.id == "G2")
        .unwrap_or_else(|| panic!("{:?}", s1.below));
    assert_eq!(
        to_g2.multiplicity,
        ball("many", Some("one per command (99)"))
    );
    // As JSON: the field is there only on a line with a ball, and a hollow
    // ball has no label.
    let json = serde_json::to_value(&g2).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(
        json["above"][0]["multiplicity"],
        serde_json::json!({ "kind": "many", "label": "one per command (99)" })
    );
    let lines = json["below"].as_array().cloned().unwrap_or_default();
    for line in &lines {
        match line["node"]["id"].as_str() {
            Some("G3") => assert!(line.get("multiplicity").is_none(), "{line}"),
            Some("G4") => assert_eq!(
                line["multiplicity"],
                serde_json::json!({ "kind": "optional" })
            ),
            _ => {}
        }
    }

    // The outline marks both: the uninstantiated mark and the ball into
    // the node.
    let Answer::Tree(tree) = answer(
        &mut core,
        Request::ArgumentTree(TreeRequest {
            depth: Some(6),
            ..TreeRequest::default()
        }),
    ) else {
        panic!("tree");
    };
    let rows: Vec<_> = tree
        .rows
        .iter()
        .map(|row| {
            (
                row.node.id.as_str(),
                row.uninstantiated,
                row.multiplicity.clone(),
            )
        })
        .collect();
    for expected in [
        ("G1", false, None),
        ("S1", false, None),
        ("G2", true, ball("many", Some("one per command (99)"))),
        ("C2", true, ball("many", Some("one per threat"))),
        ("G4", true, ball("optional", None)),
        ("Sn1", true, ball("many", None)),
    ] {
        assert!(rows.contains(&expected), "{expected:?} in {rows:?}");
    }
    let json = serde_json::to_value(&tree).unwrap_or_else(|error| panic!("{error}"));
    let top = &json["rows"][0];
    assert!(
        top.get("uninstantiated").is_none() && top.get("multiplicity").is_none(),
        "{top}"
    );
}

// ===== Away elements (modular plan MX19, M6) =====

fn modular_element(core: &mut Core, id: &str) -> Box<af_agent::Element> {
    match answer(
        core,
        Request::Element(af_agent::ElementRequest { id: id.to_owned() }),
    ) {
        Answer::Element(element) => element,
        other => panic!("{other:?}"),
    }
}

fn away(cites: &str, module: &str, module_name: &str) -> Option<af_agent::Away> {
    Some(af_agent::Away {
        cites: cites.to_owned(),
        module: module.to_owned(),
        module_name: module_name.to_owned(),
        file: None,
    })
}

#[test]
fn an_element_says_what_an_away_element_repeats_and_its_module() {
    let mut core = opened_sample("modular.sacm.xmi");
    // Each of the five kinds, directly and through the interface (MX5,
    // MX9): the element cited and the module the compartment names.
    for (id, kind, expected) in [
        (
            "away_goal_cited",
            "goal",
            away("BG1", "pkg_braking", "Braking"),
        ),
        (
            "away_goal_interface",
            "goal",
            away("BG2", "api_braking", "BrakingInterface"),
        ),
        (
            "away_solution",
            "solution",
            away("BSn1", "pkg_braking", "Braking"),
        ),
        (
            "away_context",
            "context",
            away("BC1", "pkg_braking", "Braking"),
        ),
        (
            "away_assumption_cited",
            "assumption",
            away("BA1", "pkg_braking", "Braking"),
        ),
        (
            "away_justification_cited",
            "justification",
            away("BJ1", "pkg_braking", "Braking"),
        ),
    ] {
        let element = modular_element(&mut core, id);
        assert_eq!(element.away, expected, "{id}");
        assert_eq!(element.node.kind.as_deref(), Some(kind), "{id}");
        // Its texts are the cited element's (MX4), and nothing is under it
        // (MX8). An away solution is no evidence of its own (V1).
        let cites = expected.as_ref().map_or("", |away| away.cites.as_str());
        let cited = modular_element(&mut core, cites);
        assert_eq!(element.node.identifier, cited.node.identifier, "{id}");
        assert_eq!(element.statement, cited.statement, "{id}");
        assert!(element.below.is_empty(), "{id}");
        assert!(element.evidence.is_none(), "{id}");
    }
    // Any other node has none, and says none: the field is left out.
    for id in ["G1", "BG1", "declared_otherwise", "cites_own"] {
        let element = modular_element(&mut core, id);
        assert_eq!(element.away, None, "{id}");
        let json = serde_json::to_value(&element).unwrap_or_else(|error| panic!("{error}"));
        assert!(json.get("away").is_none(), "{id}: {json}");
    }
    let json = serde_json::to_value(modular_element(&mut core, "away_goal_cited"))
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(
        json["away"],
        serde_json::json!({ "cites": "BG1", "module": "pkg_braking", "module_name": "Braking" })
    );
}

#[test]
fn the_outline_and_the_overview_mark_the_away_elements() {
    let mut core = opened_sample("modular.sacm.xmi");
    let Answer::Tree(tree) = answer(
        &mut core,
        Request::ArgumentTree(TreeRequest {
            depth: Some(6),
            limit: Some(200),
            ..TreeRequest::default()
        }),
    ) else {
        panic!("tree");
    };
    let marked: Vec<(&str, Option<&str>)> = tree
        .rows
        .iter()
        .filter(|row| row.away.is_some())
        .map(|row| {
            (
                row.node.id.as_str(),
                row.away.as_ref().map(|away| away.module.as_str()),
            )
        })
        .collect();
    for expected in [
        ("away_goal_cited", Some("pkg_braking")),
        ("away_goal_interface", Some("api_braking")),
        ("away_solution", Some("pkg_braking")),
        ("away_solution_interface", Some("api_braking")),
        ("away_context", Some("pkg_braking")),
        ("away_assumption_cited", Some("pkg_braking")),
        ("away_justification_axiomatic", Some("pkg_braking")),
    ] {
        assert!(marked.contains(&expected), "{expected:?} in {marked:?}");
    }
    for row in tree.rows.iter().filter(|row| row.node.id.starts_with('B')) {
        assert!(row.away.is_none(), "{:?}", row.node);
    }
    let Answer::Overview(overview) = answer(&mut core, Request::CaseOverview) else {
        panic!("overview");
    };
    let away: Vec<(&str, u32)> = overview
        .away
        .iter()
        .map(|count| (count.name.as_str(), count.count))
        .collect();
    // Two goals (asCited, asserted) and one through the interface; two of
    // each assumption and justification; two solutions; one context.
    let mut sorted = away.clone();
    sorted.sort_unstable();
    assert_eq!(
        sorted,
        [
            ("assumption", 2),
            ("context", 1),
            ("goal", 3),
            ("justification", 2),
            ("solution", 2)
        ]
    );
    // They are among the nodes, counted by kind.
    for (kind, count) in &away {
        let all = overview
            .nodes
            .iter()
            .find(|each| each.name == *kind)
            .map_or(0, |each| each.count);
        assert!(all > *count, "{kind}: {all} of {count}");
    }
    // A case with none leaves the field out.
    let mut plain = opened();
    let Answer::Overview(none) = answer(&mut plain, Request::CaseOverview) else {
        panic!("overview");
    };
    let json = serde_json::to_value(&none).unwrap_or_else(|error| panic!("{error}"));
    assert!(json.get("away").is_none(), "{json}");
}

#[test]
fn review_packet_on_an_away_element_names_the_element_to_review() {
    let mut core = opened_sample("modular.sacm.xmi");
    let refused = refusal(
        &mut core,
        Request::ReviewPacket(PacketRequest {
            node: "away_goal_interface".to_owned(),
            intent: None,
            pass: None,
            passes_only: None,
        }),
    );
    assert_eq!(
        (refused.code.as_str(), refused.arguments.as_slice()),
        (
            "AF-REVIEW-021",
            ["away_goal_interface".to_owned(), "BG2".to_owned()].as_slice()
        )
    );
    let meaning = af_agent::refusal_meaning(&refused).unwrap_or_default();
    assert!(
        meaning.contains("call review_packet on that id"),
        "{meaning}"
    );
    // A goal's packet marks the away goal among its children, as away.
    let Answer::Packet(packet) = answer(
        &mut core,
        Request::ReviewPacket(PacketRequest {
            node: "BG1".to_owned(),
            intent: None,
            pass: None,
            passes_only: None,
        }),
    ) else {
        panic!("packet");
    };
    assert_eq!(packet.packet["element"]["element_id"], "BG1");
    let Answer::Packet(packet) = answer(
        &mut core,
        Request::ReviewPacket(PacketRequest {
            node: "S1".to_owned(),
            intent: None,
            pass: None,
            passes_only: None,
        }),
    ) else {
        panic!("packet");
    };
    let children = packet.packet["data_packages"]
        .as_array()
        .and_then(|packages| packages.iter().find(|each| each["id"] == "CHILDREN"))
        .map(|children| children["data"]["child_elements"].clone())
        .unwrap_or_default();
    let away = children
        .as_array()
        .and_then(|items| {
            items
                .iter()
                .find(|item| item["element_id"] == "away_goal_cited")
        })
        .unwrap_or_else(|| panic!("{children}"));
    assert_eq!(away["element_type"], "GSN Goal");
    assert_eq!(away["away"]["module_name"], "Braking");
}

#[test]
fn af_edit_011_means_a_target_the_command_does_not_take_present_or_not() {
    // AF-EDIT-011 is sent for an element the diagram draws that is not of
    // the kind the command takes, as for one it does not draw: a line as an
    // away element's parent (W61), a Goal to fold as a Strategy. An id the
    // case has nothing by is AF-REVIEW-029 before any command runs.
    let mut core = opened_sample("modular.sacm.xmi");
    let now = state(&mut core);
    for command in [
        serde_json::json!({ "command": "addAway", "parent": "ev_vehicle", "kind": "Goal", "cites": "BG1", "asContext": false }),
        serde_json::json!({ "command": "foldStrategy", "element": "G1" }),
    ] {
        let refused = match propose(&mut core, serde_json::json!([command]), true, &now) {
            Ok(answer) => panic!("{command}: {answer:?}"),
            Err(refusal) => refusal,
        };
        assert!(
            refused
                .arguments
                .iter()
                .any(|argument| argument == "AF-EDIT-011"),
            "{command}: {refused:?}"
        );
        let meaning = af_agent::refusal_meaning(&refused).unwrap_or_default();
        assert!(
            meaning.contains("not of a kind the command takes"),
            "{command}: {meaning}"
        );
    }
}

#[test]
fn an_element_says_whether_it_is_public() {
    // R26 (MX16): the element answer and the outline carry the decorator.
    let path = format!(
        "{}/../../testdata/sacm/modular-public.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(matches!(core.open(&bytes), OpenResult::Opened { .. }));
    let public = |core: &mut Core, id: &str| match answer(
        core,
        Request::Element(af_agent::ElementRequest { id: id.to_owned() }),
    ) {
        Answer::Element(element) => element.public,
        other => panic!("{other:?}"),
    };
    assert!(public(&mut core, "BG1"));
    assert!(!public(&mut core, "BG2"));
    let revision = core.revision();
    assert!(matches!(
        core.set_public("BG2", true, None, revision),
        EditResult::Applied { .. }
    ));
    assert!(public(&mut core, "BG2"));
}

#[test]
fn a_proposal_giving_a_module_its_first_interface_names_the_away_elements_it_narrows() {
    // MX16 (decided 6 December 2026): the application asks the user before
    // the first public mark of a module with no interface; an agent cannot
    // be asked, so its answer names what that narrows.
    let path = format!(
        "{}/../../testdata/sacm/modular-public.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(matches!(core.open(&bytes), OpenResult::Opened { .. }));
    let state = state(&mut core);
    let narrowed = |core: &mut Core, element: &str| match propose(
        core,
        serde_json::json!([{ "command": "setPublic", "element": element, "public": true }]),
        true,
        &state,
    ) {
        Ok(Answer::Proposed(proposed)) => proposed.unpublished,
        other => panic!("{other:?}"),
    };
    assert_eq!(narrowed(&mut core, "SSn1"), ["away_steering"]);
    // Braking has an interface already: nothing is narrowed.
    assert!(narrowed(&mut core, "BG2").is_empty());
}

#[test]
fn a_proposed_move_names_the_away_elements_it_leaves_citing_what_is_not_public() {
    // #1771: the application asks the user before such a move; an agent is
    // told in its answer.
    let mut core = opened_sample("modular-public.sacm.xmi");
    let state = state(&mut core);
    let moved = |core: &mut Core, element: &str, module: &str| match propose(
        core,
        serde_json::json!([{ "command": "moveToModule", "element": element, "module": module }]),
        true,
        &state,
    ) {
        Ok(Answer::Proposed(proposed)) => proposed.unpublished,
        other => panic!("{other:?}"),
    };
    assert_eq!(moved(&mut core, "SG1", "pkg_braking"), ["away_steering"]);
    // BG2 was not published where it is: nothing new is left so.
    assert!(moved(&mut core, "BG2", "pkg_steering").is_empty());
}

#[test]
fn a_proposal_cites_the_contract_participant_it_names_and_keeps_it_when_accepted() {
    // W72, #1771: BG1 is published by Braking's interface and, promoted, by
    // the system's; made again when it is accepted, it cites the one named.
    for (module, citation) in [("pkg_system", "api_system_BG1"), ("pkg_braking", "api_BG1")] {
        let mut core = opened_sample("nested-modules.sacm.xmi");
        let now = state(&mut core);
        let commands = serde_json::json!([
            { "command": "addContractModule", "name": "Brakes",
              "participants": ["pkg_system", "pkg_braking"], "as": "k" },
            { "command": "addAway", "parent": "$k", "kind": "Goal", "cites": "BG1",
              "asContext": false, "module": module },
        ]);
        let answer = propose(&mut core, commands, false, &now);
        let Ok(Answer::Proposed(made)) = answer else {
            panic!("{module}: {answer:?}");
        };
        let id = made.proposal.clone().expect("filed");
        let result = core.accept_proposal(&id, None, None, 1_764_000_000_001.0);
        assert!(matches!(result, EditResult::Applied { .. }), "{result:?}");
        let af_api::contract::WriteResult::Written { xmi: saved, .. } = core.write() else {
            panic!("written");
        };
        let away = made.created[1].first().expect("made");
        let at = saved.find(&format!("xmi:id=\"{away}\"")).expect("held");
        let tag = &saved[at..at + saved[at..].find('>').expect("a tag")];
        assert!(
            tag.contains(&format!("citedElement=\"{citation}\"")),
            "{module}: {tag}"
        );
    }
}

// ===== Module and contract references (modular plan MX17, M8) =====

#[test]
fn an_element_and_the_tree_say_what_a_reference_names_and_propose_adds_one() {
    let mut core = opened_sample("modular-references.sacm.xmi");
    let names = |id: &str, name: &str| {
        Some(af_agent::Names {
            id: id.to_owned(),
            name: name.to_owned(),
        })
    };
    for (id, kind, expected) in [
        (
            "ref_braking",
            "moduleReference",
            names("pkg_braking", "Braking"),
        ),
        (
            "ref_steering",
            "moduleReference",
            names("pkg_steering", "Steering"),
        ),
        (
            "ref_contract",
            "contractReference",
            names("contract_brakes", "BrakingContract"),
        ),
        ("G1", "goal", None),
    ] {
        let element = modular_element(&mut core, id);
        assert_eq!(element.node.kind.as_deref(), Some(kind), "{id}");
        assert_eq!(element.names, expected, "{id}");
    }
    let Answer::Tree(tree) = answer(
        &mut core,
        Request::ArgumentTree(TreeRequest {
            depth: Some(6),
            ..TreeRequest::default()
        }),
    ) else {
        panic!("tree");
    };
    let named: Vec<(&str, &str)> = tree
        .rows
        .iter()
        .filter_map(|row| Some((row.node.id.as_str(), row.names.as_ref()?.id.as_str())))
        .collect();
    assert_eq!(
        named,
        [
            ("ref_steering", "pkg_steering"),
            ("ref_braking", "pkg_braking"),
            ("ref_braking_context", "pkg_braking"),
            ("ref_contract", "contract_brakes"),
        ]
    );
    // propose takes the editor's command; a module that may not be named is
    // refused with its code.
    let state = state(&mut core);
    let Ok(Answer::Proposed(proposed)) = propose(
        &mut core,
        serde_json::json!([{
            "command": "addModuleReference", "parent": "G2",
            "module": "pkg_steering", "asContext": false
        }]),
        true,
        &state,
    ) else {
        panic!("preview");
    };
    // The reference and the evidence that joins it; nothing else.
    assert_eq!(proposed.added.len(), 2, "{proposed:?}");
    assert!(proposed.changed.is_empty() && proposed.removed.is_empty());
    let refused = propose(
        &mut core,
        serde_json::json!([{
            "command": "addModuleReference", "parent": "G2",
            "module": "pkg_vehicle", "asContext": false
        }]),
        true,
        &state,
    )
    .err()
    .unwrap_or_else(|| panic!("proposed"));
    assert!(
        refused.code.contains("AF-EDIT-076")
            || refused
                .arguments
                .iter()
                .any(|argument| argument.contains("AF-EDIT-076")),
        "{refused:?}"
    );
}

// ===== To be supported by contract (modular plan MX18, M9) =====

#[test]
fn an_element_and_the_tree_say_a_goal_is_to_be_supported_by_contract_and_propose_sets_it() {
    let mut core = opened_sample("modular-contract.sacm.xmi");
    for (id, contract, undeveloped) in [
        ("G2", true, false),
        ("G3", false, true),
        ("G4", true, false),
        ("G1", false, false),
    ] {
        let element = modular_element(&mut core, id);
        assert_eq!(element.supported_by_contract, contract, "{id}");
        assert_eq!(element.undeveloped, undeveloped, "{id}");
    }
    let Answer::Tree(tree) = answer(
        &mut core,
        Request::ArgumentTree(TreeRequest {
            depth: Some(6),
            ..TreeRequest::default()
        }),
    ) else {
        panic!("tree");
    };
    let marked: Vec<&str> = tree
        .rows
        .iter()
        .filter(|row| row.supported_by_contract)
        .map(|row| row.node.id.as_str())
        .collect();
    assert_eq!(marked, ["G2", "G4"]);
    // Said only where it is set.
    let unmarked = tree
        .rows
        .iter()
        .find(|row| row.node.id == "G1")
        .expect("G1");
    let said = serde_json::to_value(unmarked).expect("serialized");
    assert!(said.get("supported_by_contract").is_none(), "{said}");

    // propose takes the editor's command; a supported goal is refused with
    // its code (GSN v3 1:4.3.2).
    let state = state(&mut core);
    let Ok(Answer::Proposed(proposed)) = propose(
        &mut core,
        serde_json::json!([{
            "command": "setSupportedByContract", "element": "G3",
            "supportedByContract": true
        }]),
        true,
        &state,
    ) else {
        panic!("preview");
    };
    assert_eq!(proposed.changed, ["G3"], "{proposed:?}");
    assert!(proposed.added.is_empty() && proposed.removed.is_empty());
    let refused = propose(
        &mut core,
        serde_json::json!([{
            "command": "setSupportedByContract", "element": "G1",
            "supportedByContract": true
        }]),
        true,
        &state,
    )
    .err()
    .unwrap_or_else(|| panic!("proposed"));
    assert!(
        refused.code.contains("AF-EDIT-077")
            || refused
                .arguments
                .iter()
                .any(|argument| argument.contains("AF-EDIT-077")),
        "{refused:?}"
    );
}

// ===== Contract modules made (contracts plan K2, W71 to W74) =====

#[test]
fn propose_makes_a_contract_module_and_its_away_elements() {
    let mut core = opened_sample("contract.sacm.xmi");
    let state = state(&mut core);
    // A second contract module between the vehicle and braking modules,
    // its top away goal on its canvas, and the away goal supporting it.
    let make = serde_json::json!([
        {"command": "addContractModule", "name": "Second",
         "participants": ["pkg_vehicle", "pkg_braking"]},
    ]);
    let answer = propose(&mut core, make, true, &state);
    let Ok(Answer::Proposed(made)) = answer else {
        panic!("preview: {answer:?}");
    };
    // The binding is no node: it is in created, not in added.
    assert!(made.added.is_empty(), "{made:?}");
    let [created] = made.created.as_slice() else {
        panic!("{made:?}");
    };
    let k = created.first().expect("the contract module").clone();
    let commands = serde_json::json!([
        {"command": "addContractModule", "name": "Second",
         "participants": ["pkg_vehicle", "pkg_braking"], "created": [k]},
        {"command": "addAway", "parent": k, "kind": "Goal",
         "cites": "G2", "asContext": false},
    ]);
    let answer = propose(&mut core, commands, true, &state);
    let Ok(Answer::Proposed(proposed)) = answer else {
        panic!("preview: {answer:?}");
    };
    // The top away goal is added in it.
    assert_eq!(proposed.added.len(), 1, "{proposed:?}");
    assert_eq!(proposed.created.len(), 2, "{proposed:?}");
    assert_eq!(
        proposed.created[0],
        std::slice::from_ref(&k),
        "{proposed:?}"
    );
    // One module is refused with its code (CA2), which has a meaning.
    let refused = propose(
        &mut core,
        serde_json::json!([{"command": "addContractModule", "name": "Third",
            "participants": ["pkg_vehicle"]}]),
        true,
        &state,
    )
    .err()
    .unwrap_or_else(|| panic!("proposed"));
    assert!(
        refused.code.contains("AF-EDIT-084")
            || refused
                .arguments
                .iter()
                .any(|argument| argument.contains("AF-EDIT-084")),
        "{refused:?}"
    );
    // An element of its own in a contract module is refused (CA4).
    let refused = propose(
        &mut core,
        serde_json::json!([{"command": "add", "parent": "away_required", "kind": "Goal", "package": null}]),
        true,
        &state,
    )
    .err()
    .unwrap_or_else(|| panic!("proposed"));
    assert!(
        refused.code.contains("AF-EDIT-080")
            || refused
                .arguments
                .iter()
                .any(|argument| argument.contains("AF-EDIT-080")),
        "{refused:?}"
    );
}

// ===== Contract modules (contracts plan K1, CA5) =====

#[test]
fn an_element_and_the_tree_say_which_contract_module_a_node_is_in() {
    let mut core = opened_sample("contract.sacm.xmi");
    let top = modular_element(&mut core, "away_required");
    let contract = top.contract_module.expect("in a contract module");
    assert_eq!(
        (contract.id.as_str(), contract.name.as_str()),
        ("contract_braking", "BrakingContract")
    );
    // Its away goal is the cited goal's, and is supported here (§1:4.3.2).
    assert_eq!(top.away.expect("away").cites, "G2");
    assert!(
        top.below
            .iter()
            .any(|line| line.kind == "supportedBy" && line.node.id == "away_provided")
    );
    // A node of a module is in none, and says nothing of it.
    let goal = modular_element(&mut core, "G2");
    assert!(goal.contract_module.is_none());
    let reference = modular_element(&mut core, "ref_contract");
    assert_eq!(
        reference.names.expect("names").id,
        "contract_braking",
        "the contract module it names"
    );
    let Answer::Tree(tree) = answer(
        &mut core,
        Request::ArgumentTree(TreeRequest {
            depth: Some(6),
            ..TreeRequest::default()
        }),
    ) else {
        panic!("tree");
    };
    let in_contract: Vec<&str> = tree
        .rows
        .iter()
        .filter(|row| {
            row.contract_module
                .as_ref()
                .is_some_and(|names| names.id == "contract_braking")
        })
        .map(|row| row.node.id.as_str())
        .collect();
    assert!(in_contract.contains(&"away_required"), "{in_contract:?}");
    let g1 = tree
        .rows
        .iter()
        .find(|row| row.node.id == "G1")
        .expect("G1");
    let said = serde_json::to_value(g1).expect("serialized");
    assert!(said.get("contract_module").is_none(), "{said}");
}

// ===== A module holding modules (modular plan MX21 a, M10) =====

#[test]
fn the_overview_names_each_module_of_a_module_of_modules_and_propose_adds_one_inside() {
    let mut core = opened_sample("nested-modules.sacm.xmi");
    let Answer::Overview(overview) = answer(&mut core, Request::CaseOverview) else {
        panic!("an overview");
    };
    let names: Vec<&str> = overview
        .packages
        .iter()
        .map(|package| package.name.as_str())
        .collect();
    assert_eq!(
        names,
        [
            "NestedModules (AssuranceCasePackage, id case_nested_modules)",
            "System (ArgumentPackage, id pkg_system)",
            "Vehicle (ArgumentPackage, id pkg_vehicle, in pkg_system)",
            "VehicleInterface (ArgumentPackageInterface, id api_vehicle, in pkg_vehicle)",
            "Braking (ArgumentPackage, id pkg_braking, in pkg_system)",
            "BrakingInterface (ArgumentPackageInterface, id api_braking, in pkg_braking)",
            "SystemInterface (ArgumentPackageInterface, id api_system, in pkg_system)",
            "Operations (ArgumentPackage, id pkg_operations)",
        ]
    );
    // An away element names the contained module it repeats from, or the
    // interface it cites through (MX9).
    assert_eq!(
        modular_element(&mut core, "VG2").away,
        away("BG1", "pkg_braking", "Braking")
    );
    assert_eq!(
        modular_element(&mut core, "OG2").away,
        away("BG1", "api_system", "SystemInterface")
    );
    // propose takes addModuleInside; inside a module with an argument it is
    // refused with its code, which has its meaning.
    let state = state(&mut core);
    let Ok(Answer::Proposed(proposed)) = propose(
        &mut core,
        serde_json::json!([{ "command": "addModuleInside", "inside": "pkg_system", "name": "Steering" }]),
        true,
        &state,
    ) else {
        panic!("preview");
    };
    // A package is no node: nothing drawn is added, and the command created it.
    assert!(proposed.added.is_empty(), "{proposed:?}");
    assert_eq!(proposed.created.len(), 1, "{proposed:?}");
    assert_eq!(proposed.created[0].len(), 1, "{proposed:?}");
    let refused = propose(
        &mut core,
        serde_json::json!([{ "command": "addModuleInside", "inside": "pkg_vehicle", "name": "Steering" }]),
        true,
        &state,
    )
    .err()
    .unwrap_or_else(|| panic!("proposed"));
    assert!(
        refused.code.contains("AF-EDIT-087")
            || refused
                .arguments
                .iter()
                .any(|argument| argument.contains("AF-EDIT-087")),
        "{refused:?}"
    );
    assert!(af_agent::meanings::meaning("AF-EDIT-087").is_some());
    assert!(af_agent::meanings::meaning("AF-EDIT-086").is_some());
}

// ===== Identifiers per module (modular plan MX22, M11) =====

#[test]
fn an_agent_tells_two_modules_g1_apart() {
    // Each module numbers from G1: the tree and the element name each node
    // as the whole case shows it, `[Module]G1` (GSN v3 §2:9.6.4), by its
    // SACM id as always; a name is still compared with the identifier
    // itself, so the text beside it is its name.
    let path = format!(
        "{}/../../testdata/sacm/modules-numbered-per-module.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(matches!(core.open(&bytes), OpenResult::Opened { .. }));
    let Answer::Tree(tree) = answer(&mut core, Request::ArgumentTree(TreeRequest::default()))
    else {
        panic!("tree");
    };
    let row = |id: &str| {
        tree.rows
            .iter()
            .find(|row| row.node.id == id)
            .unwrap_or_else(|| panic!("{id}: {:?}", tree.rows))
    };
    assert_eq!(row("v_G1").node.identifier.as_deref(), Some("[Vehicle]G1"));
    assert_eq!(row("b_G1").node.identifier.as_deref(), Some("[Braking]G1"));
    assert_eq!(row("v_G1").text.as_deref(), Some("VehicleSafe"));
    let Answer::Element(element) = answer(
        &mut core,
        Request::Element(af_agent::ElementRequest {
            id: "v_G2".to_owned(),
        }),
    ) else {
        panic!("element");
    };
    assert_eq!(element.node.identifier.as_deref(), Some("[Vehicle]G2"));
    let below: Vec<Option<&str>> = element
        .below
        .iter()
        .map(|line| line.node.identifier.as_deref())
        .collect();
    // The away goal below it shows the cited goal's identifier, its module
    // in `away`.
    assert_eq!(below, [Some("G1")]);
    let problems = core.problems().expect("open").problems;
    assert!(problems.iter().all(|problem| problem.code != "AF-GSN-009"));
}

// ===== Defeat proposed (challenges plan G6, DF10) =====

#[test]
fn propose_takes_mark_defeated_and_clear_defeat() {
    let mut core = opened_sample("defeat.sacm.xmi");
    let state = state(&mut core);
    // Clear G2's defeat, and the line I2's: each changes what it names.
    let Ok(Answer::Proposed(cleared)) = propose(
        &mut core,
        serde_json::json!([
            {"command": "setDefeated", "at": "G2", "line": null, "defeated": false},
            {"command": "setDefeated", "at": "I2", "line": ["G1", "G4"], "defeated": false},
        ]),
        true,
        &state,
    ) else {
        panic!("preview");
    };
    assert_eq!(cleared.changed, ["G2", "I2"], "{cleared:?}");
    assert!(cleared.added.is_empty() && cleared.removed.is_empty());
    // What no challenge targets is refused with its code (DF6).
    let refused = propose(
        &mut core,
        serde_json::json!([{"command": "setDefeated", "at": "G1", "line": null, "defeated": true}]),
        true,
        &state,
    )
    .err()
    .unwrap_or_else(|| panic!("proposed"));
    assert!(
        refused.code.contains("AF-EDIT-118")
            || refused
                .arguments
                .iter()
                .any(|argument| argument.contains("AF-EDIT-118")),
        "{refused:?}"
    );
}

#[test]
fn df10_an_agent_reads_the_defeat_the_diagram_draws() {
    // MF15: element, the tree and review_request say what is defeated.
    let mut core = opened_sample("defeat.sacm.xmi");
    let element = |core: &mut Core, id: &str| match answer(
        core,
        Request::Element(af_agent::ElementRequest { id: id.to_owned() }),
    ) {
        Answer::Element(element) => element,
        other => panic!("{other:?}"),
    };
    // A defeated goal, kept as the goal it was (DF3), and an away goal of
    // one (DF7); a goal that is not.
    let g2 = element(&mut core, "G2");
    assert!(g2.defeated && g2.node.defeated);
    assert_eq!(g2.node.kind.as_deref(), Some("goal"));
    let ag2 = element(&mut core, "AG2");
    assert!(ag2.defeated && ag2.away.is_some());
    let g1 = element(&mut core, "G1");
    assert!(!g1.defeated && !g1.node.defeated);
    // Its lines: the defeated inference I2 and context X1; the inference I1
    // through S1 and the context X2 stand. The node at a line's other end
    // says its own defeat.
    let below: Vec<(&str, &str, bool, bool)> = g1
        .below
        .iter()
        .map(|line| {
            (
                line.relationship.as_str(),
                line.node.id.as_str(),
                line.defeated,
                line.node.defeated,
            )
        })
        .collect();
    for expected in [
        ("I2", "G4", true, true),
        ("X1", "C1", true, false),
        ("I1", "S1", false, false),
        ("X2", "A1", false, true),
    ] {
        assert!(below.contains(&expected), "{expected:?} in {below:?}");
    }
    // A defeated challenge, from the counter goal's side.
    let cg3 = element(&mut core, "CG3");
    assert!(
        cg3.below.iter().all(|line| line.defeated),
        "{:?}",
        cg3.below
    );
    assert!(!cg3.below.is_empty());
    // The JSON says it only when it is so, on a line and a node.
    let value = Answer::Element(Box::new(*g1.clone())).to_value();
    let lines = value["below"].as_array().cloned().unwrap_or_default();
    let line = |id: &str| {
        lines
            .iter()
            .find(|line| line["relationship"] == id)
            .cloned()
            .unwrap_or_default()
    };
    assert_eq!(line("I2")["defeated"], true);
    assert!(line("I1").get("defeated").is_none());
    assert_eq!(value["defeated"], false);

    // The tree: a node's cross on its row's node, a line's on the row under it.
    let Answer::Tree(tree) = answer(
        &mut core,
        Request::ArgumentTree(TreeRequest {
            from: None,
            depth: Some(6),
            limit: Some(100),
            cursor: None,
        }),
    ) else {
        panic!("tree");
    };
    let row = |id: &str| {
        tree.rows
            .iter()
            .find(|row| row.node.id == id && !row.reference)
            .unwrap_or_else(|| panic!("no row {id}"))
    };
    for (id, node, line) in [
        ("G1", false, false),
        ("G2", true, false),
        ("G3", true, false),
        ("G4", true, true),
        ("C1", false, true),
        ("A1", true, false),
        ("Sn1", false, true),
        ("CG3", false, true),
        ("CG1", false, false),
        ("AG2", true, false),
        ("G6", false, false),
    ] {
        let row = row(id);
        assert_eq!(
            (row.node.defeated, row.line_defeated),
            (node, line),
            "{id}: {row:?}"
        );
    }

    // From a node, its row has none above it in the answer: no line.
    let Answer::Tree(from) = answer(
        &mut core,
        Request::ArgumentTree(TreeRequest {
            from: Some("G4".to_owned()),
            depth: Some(2),
            limit: None,
            cursor: None,
        }),
    ) else {
        panic!("tree");
    };
    assert_eq!(from.rows[0].node.id, "G4");
    assert!(from.rows[0].node.defeated && !from.rows[0].line_defeated);

    // review_request marks a requested node that is defeated.
    let asked = af_agent::AskedReview {
        id: "R1".to_owned(),
        scope: af_agent::scopes::CASE.to_owned(),
        nodes: vec!["G1".to_owned(), "G2".to_owned()],
        at: 1_764_000_000_000,
    };
    let Answer::ReviewRequested(read) = answer(&mut core, review_request(Some(asked), Some("A1")))
    else {
        panic!("not a review request's answer");
    };
    let request = read.request.unwrap_or_else(|| panic!("no request"));
    let defeated: Vec<(&str, bool)> = request
        .nodes
        .iter()
        .map(|node| (node.id.as_str(), node.defeated))
        .collect();
    assert_eq!(defeated, [("G1", false), ("G2", true)]);
    // A defeated node is still reviewed: it has its profile.
    assert_eq!(request.nodes[1].profile.as_deref(), Some("claim_review"));
    assert!(read.selected.is_some_and(|selected| selected.defeated));
}

/// The tree of `text`, opened, as (node, line_defeated) for each own row.
fn tree_lines(text: &str) -> Vec<(String, bool)> {
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(core.open(text.as_bytes()), OpenResult::Opened { .. }),
        "setup"
    );
    let Answer::Tree(tree) = answer(
        &mut core,
        Request::ArgumentTree(TreeRequest {
            from: None,
            depth: Some(6),
            limit: Some(100),
            cursor: None,
        }),
    ) else {
        panic!("tree");
    };
    tree.rows
        .iter()
        .filter(|row| !row.reference)
        .map(|row| (row.node.id.clone(), row.line_defeated))
        .collect()
}

#[test]
fn df10_a_rows_line_is_the_one_that_places_it() {
    let path = format!(
        "{}/../../testdata/sacm/defeat.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
    let line = |rows: &[(String, bool)], id: &str| {
        rows.iter()
            .find(|(node, _)| node == id)
            .map(|(_, defeated)| *defeated)
            .unwrap_or_else(|| panic!("no row {id}"))
    };
    // A challenge of a line, defeated: the counter evidence's row says so.
    let base = tree_lines(&text);
    assert!(!line(&base, "CSn1"));
    let challenge = text.replacen(
        r#"xmi:id="CH2" source="CSn1" target="I2" isCounter="true""#,
        r#"xmi:id="CH2" source="CSn1" target="I2" isCounter="true" assertionDeclaration="defeated""#,
        1,
    );
    assert_ne!(challenge, text, "setup");
    assert!(line(&tree_lines(&challenge), "CSn1"));
    // A second, live inference from G4 to G1, before the defeated one: the
    // row is placed by the live line, so it is not marked, though another
    // line between the same two nodes is defeated.
    let live = text.replacen(
        r#"    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I2""#,
        r#"    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I5" source="G4" target="G1"><name content="I5" /></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I2""#,
        1,
    );
    assert_ne!(live, text, "setup");
    assert!(line(&base, "G4"));
    assert!(!line(&tree_lines(&live), "G4"));
}

/// The case `testdata/sacm/<name>`, open.
fn opened_on(name: &str) -> Core {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(core.open(&bytes), OpenResult::Opened { .. }),
        "setup"
    );
    core
}

#[test]
fn a_proposal_says_which_relationships_keep_a_description_written_for_other_premises() {
    // #936: removing G3 keeps I1 with G2 alone and its description, which
    // the application's status line says (#929). The agent is told too,
    // by the preview and by the proposal filed, with the code's meaning.
    let mut core = opened_on("removal-described.sacm.xmi");
    let state = state(&mut core);
    let kept = vec![af_agent::DescriptionKept {
        code: "AF-REVIEW-042".to_owned(),
        relationship: "I1".to_owned(),
        to: "G1".to_owned(),
    }];
    for preview in [true, false] {
        let remove = serde_json::json!([{ "command": "remove", "element": "G3" }]);
        let Ok(Answer::Proposed(proposed)) = propose(&mut core, remove, preview, &state) else {
            panic!("proposed");
        };
        assert_eq!(proposed.described, kept, "preview {preview}");
        // It is said with what the code means.
        let mut said = serde_json::to_value(&proposed).unwrap_or_default();
        af_agent::explain(&mut said);
        assert!(
            said["described"][0]["meaning"]
                .as_str()
                .is_some_and(|meaning| meaning.contains("description")),
            "{said}"
        );
    }
    // A move out of it, and a connection into it, are said so too; a
    // change that leaves every premise where it was says nothing.
    let moved = serde_json::json!([{ "command": "move", "element": "G3", "to": "G4" }]);
    let Ok(Answer::Proposed(proposed)) = propose(&mut core, moved, true, &state) else {
        panic!("move");
    };
    assert_eq!(proposed.described, kept);
    let text = serde_json::json!([{
        "command": "setText", "element": "G2", "field": "Statement",
        "text": "Hardware faults are detected.", "language": "en"
    }]);
    let Ok(Answer::Proposed(proposed)) = propose(&mut core, text, true, &state) else {
        panic!("text");
    };
    assert!(proposed.described.is_empty());
    assert!(
        !serde_json::to_string(&proposed)
            .unwrap_or_default()
            .contains("described"),
        "said only when there is one"
    );
}

#[test]
fn the_proposal_open_says_which_relationships_keep_a_description_as_the_agent_is_told() {
    // #945: the agent's proposal removing G3, opened in the application,
    // says that I1 keeps its description, by the node it supports, as the
    // agent's answer lists it (#936).
    let mut core = opened_on("removal-described.sacm.xmi");
    let state = state(&mut core);
    let remove = serde_json::json!([{ "command": "remove", "element": "G3" }]);
    let Ok(Answer::Proposed(proposed)) = propose(&mut core, remove, false, &state) else {
        panic!("proposed");
    };
    let id = proposed.proposal.unwrap_or_else(|| panic!("filed"));
    assert!(matches!(core.open_proposal(&id), EditResult::Shown { .. }));
    let proposing = core.proposing().unwrap_or_else(|| panic!("open"));
    assert_eq!(proposing.described, ["G1"]);
    assert!(matches!(core.close_proposal(AT), EditResult::Shown { .. }));
    // A change that leaves every premise where it was says nothing.
    let text = serde_json::json!([{
        "command": "setText", "element": "G2", "field": "Statement",
        "text": "Hardware faults are detected.", "language": "en"
    }]);
    let Ok(Answer::Proposed(proposed)) = propose(&mut core, text, false, &state) else {
        panic!("text");
    };
    let id = proposed.proposal.unwrap_or_else(|| panic!("filed"));
    assert!(matches!(core.open_proposal(&id), EditResult::Shown { .. }));
    let proposing = core.proposing().unwrap_or_else(|| panic!("open"));
    assert!(proposing.described.is_empty());
}

#[test]
fn an_agent_is_told_which_hidden_reasoning_refuses_a_removal() {
    let case = r#"<?xml version="1.0" encoding="UTF-8"?><sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case"><argumentPackage xmi:id="p"><argumentElement xmi:type="sacm:Claim" xmi:id="G1"/><argumentElement xmi:type="sacm:ArtifactReference" xmi:id="C1"/><argumentElement xmi:type="sacm:ArgumentReasoning" xmi:id="S1"/><argumentElement xmi:type="sacm:AssertedContext" xmi:id="X1" source="C1" target="G1" reasoning="S1"/></argumentPackage></sacm:AssuranceCasePackage>"#;
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(core.open(case.as_bytes()), OpenResult::Opened { .. }),
        "setup"
    );
    let state = state(&mut core);
    for command in [
        serde_json::json!([{ "command": "remove", "element": "C1" }]),
        serde_json::json!([{ "command": "removeLine", "relationship": "X1", "from": "G1", "to": "C1" }]),
    ] {
        let refused = propose(&mut core, command, true, &state)
            .err()
            .unwrap_or_else(|| panic!("proposed"));
        assert_eq!(refused.code, "AF-REVIEW-028");
        assert_eq!(
            refused.arguments,
            ["1", "AF-EDIT-015", "X1", "reasoning", "S1"]
        );
    }
}

#[test]
fn an_agent_reads_a_lines_declaration_is_told_which_line_refuses_and_proposes_clearing_it() {
    // #940: G4's line to G5 and G6 (I2) is declared assumed. element says
    // so of the line; a removal of G6 is refused naming I2 and what it
    // holds; clearDeclaration, then the removal, is proposed.
    let mut core = opened_on("removal-described.sacm.xmi");
    let state = state(&mut core);
    let Answer::Element(element) = answer(
        &mut core,
        Request::Element(af_agent::ElementRequest {
            id: "G4".to_owned(),
        }),
    ) else {
        panic!("element");
    };
    let declared: Vec<Option<&str>> = element
        .below
        .iter()
        .map(|line| line.declaration.as_deref())
        .collect();
    assert_eq!(declared, [Some("assumed"), Some("assumed")]);
    let Answer::Element(element) = answer(
        &mut core,
        Request::Element(af_agent::ElementRequest {
            id: "G1".to_owned(),
        }),
    ) else {
        panic!("element");
    };
    assert!(element.below.iter().all(|line| line.declaration.is_none()));

    let remove = serde_json::json!([{ "command": "remove", "element": "G6" }]);
    let refused = propose(&mut core, remove, true, &state)
        .err()
        .unwrap_or_else(|| panic!("proposed"));
    assert_eq!(refused.code, "AF-REVIEW-028");
    assert_eq!(refused.arguments, ["1", "AF-EDIT-015", "I2", "assumed"]);

    let cleared = serde_json::json!([
        { "command": "clearDeclaration", "relationship": "I2" },
        { "command": "remove", "element": "G6" },
    ]);
    let Ok(Answer::Proposed(proposed)) = propose(&mut core, cleared, true, &state) else {
        panic!("proposed");
    };
    assert_eq!(proposed.changed, ["I2"], "{proposed:?}");
    assert_eq!(proposed.removed, ["G6"], "{proposed:?}");

    // Filed, its change names the line as a refusal does: its relationship,
    // the node its lines leave and its premises.
    let clear = serde_json::json!([{ "command": "clearDeclaration", "relationship": "I2" }]);
    let Ok(Answer::Proposed(_)) = propose(&mut core, clear, false, &state) else {
        panic!("filed");
    };
    let review = core.review().unwrap_or_else(|| panic!("review"));
    let change = &review
        .proposals
        .last()
        .unwrap_or_else(|| panic!("a proposal"))
        .changes[0];
    let named: Vec<&str> = change
        .elements
        .iter()
        .map(|element| element.id.as_str())
        .collect();
    assert_eq!(named, ["I2", "G4", "G5", "G6"], "{change:?}");
}

/// A `propose` of `set` from `state`, filed with `why`.
fn propose_why(core: &mut Core, set: &serde_json::Value, state: &str, why: Option<&str>) -> String {
    let commands = set
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .map(|command| af_agent::ProposedCommand(command.as_object().cloned().unwrap_or_default()))
        .collect();
    match core.answer(
        Request::Propose(af_agent::ProposeRequest {
            commands,
            answers: Vec::new(),
            state: state.to_owned(),
            preview: None,
            reviewer: None,
            after: None,
            new_pattern: None,
            why: why.map(str::to_owned),
        }),
        context(),
    ) {
        Ok(Answer::Proposed(filed)) => filed.proposal.unwrap_or_else(|| panic!("filed")),
        other => panic!("{other:?}"),
    }
}

#[test]
fn au8_why_is_given_with_propose_and_read_back_with_each_decision() {
    let mut core = opened();
    let state = state(&mut core);
    let set = |text: &str| {
        serde_json::json!([{
            "command": "setText", "element": "G3", "field": "Statement",
            "text": text, "language": "en"
        }])
    };
    let p1 = propose_why(
        &mut core,
        &set("The brake stops the car within 40 m."),
        &state,
        Some("The test report gives 38 m."),
    );
    let p2 = propose_why(&mut core, &set("The brake stops the car."), &state, None);
    // The interface shows it, and an agent's is not changed there.
    let shown = core.review().unwrap_or_else(|| panic!("review"));
    assert_eq!(
        shown.proposals[0].why.as_deref(),
        Some("The test report gives 38 m.")
    );
    assert_eq!(shown.proposals[1].why, None);
    assert!(matches!(
        core.set_proposal_why(&p1, Some("Mine.")),
        af_api::contract::ReviewResult::Refused { ref code, .. } if code == "AF-REVIEW-043"
    ));
    // The user rejects one with a note.
    assert!(matches!(
        core.reject_proposal(&p2, Some("Bo"), Some("Say how far."), AT),
        af_api::contract::ReviewResult::Done { .. }
    ));
    let Answer::Review(review) = answer(&mut core, Request::Review(ReviewRequest::default()))
    else {
        panic!("review");
    };
    let read = |id: &str| {
        review
            .proposals
            .iter()
            .find(|proposal| proposal.id == id)
            .cloned()
            .unwrap_or_else(|| panic!("{id}"))
    };
    let (one, two) = (read(&p1), read(&p2));
    assert_eq!(one.why.as_deref(), Some("The test report gives 38 m."));
    assert_eq!((one.decided_by, one.note), (None, None));
    assert_eq!(two.status, "rejected");
    assert_eq!(two.why, None);
    assert_eq!(two.decided_by.as_deref(), Some("Bo"));
    assert_eq!(two.note.as_deref(), Some("Say how far."));

    // A recovery copy keeps it as version 11, and an earlier one holding it
    // is not read.
    let copy = match core.recovery_copy("prechecks.sacm.xmi", AT + 1.0) {
        af_api::RecoveryCopy::Keep { copy, .. } => copy,
        other => panic!("{other:?}"),
    };
    let mut again = opened();
    assert!(!matches!(
        again.restore(copy.as_bytes()),
        EditResult::Refused { .. }
    ));
    assert_eq!(
        again
            .review()
            .and_then(|review| review.proposals.into_iter().find(|p| p.id == p1))
            .and_then(|proposal| proposal.why)
            .as_deref(),
        Some("The test report gives 38 m.")
    );
}

#[test]
fn au8_a_person_gives_their_own_proposal_its_why() {
    let mut core = opened();
    assert!(!matches!(
        core.start_proposal(None, Some("Ana"), AT),
        EditResult::Refused { .. }
    ));
    assert!(matches!(
        core.set_text(
            "G3",
            af_api::contract::TextField::Statement,
            "The brake stops the car within 40 m."
        ),
        EditResult::Applied { .. }
    ));
    // While it is previewed, and after, until it is decided.
    assert!(matches!(
        core.set_proposal_why("P1", Some("F2 asks how far.")),
        af_api::contract::ReviewResult::Done { .. }
    ));
    let why = |core: &Core| {
        core.review()
            .and_then(|review| review.proposals.into_iter().next())
            .and_then(|proposal| proposal.why)
    };
    assert_eq!(why(&core).as_deref(), Some("F2 asks how far."));
    assert!(!matches!(
        core.close_proposal(AT),
        EditResult::Refused { .. }
    ));
    assert!(matches!(
        core.set_proposal_why("P1", Some("")),
        af_api::contract::ReviewResult::Done { .. }
    ));
    assert_eq!(why(&core), None);
}

#[test]
fn au8_the_interface_fixture_holds_an_agents_why_and_a_persons_proposal() {
    // ui/e2e/fixtures/why.review.json: P1 an agent's with why, P2 a
    // person's with none, which the person gives one in the Review tab.
    let mut core = opened();
    let state = state(&mut core);
    let set = |text: &str| {
        serde_json::json!([{
            "command": "setText", "element": "G3", "field": "Statement",
            "text": text, "language": "en"
        }])
    };
    let p1 = propose_why(
        &mut core,
        &set("The brake stops the car within 40 m."),
        &state,
        Some(
            "The brake test report measures 38 m at 100 km/h; the claim said only that the brake is adequate.",
        ),
    );
    assert_eq!(p1, "P1");
    assert!(!matches!(
        core.start_proposal(None, Some("Ana"), AT),
        EditResult::Refused { .. }
    ));
    assert!(matches!(
        core.set_text(
            "G3",
            af_api::contract::TextField::Statement,
            "The brake stops the car in time."
        ),
        EditResult::Applied { .. }
    ));
    assert!(!matches!(
        core.close_proposal(AT),
        EditResult::Refused { .. }
    ));
    let json = match core.write_review("prechecks.sacm.xmi", AT) {
        af_api::contract::ReviewWrite::Written { json, .. } => json,
        other => panic!("{other:?}"),
    };
    let path = format!(
        "{}/../../ui/e2e/fixtures/why.review.json",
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
}

#[test]
fn an_agent_reads_an_away_element_of_a_linked_file_as_shown_with_a_proposal_open_or_not() {
    // Module files plan SF3: once the linked file is read, an agent reads
    // its away elements as the application draws them, naming the file, and
    // the same with a proposal open, whose views are read through as well.
    let mut core = opened_sample("linked-case.sacm.xmi");
    let path = format!(
        "{}/../../testdata/sacm/linked-steering.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let _ = core.link_file("linked-steering.sacm.xmi", &bytes);
    let expected = Some(af_agent::Away {
        cites: "linked-steering.sacm.xmi#SG1".to_owned(),
        module: "linked-steering.sacm.xmi#pkg_steering".to_owned(),
        module_name: "Steering".to_owned(),
        file: Some("linked-steering.sacm.xmi".to_owned()),
    });
    assert_eq!(modular_element(&mut core, "away_SG1").away, expected);

    let state = state(&mut core);
    let text = serde_json::json!([{
        "command": "setText", "element": "G1", "field": "Statement",
        "text": "The vehicle is safe.", "language": "en"
    }]);
    let Ok(Answer::Proposed(proposed)) = propose(&mut core, text, false, &state) else {
        panic!("proposed");
    };
    let id = proposed.proposal.unwrap_or_else(|| panic!("filed"));
    assert!(matches!(core.open_proposal(&id), EditResult::Shown { .. }));
    assert_eq!(modular_element(&mut core, "away_SG1").away, expected);
    // What the proposal changes is G1 alone.
    let proposing = core.proposing().unwrap_or_else(|| panic!("open"));
    assert_eq!(proposing.changed, ["G1"], "{proposing:?}");
    assert!(proposing.added.is_empty() && proposing.removed.is_empty());
}

/// An agent's proposal that gives a node the largest number an identifier
/// can end in, then adds a node of its kind, is filed and leaves the core
/// answering: it is run before the user has accepted anything.
#[test]
fn a_proposal_that_numbers_past_the_largest_identifier_is_filed() {
    let mut core = opened();
    let state = state(&mut core);
    let commands = serde_json::json!([
        { "command": "setText", "element": "G3", "field": "Identifier",
          "text": format!("G{}", u64::MAX), "language": "en" },
        { "command": "add", "parent": "G3", "kind": "Goal", "package": null },
    ]);
    for preview in [true, false] {
        match propose(&mut core, commands.clone(), preview, &state) {
            Ok(Answer::Proposed(made)) => assert_eq!(made.added.len(), 2, "a goal and its line"),
            other => panic!("preview {preview}: {other:?}"),
        }
    }
}
