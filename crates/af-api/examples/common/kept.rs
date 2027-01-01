//! The files a release writes, kept to be read by every later one (#1497;
//! `docs/testing/compatibility.md`): how they are made, and what they mean
//! told in lines that do not depend on how either release holds a case.

use af_agent::{
    Answer, AssessGuideline, AssessRequest, NoLongerAppliesRequest, PacketRequest, Request,
};
use af_api::contract::{
    EditResult, ElementKind, FindingRead, FindingStatus, OpenResult, ProposalStatus, ReviewResult,
    ReviewScope, TextField, WriteResult,
};
use af_api::{AgentContext, Core, RecoveryCopy};
use af_layout::Style;
use serde_json::json;

#[path = "../../tests/shown/mod.rs"]
mod shown;

pub const AT: f64 = 1_764_000_000_000.0;

/// The samples a release opens, edits and writes: between them every node,
/// mark, register, module, contract and pattern the application writes.
const CASES: [&str; 9] = [
    "architecture",
    "assurance-forge-example",
    "contract",
    "defeat",
    "languages",
    "modular-public",
    "pattern-choice",
    "pattern-use",
    "terms",
];
/// The one reviewed.
const REVIEWED: &str = "prechecks";

/// A file, by its name, and what it holds.
pub type File = (String, String);

pub fn opened(bytes: &[u8]) -> Result<Core, String> {
    let mut core = Core::without_fonts(Style::default(), "en");
    match core.open(bytes) {
        OpenResult::Opened { .. } => Ok(core),
        other => Err(format!("not opened: {other:?}")),
    }
}

/// The case as Save writes it.
pub fn written(core: &mut Core) -> Result<String, String> {
    match core.write() {
        WriteResult::Written { xmi, .. } => Ok(xmi),
        WriteResult::Refused { code } => Err(format!("not written: {code}")),
    }
}

/// What the case `xmi` argues, a line for each node, line and mark.
pub fn case_lines(xmi: &[u8]) -> Result<Vec<String>, String> {
    let read = sacm::xmi::read(xmi, &sacm::xmi::ReadOptions::default())
        .map_err(|error| format!("not read: {error:?}"))?;
    let mut lines = Vec::new();
    for language in ["en", "ja"] {
        let view = af_gsn::view::view(read.document(), language);
        for node in &view.nodes {
            let marks = [
                (node.undeveloped, "undeveloped"),
                (node.uninstantiated, "uninstantiated"),
                (node.supported_by_contract, "to be supported by contract"),
                (node.defeated, "defeated"),
                (node.public, "public"),
                (node.away.is_some(), "away"),
            ];
            let marks: Vec<_> = marks
                .iter()
                .filter(|(on, _)| *on)
                .map(|(_, m)| *m)
                .collect();
            lines.push(format!(
                "{language} {} {:?} {} {:?} {:?} in {:?} {marks:?}",
                node.id, node.kind, node.identifier, node.name, node.statement, node.module
            ));
        }
        for edge in &view.edges {
            lines.push(format!(
                "{language} {} -> {} {:?} by {} {:?}{}",
                edge.from,
                edge.to,
                edge.kind,
                edge.relationship,
                edge.multiplicity.as_ref().map(|m| (m.kind, &m.label)),
                if edge.defeated { " defeated" } else { "" }
            ));
        }
        for acp in &view.acps {
            lines.push(format!(
                "{language} ACP {} {:?}",
                acp.relationship, acp.claim
            ));
        }
    }
    Ok(lines)
}

/// What the review of `core` holds, a line for each finding, proposal, mark
/// and request.
pub fn review_lines(core: &Core) -> Vec<String> {
    let Some(review) = core.review() else {
        return vec!["no review".to_owned()];
    };
    let mut lines = Vec::new();
    for finding in &review.findings {
        // Each field by its name, so that one added later changes no line.
        let status = match &finding.status {
            FindingStatus::Resolved {
                at,
                by,
                note,
                outcome,
                counter_goal,
                countered_by,
                confirmed,
                together,
            } => format!(
                "resolved by {by:?} at {at}: {note:?} {outcome:?} {counter_goal:?} \
                 {countered_by:?}, confirmed {confirmed:?}, together {together:?}"
            ),
            other => format!("{other:?}"),
        };
        lines.push(format!(
            "finding {} on {} in {:?} {:?} {:?} {:?} {:?} {:?} {status} {:?} at {} {:?}",
            finding.id,
            finding.node.id,
            finding.pass,
            finding.guidelines,
            finding.problem,
            finding.repair,
            finding.reviewer,
            finding.client,
            finding.state,
            finding.filed_at,
            finding.edited_at
        ));
    }
    for proposal in &review.proposals {
        // Without the revision of the case then, which is of one opening.
        let status = match &proposal.status {
            ProposalStatus::Accepted { at, by, .. } => format!("accepted by {by:?} at {at}"),
            other => format!("{other:?}"),
        };
        lines.push(format!(
            "proposal {} {:?} {:?} after {:?} {status} {:?} at {}",
            proposal.id,
            proposal.client,
            proposal.why,
            proposal.after,
            proposal.state,
            proposal.made_at
        ));
        for change in &proposal.changes {
            let elements: Vec<_> = change.elements.iter().map(|each| &each.id).collect();
            lines.push(format!(
                "  {} {:?} of {elements:?}: {:?} in {:?}",
                change.command, change.field, change.texts, change.text_languages
            ));
        }
    }
    for request in &review.requests {
        lines.push(format!(
            "request {} {:?} {:?} {:?} {:?} at {}",
            request.id, request.scope, request.nodes, request.by, request.status, request.at
        ));
    }
    for mark in &review.marks {
        lines.push(format!(
            "nothing found on {} in {:?} {:?} {:?} {:?} at {}",
            mark.node.id, mark.pass, mark.by, mark.client, mark.state, mark.at
        ));
    }
    lines.push(format!("next request {}", review.next_request));
    lines
}

/// What `review_lines` does not tell, as the releases before 0.11.0 had none:
/// an agent's word that a finding no longer applies, every finding a
/// proposal answers (#1929), the guidelines assessed one by one, and what the
/// packets judged from held.
pub fn answer_lines(core: &Core) -> Vec<String> {
    let mut lines = review_lines(core);
    let Some(review) = core.review() else {
        return lines;
    };
    for finding in &review.findings {
        if let Some(word) = &finding.no_longer_applies {
            lines.push(format!(
                "{} no longer applies, by {:?} {:?} at {}: {:?} {:?}",
                finding.id, word.by, word.client, word.at, word.reason, word.standing
            ));
        }
    }
    for proposal in &review.proposals {
        lines.push(format!("{} answers {:?}", proposal.id, proposal.answers));
    }
    for each in review.assessments.iter().flatten() {
        lines.push(format!(
            "{} on {} in {:?}: {:?} {:?} {:?} {:?} by {:?} {:?} at {}, SCCG {} {:?}",
            each.guideline,
            each.node.id,
            each.pass,
            each.code,
            each.package,
            each.package_state,
            each.reason,
            each.by,
            each.client,
            each.at,
            each.sccg_version,
            each.state
        ));
    }
    for packet in review.snapshots.iter().flatten() {
        lines.push(format!(
            "packet of {} by SCCG {}, not performed {:?}, passes {:?}",
            packet.node, packet.sccg_version, packet.not_performed, packet.passes
        ));
        for package in &packet.packages {
            lines.push(format!(
                "  {} {} without {:?}",
                package.id, package.state, package.omitted
            ));
        }
    }
    lines
}

fn done(result: ReviewResult) -> Result<(), String> {
    match result {
        ReviewResult::Done { .. } => Ok(()),
        ReviewResult::Refused { code, arguments } => Err(format!("{code} {arguments:?}")),
    }
}

fn applied(result: EditResult) -> Result<Option<String>, String> {
    match result {
        EditResult::Applied { element, .. } => Ok(element),
        other => Err(format!("not applied: {other:?}")),
    }
}

/// A Goal of its own, named and stated in Japanese and with what XML escapes.
fn edited(core: &mut Core) -> Result<(), String> {
    let goal =
        applied(core.add(None, ElementKind::Goal, core.revision()))?.ok_or("no Goal was added")?;
    applied(core.set_text(&goal, TextField::Name, "互換性 & <kept>"))?;
    applied(core.set_text(
        &goal,
        TextField::Statement,
        "Written by a release, \"read\" by the next.",
    ))?;
    Ok(())
}

fn context(session: &str) -> AgentContext<'_> {
    AgentContext {
        answerer: "app-1",
        case: "prechecks.sacm.xmi",
        client: Some("An agent"),
        session,
        at: AT,
        mode: af_agent::modes::APPLICATION,
    }
}

/// An agent's proposal of one statement: its id.
fn proposed(core: &mut Core, element: &str, after: Option<&str>) -> Result<String, String> {
    proposed_for(core, element, after, &[])
}

/// The same, as the answer to the findings `answers`.
fn proposed_for(
    core: &mut Core,
    element: &str,
    after: Option<&str>,
    answers: &[String],
) -> Result<String, String> {
    let state = match core.answer(Request::CaseOverview, context("s1")) {
        Ok(Answer::Overview(overview)) => overview.of.state,
        other => return Err(format!("no overview: {other:?}")),
    };
    let command = json!({ "command": "setText", "element": element, "field": "Statement",
        "text": "Stated by an agent.", "language": "en" });
    let request = Request::Propose(af_agent::ProposeRequest {
        commands: vec![af_agent::ProposedCommand(
            command.as_object().cloned().unwrap_or_default(),
        )],
        answers: answers.to_vec(),
        state,
        preview: Some(false),
        reviewer: None,
        after: after.map(str::to_owned),
        new_pattern: None,
        why: Some("It says more.".to_owned()),
    });
    match core.answer(request, context("s1")) {
        Ok(Answer::Proposed(proposed)) => proposed.proposal.ok_or("not filed".to_owned()),
        other => Err(format!("not proposed: {other:?}")),
    }
}

/// The case reviewed, its report and a recovery copy with changes to both
/// that were not saved.
fn reviewed(sample: &[u8], files: &mut Vec<File>) -> Result<(), String> {
    let mut core = opened(sample)?;
    done(core.file_finding(
        "G3",
        &["CL.1".to_owned()],
        "Not one claim. 一つの主張ではない。",
        Some("Split it."),
        Some("Ana"),
        AT,
    ))?;
    let catalogue = af_sccg::built_in().map_err(|error| format!("{error:?}"))?;
    let pass = catalogue
        .review_profiles
        .iter()
        .find(|profile| profile.id == "claim_review")
        .and_then(|profile| profile.review_passes.last())
        .ok_or("no pass of a claim")?;
    done(core.mark_nothing_found("G5", Some(&pass.id), Some("Ana"), AT))?;
    done(core.ask_review(ReviewScope::Element, vec!["G3".to_owned()], Some("Ana"), AT))?;
    let first = proposed(&mut core, "G4", None)?;
    applied(core.accept_proposal(&first, None, Some("Ana"), AT))?;
    let second = proposed(&mut core, "G5", None)?;
    proposed(&mut core, "G3", Some(&second))?;

    let case = written(&mut core)?;
    let af_api::contract::ReviewWrite::Written {
        json,
        review_revision,
    } = core.write_review("reviewed.sacm.xmi", AT)
    else {
        return Err("the report is not written".to_owned());
    };
    let lines = case_lines(case.as_bytes())?;
    files.push(("reviewed.sacm.xmi".to_owned(), case));
    files.push(("reviewed.expected.txt".to_owned(), text(&lines)));
    files.push(("reviewed.review.json".to_owned(), json));
    files.push((
        "reviewed.review.expected.txt".to_owned(),
        text(&review_lines(&core)),
    ));

    core.mark_saved(core.revision(), AT);
    core.mark_review_saved(review_revision, AT);
    edited(&mut core)?;
    let RecoveryCopy::Keep { copy, .. } = core.recovery_copy("reviewed.sacm.xmi", AT) else {
        return Err("no recovery copy is made".to_owned());
    };
    let case = written(&mut core)?;
    files.push(("reviewed.recovery.txt".to_owned(), copy));
    files.push((
        "reviewed.recovery.review.expected.txt".to_owned(),
        text(&review_lines(&core)),
    ));
    files.push((
        "reviewed.recovery.expected.txt".to_owned(),
        text(&case_lines(case.as_bytes())?),
    ));
    Ok(())
}

/// The id of the pass of a claim that `CL.1` is in.
fn wording() -> Result<String, String> {
    let catalogue = af_sccg::built_in().map_err(|error| format!("{error:?}"))?;
    (catalogue.review_profiles.iter())
        .find(|profile| profile.id == "claim_review")
        .and_then(|profile| {
            (profile.review_passes.iter())
                .find(|pass| pass.guideline_ids.iter().any(|each| each == "CL.1"))
        })
        .map(|pass| pass.id.clone())
        .ok_or("no pass with CL.1".to_owned())
}

/// A finding of a person on `node`: its id.
fn found(core: &mut Core, node: &str, problem: &str) -> Result<String, String> {
    done(core.file_finding(node, &["CL.1".to_owned()], problem, None, Some("Ana"), AT))?;
    (core.review())
        .and_then(|review| review.findings.last().map(|finding| finding.id.clone()))
        .ok_or("no finding".to_owned())
}

/// The reference of the packet of `node`, read by an agent.
fn packet(core: &mut Core, node: &str) -> Result<String, String> {
    let request = Request::ReviewPacket(PacketRequest {
        node: node.to_owned(),
        intent: None,
        pass: None,
        passes_only: None,
    });
    match core.answer(request, context("s1")) {
        Ok(Answer::Packet(packet)) => Ok(packet.packet_ref),
        other => Err(format!("no packet: {other:?}")),
    }
}

/// An agent assesses two guidelines of `node`, one of which it cannot judge.
fn assessed(core: &mut Core, node: &str) -> Result<(), String> {
    let packet = packet(core, node)?;
    let each = |guideline: &str, code: &str, package: Option<&str>, reason: Option<&str>| {
        AssessGuideline {
            guideline: guideline.to_owned(),
            code: code.to_owned(),
            package: package.map(str::to_owned),
            reason: reason.map(str::to_owned),
        }
    };
    let request = Request::Assess(AssessRequest {
        packet,
        assessments: vec![
            each("CL.2", "no_finding", None, None),
            each(
                "CL.5",
                "cannot_judge",
                Some("DIRECT_CONTEXT"),
                Some("No context. 前提がない。"),
            ),
        ],
        reviewer: Some("Ana".to_owned()),
    });
    match core.answer(request, context("s1")) {
        Ok(Answer::Filed(_)) => Ok(()),
        other => Err(format!("not assessed: {other:?}")),
    }
}

/// An agent says that `finding`, on `node`, no longer applies.
fn no_longer(core: &mut Core, node: &str, finding: &str) -> Result<(), String> {
    let packet = packet(core, node)?;
    let request = Request::NoLongerApplies(NoLongerAppliesRequest {
        packet,
        pass: Some(wording()?),
        finding: finding.to_owned(),
        reason: format!("{finding}: {node} says it now. 今は書いてある。"),
        reviewer: Some("Ana".to_owned()),
    });
    match core.answer(request, context("s1")) {
        Ok(Answer::Filed(_)) => Ok(()),
        other => Err(format!("not said: {other:?}")),
    }
}

/// The case with a review of the kinds 0.11.0 was the first to write
/// (#1929): an agent's word that a finding no longer applies, one confirmed
/// alone and two together, one of an element changed since, and proposals that answer two findings each, one
/// accepted. Its recovery copy has a finding that was not saved.
fn answered(sample: &[u8], files: &mut Vec<File>) -> Result<(), String> {
    let mut core = opened(sample)?;
    let mut on_goal = Vec::new();
    for problem in [
        "Said.",
        "Confirmed.",
        "Together 1.",
        "Together 2.",
        "Open 1.",
        "Open 2.",
    ] {
        on_goal.push(found(&mut core, "G3", problem)?);
    }
    let repaired = [
        found(&mut core, "G4", "Repaired 1.")?,
        found(&mut core, "G4", "Repaired 2.")?,
    ];
    for finding in &on_goal[..4] {
        no_longer(&mut core, "G3", finding)?;
    }
    // Of G4 as it is before the proposal changes it: out of date once saved.
    let outdated = found(&mut core, "G4", "Said before the change.")?;
    no_longer(&mut core, "G4", &outdated)?;
    // Filed of G5 as it was and said of it as it is: current, though the
    // finding is not.
    let since = found(&mut core, "G5", "Said after a change.")?;
    applied(core.set_text("G5", TextField::Statement, "Stated again by Ana."))?;
    no_longer(&mut core, "G5", &since)?;
    assessed(&mut core, "G5")?;
    let read = |core: &Core, id: &str| {
        shown::shown(core, id)
            .map(|shown| FindingRead {
                id: id.to_owned(),
                shown,
            })
            .ok_or_else(|| format!("no {id}"))
    };
    let alone = read(&core, &on_goal[1])?;
    done(core.confirm_no_longer(&alone.id, &alone.shown, Some("Ana"), AT))?;
    let both = [read(&core, &on_goal[2])?, read(&core, &on_goal[3])?];
    done(core.confirm_together(&both, Some("Ana"), AT))?;
    let accepted = proposed_for(&mut core, "G4", None, &repaired)?;
    applied(core.accept_proposal(&accepted, Some("Repaired."), Some("Ana"), AT))?;
    proposed_for(&mut core, "G3", None, &on_goal[4..])?;

    let case = written(&mut core)?;
    let af_api::contract::ReviewWrite::Written {
        json,
        review_revision,
    } = core.write_review("answered.sacm.xmi", AT)
    else {
        return Err("the report is not written".to_owned());
    };
    let lines = case_lines(case.as_bytes())?;
    files.push(("answered.sacm.xmi".to_owned(), case));
    files.push(("answered.expected.txt".to_owned(), text(&lines)));
    files.push(("answered.review.json".to_owned(), json));
    files.push((
        "answered.review.expected.txt".to_owned(),
        text(&answer_lines(&core)),
    ));

    core.mark_saved(core.revision(), AT);
    core.mark_review_saved(review_revision, AT);
    found(&mut core, "G5", "Not saved.")?;
    let RecoveryCopy::Keep { copy, .. } = core.recovery_copy("answered.sacm.xmi", AT) else {
        return Err("no recovery copy is made".to_owned());
    };
    files.push(("answered.recovery.txt".to_owned(), copy));
    files.push((
        "answered.recovery.review.expected.txt".to_owned(),
        text(&answer_lines(&core)),
    ));
    Ok(())
}

pub fn text(lines: &[String]) -> String {
    lines.iter().map(|line| format!("{line}\n")).collect()
}

/// The files this build writes, made from the samples in `testdata`.
pub fn made(testdata: &std::path::Path) -> Result<Vec<File>, String> {
    let sample = |name: &str| {
        let path = testdata.join("sacm").join(format!("{name}.sacm.xmi"));
        std::fs::read(&path).map_err(|error| format!("{}: {error}", path.display()))
    };
    let mut files = Vec::new();
    for name in CASES {
        let case = (|| {
            let mut core = opened(&sample(name)?)?;
            edited(&mut core)?;
            written(&mut core)
        })()
        .map_err(|error| format!("{name}: {error}"))?;
        let lines = case_lines(case.as_bytes()).map_err(|error| format!("{name}: {error}"))?;
        files.push((format!("{name}.sacm.xmi"), case));
        files.push((format!("{name}.expected.txt"), text(&lines)));
    }
    reviewed(&sample(REVIEWED)?, &mut files)?;
    answered(&sample(REVIEWED)?, &mut files)?;
    Ok(files)
}
