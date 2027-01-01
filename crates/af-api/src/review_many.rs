//! Many nodes reviewed at a time (#1924, MF29): the packets of several
//! nodes in one answer, what they share given once, and their results
//! recorded in one call. Each packet is the one `review_packet` gives, made
//! by the same code, and each result passes the checks of `file_finding`
//! and `assess`.

use af_agent::{
    Answer, AssessGuidelines, GivenReview, KnownTexts, NodePacket, NodeReview, Of, Packets,
    PacketsRequest, RecordReviews, Recorded, RecordedNode, Refusal, SharedData, Skipped,
    SkippedNode, Warning, codes,
};
use af_sccg::catalogue::Catalogue;
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, HashSet};

use crate::Core;
use crate::agent::{Context, packet_guideline_fields, packet_node, pass_ids, refused, too_large};

/// The longest id of a node taken, and the most of an argument said again in
/// a refusal, in bytes: what an agent sends does not make an answer large.
const NODE_ID_MAX: usize = 1_000;
const ARGUMENT_SAID: usize = 200;

/// Room for what af-mcp puts around an answer it sends, in bytes: the
/// message's own fields and the id of the agent's request. Little, so that
/// hardly a node that would fit is passed over: an agent whose ids are longer
/// is told by af-mcp's own count that nothing was sent.
const AROUND_SENT: usize = 1024;

/// The field that names a shared element: none that a packet has of its own,
/// as a proposal's command in it names what it changes with `element`.
const SHARED_ELEMENT: &str = "shared_element";

/// What every packet says alike, whatever its profile.
const COMMON: [&str; 6] = [
    "schema_version",
    "when_unavailable",
    "when_partial",
    "availability_states",
    "review_pass_merge",
    "review_result",
];

/// The fields of a packet's `element` that hold other elements: the ends of
/// the lines its ACPs are on.
const OF_OTHERS: [&str; 1] = ["acp_of"];

/// A pre-check's fields that are the catalogue's, not the node's.
const PRECHECK_TEXTS: [&str; 5] = [
    "precheck_id",
    "display_name",
    "related_guideline_ids",
    "result_type",
    "interpretation",
];

/// One node's packet to send, whole.
struct Sent {
    node: String,
    packet: Value,
    reference: String,
}

impl Sent {
    fn profile(&self) -> &str {
        self.packet["profile"]["id"].as_str().unwrap_or_default()
    }
}

/// The nodes `review_packets` is asked for, and how many of the request have
/// no profile.
struct Wanted {
    nodes: Vec<String>,
    /// How many were passed over before in the case as it is: of the
    /// request's, the last of `nodes`, from the one asked for on, read again
    /// after the others, and not in `left`.
    before: usize,
    /// How many of `nodes` were not passed over before, the first.
    fresh: usize,
    no_profile: usize,
}

/// The active review request, and what is still to assess of it.
struct Pending {
    id: String,
    /// How many of its nodes have no profile.
    no_profile: usize,
    /// The nodes with something still to do, in the request's order.
    nodes: Vec<String>,
}

impl Core {
    /// `review_packets`: as many of the packets asked for as
    /// [`af_agent::PACKET_BYTES_MAX`] holds, in order. A node too large by
    /// itself is passed over, to be read a pass at a time; one that has no
    /// passes is given alone, as `review_packet` gives it, up to what af-mcp
    /// sends, and passed over beyond (#1995). Each call gives or passes over
    /// a node, so that a client asking for the next comes to an end.
    pub(crate) fn agent_packets(
        &mut self,
        of: Of,
        asked: PacketsRequest,
        context: &Context<'_>,
    ) -> Result<Answer, Refusal> {
        let catalogue = built_in()?;
        let have = known_profiles(catalogue, asked.have)?;
        self.of_request(asked.request.as_deref(), context)?;
        let wanted = self.packets_wanted(asked.nodes, asked.skipped_from, &of.state, context)?;
        self.not_stopped(context, &wanted.nodes)?;
        let current = self.filings(context);
        let intent = asked.intent.as_deref();
        let mut sent: Vec<Sent> = Vec::new();
        let mut skipped: Vec<Skipped> = Vec::new();
        let mut passed: Vec<String> = Vec::new();
        let mut done = 0;
        let answer = |sent: &[Sent], skipped: &[Skipped], done: usize| {
            answer_of(catalogue, of.clone(), sent, skipped, &have, &wanted, done)
        };
        let size_of = |sent: &[Sent], skipped: &[Skipped], done: usize| {
            text_sent(&Answer::Packets(Box::new(answer(sent, skipped, done)))).len()
        };
        for node in &wanted.nodes {
            let why = match self.packet_read(&of, node, intent, None, &current) {
                Err(refusal) if refusal.code == crate::REVIEW_UNAVAILABLE => return Err(refusal),
                Err(refusal) => refusal,
                // Nothing is filed from it, so it would be given for ever.
                Ok((packet, _)) if packet["status"] == "not_performed" => {
                    let reason = packet["reason"].as_str().unwrap_or_default().to_owned();
                    refused(codes::NOT_PERFORMED, vec![reason])
                }
                Ok((packet, reference)) => {
                    let last = Sent {
                        node: node.clone(),
                        packet,
                        reference,
                    };
                    sent.push(last);
                    if size_of(&sent, &skipped, done + 1) <= af_agent::PACKET_BYTES_MAX {
                        done += 1;
                        continue;
                    }
                    // Its own size, not that of what comes before it.
                    let last = &sent[sent.len() - 1..];
                    let text = text_sent(&Answer::Packets(Box::new(answer(last, &[], done + 1))));
                    let alone = text.len();
                    let passes = pass_ids(&sent[sent.len() - 1].packet);
                    let unsent = (passes.is_empty())
                        .then(|| over_what_is_sent(&text))
                        .flatten();
                    if let Some(refusal) = unsent {
                        sent.pop();
                        refusal
                    } else if alone <= af_agent::PACKET_BYTES_MAX || passes.is_empty() {
                        if sent.len() > 1 || !skipped.is_empty() {
                            sent.pop();
                        } else {
                            done += 1;
                        }
                        break;
                    } else {
                        sent.pop();
                        too_large(alone, passes)
                    }
                }
            };
            let before = skipped.clone();
            skip(&mut skipped, node, &why);
            if size_of(&sent, &skipped, done + 1) > af_agent::PACKET_BYTES_MAX
                && !(sent.is_empty() && before.is_empty())
            {
                skipped = before;
                break;
            }
            passed.push(node.clone());
            done += 1;
        }
        let mut answer = answer(&sent, &skipped, done);
        for each in &sent {
            self.packet_sent(&each.node, &each.packet);
        }
        let request = active_review(self.open.as_ref(), context).cloned();
        if let (Some(open), Some(request)) = (self.open.as_mut(), request) {
            let given = sent.iter().map(|each| each.node.as_str());
            (open.sessions.passed_over).keep(&request, &of.state, given, passed);
        }
        // Counted once this answer's are, whoever named them.
        let counted = self.request_counted(&of.state, context)?;
        answer.skipped_total = counted.map_or(0, |(_, skipped)| skipped);
        Ok(Answer::Packets(Box::new(answer)))
    }

    /// Whether the request the agent says it reviews is the active one: it
    /// may have been given its work before the user asked for something
    /// else (DL17's rule, as `review_request` has it).
    fn of_request(&self, named: Option<&str>, context: &Context<'_>) -> Result<(), Refusal> {
        let Some(named) = named else {
            return Ok(());
        };
        if context.mode != af_agent::modes::APPLICATION {
            return Err(refused(codes::ONLY_IN_APPLICATION, Vec::new()));
        }
        let open = self.open.as_ref();
        let active = active_review(open, context);
        if active.is_some_and(|request| request.id == named) {
            return Ok(());
        }
        let stopped = open.and_then(|open| open.sessions.cancelled.as_ref());
        if active.is_none() && stopped.is_some_and(|(id, _)| id == named) {
            return Err(refused(codes::REVIEW_STOPPED, vec![named.to_owned()]));
        }
        let mut arguments = vec![clipped(named)];
        arguments.extend(active.map(|request| request.id.clone()));
        Err(refused(codes::NOT_THE_LATEST_REQUEST, arguments))
    }

    /// The nodes named, refused where one is named twice: the list given
    /// again from `next` on would give it again. Without any, those of the
    /// active review request still to assess, which the session then has
    /// taken, as with `review_request` (RP8).
    fn packets_wanted(
        &mut self,
        named: Option<Vec<String>>,
        skipped_from: Option<String>,
        state: &str,
        context: &Context<'_>,
    ) -> Result<Wanted, Refusal> {
        if let Some(named) = named {
            let too_many = named.len() > af_agent::MAX_PACKET_NODES;
            if named.is_empty() || too_many {
                let count = too_many.then(|| named.len().to_string());
                let arguments = ["nodes".to_owned()].into_iter().chain(count).collect();
                return Err(refused(codes::ARGUMENT, arguments));
            }
            if named.iter().any(|node| node.len() > NODE_ID_MAX) {
                return Err(refused(codes::ARGUMENT, vec!["nodes".to_owned()]));
            }
            if skipped_from.is_some() {
                return Err(refused(codes::ARGUMENT, vec!["skipped_from".to_owned()]));
            }
            let mut seen = HashSet::new();
            if let Some(twice) = named.iter().find(|node| !seen.insert(node.as_str())) {
                let arguments = vec!["nodes".to_owned(), clipped(twice)];
                return Err(refused(codes::ARGUMENT, arguments));
            }
            let open = self.open.as_ref();
            return Ok(Wanted {
                fresh: named.len(),
                nodes: named,
                before: open.map_or(0, |open| open.sessions.passed_over.len()),
                no_profile: 0,
            });
        }
        self.not_stopped(context, &[])?;
        let Some(pending) = self.request_pending(context)? else {
            let stopped = (self.open.as_ref()).and_then(|open| open.sessions.cancelled.as_ref());
            return Err(match stopped {
                Some((id, _)) => refused(codes::REVIEW_STOPPED, vec![id.clone()]),
                None => refused(codes::ARGUMENT, vec!["nodes".to_owned()]),
            });
        };
        let Some(open) = self.open.as_mut() else {
            return Err(refused(codes::NO_CASE, Vec::new()));
        };
        // The place of each node in the request, to go on from one that may
        // be done by now.
        let from = match &skipped_from {
            None => 0,
            Some(from) => (open.review.active_request())
                .and_then(|request| request.nodes.iter().position(|node| node == from))
                .ok_or_else(|| {
                    refused(
                        codes::ARGUMENT,
                        vec!["skipped_from".to_owned(), clipped(from)],
                    )
                })?,
        };
        let later: HashSet<String> = (open.review.active_request())
            .into_iter()
            .flat_map(|request| request.nodes.iter().skip(from).cloned())
            .collect();
        let passed = &open.sessions.passed_over;
        let (before, mut nodes): (Vec<String>, Vec<String>) =
            (pending.nodes.into_iter()).partition(|node| passed.has(&pending.id, state, node));
        let fresh = nodes.len();
        nodes.extend(before.iter().filter(|node| later.contains(*node)).cloned());
        (open.sessions.taken).insert(context.session.to_owned(), pending.id);
        Ok(Wanted {
            nodes,
            before: before.len(),
            fresh,
            no_profile: pending.no_profile,
        })
    }

    /// The active review request, in the application, with what is still to
    /// assess of it. None for a challenge, which assesses nothing, and on a
    /// file, whose report's request is not the user's now (DL16).
    fn request_pending(&self, context: &Context<'_>) -> Result<Option<Pending>, Refusal> {
        let open = self.open.as_ref();
        let (Some(open), Some(request)) = (open, active_review(open, context)) else {
            return Ok(None);
        };
        let case = af_review::Case {
            document: open.session.document(),
            view: &open.view,
            catalogue: built_in()?,
        };
        let left = (open.review).unassessed(case, &request.nodes, |looked| {
            looked.since(case.view, request.at)
        });
        Ok(Some(Pending {
            id: request.id.clone(),
            no_profile: request.nodes.len().saturating_sub(left.len()),
            nodes: left
                .into_iter()
                .filter(|(_, left)| !left.is_empty())
                .map(|(node, _)| node)
                .collect(),
        }))
    }

    /// How many nodes of the active review request are still to give, and how
    /// many were passed over in the case as `state` names it and are not
    /// done; none where there is no such request. Both tools say these.
    fn request_counted(
        &self,
        state: &str,
        context: &Context<'_>,
    ) -> Result<Option<(u32, u32)>, Refusal> {
        let (Some(pending), Some(open)) = (self.request_pending(context)?, self.open.as_ref())
        else {
            return Ok(None);
        };
        let passed = &open.sessions.passed_over;
        let skipped = (pending.nodes.iter())
            .filter(|node| passed.has(&pending.id, state, node))
            .count();
        let left = pending.nodes.len() - skipped;
        Ok(Some((count_of(left), count_of(skipped))))
    }

    /// What of `node` is still to do in the review under way, its guidelines
    /// to assess and its prior findings to judge: since the active review
    /// request, of one of its nodes; otherwise by what this session filed
    /// and said (MF17), so that an earlier review's open finding is still to
    /// be cited, or said no longer to apply. A mark of a pass that holds one
    /// of `citing`, which findings about to be filed cite, says nothing:
    /// they take it away (PK7).
    fn unassessed(
        &self,
        node: &str,
        citing: &HashSet<String>,
        context: &Context<'_>,
    ) -> Result<af_review::Unassessed, Refusal> {
        let Some(open) = self.open.as_ref() else {
            return Err(refused(codes::NO_CASE, Vec::new()));
        };
        let case = af_review::Case {
            document: open.session.document(),
            view: &open.view,
            catalogue: built_in()?,
        };
        let since = active_review(Some(open), context)
            .filter(|request| request.nodes.iter().any(|each| each == node))
            .map(|request| request.at);
        let current = self.filings(context);
        let nodes = [node.to_owned()];
        let left = open.review.unassessed(case, &nodes, |looked| {
            if let af_review::Looked::Mark(mark) = looked
                && mark.is_of_any(case, citing)
            {
                return false;
            }
            match since {
                Some(since) => looked.since(case.view, since),
                None => match looked {
                    // An open challenge is of every review, as `since` has it.
                    af_review::Looked::Finding(finding) => {
                        current.findings.contains(&finding.id)
                            || finding.doubt.is_some() && finding.is_open_in(case.view)
                    }
                    af_review::Looked::Said(finding, at) => current.has_said(finding, at),
                    af_review::Looked::Mark(mark) => current.has_mark(mark),
                    af_review::Looked::Assessment(each) => current.has_assessment(each),
                },
            }
        });
        Ok(left
            .into_iter()
            .next()
            .map(|(_, left)| left)
            .unwrap_or_default())
    }

    /// `record_reviews`: each node's results from its own packet, whole or
    /// not at all, by the checks of `file_finding` and `assess`.
    pub(crate) fn agent_record(
        &mut self,
        of: Of,
        asked: RecordReviews,
        context: &Context<'_>,
        gate: &mut dyn FnMut(u32) -> Result<(), Refusal>,
    ) -> Result<Answer, Refusal> {
        built_in()?;
        self.of_request(asked.request.as_deref(), context)?;
        // Stopped for one node, the agent stops: nothing is recorded.
        let named: Vec<Option<String>> = (asked.reviews.iter())
            .map(|review| {
                let packet = match review {
                    GivenReview::Read(review) => Some(review.packet.as_str()),
                    GivenReview::Unread { packet, .. } => packet.as_deref(),
                };
                packet.and_then(|packet| packet_node(packet).into_iter().next())
            })
            .collect();
        let nodes: Vec<String> = named.iter().flatten().cloned().collect();
        self.not_stopped(context, &nodes)?;
        let reviewer = asked.reviewer.as_deref();
        let mut reviews = Vec::with_capacity(asked.reviews.len());
        for (review, node) in asked.reviews.into_iter().zip(named) {
            // Which of the two is meant is the agent's to say.
            let twice = (node.as_ref())
                .filter(|node| nodes.iter().filter(|each| each == node).count() > 1)
                .cloned();
            let recorded = match (review, twice) {
                (_, Some(node)) => Err(refused(codes::ARGUMENT, vec!["reviews".to_owned(), node])),
                (GivenReview::Unread { argument, .. }, None) => {
                    Err(refused(codes::ARGUMENT, vec![argument]))
                }
                (GivenReview::Read(review), None) => {
                    self.record_node(&of, review, reviewer, context, gate)
                }
            };
            reviews.push(match recorded {
                Ok(recorded) => recorded,
                Err(refusal) => RecordedNode {
                    node: node.map(|node| clipped(&node)),
                    refused: Some(Warning {
                        code: refusal.code,
                        arguments: refusal.arguments.iter().map(|each| clipped(each)).collect(),
                    }),
                    ..RecordedNode::default()
                },
            });
        }
        let mut recorded = Recorded {
            of,
            reviews,
            left: None,
            skipped_total: 0,
            warnings_left_out: 0,
        };
        if let Some((left, skipped)) = self.request_counted(&recorded.of.state, context)? {
            recorded.skipped_total = skipped;
            recorded.left = Some(left);
        }
        Ok(Answer::Recorded(within_size(recorded)))
    }

    /// Records one node: everything is checked before anything is filed, by
    /// the checks filing makes again (`may_file_by`, `may_assess_by`), and
    /// nothing filed here is what a later one is refused for: a guideline
    /// is given once. So nothing is refused after the first is filed.
    fn record_node(
        &mut self,
        of: &Of,
        review: NodeReview,
        reviewer: Option<&str>,
        context: &Context<'_>,
        gate: &mut dyn FnMut(u32) -> Result<(), Refusal>,
    ) -> Result<RecordedNode, Refusal> {
        let (node, packet) = self.packet_again(of, &review.packet, context.session)?;
        let mut contents = Vec::with_capacity(review.findings.len());
        for found in review.findings {
            contents.push(self.finding_checked(&node, &packet, found, context)?);
        }
        let cited: HashSet<String> = contents
            .iter()
            .flat_map(|content| content.guidelines.iter().cloned())
            .collect();
        let mut items = self.each_assessed(&node, review.assessments)?;
        if let Some(twice) = items.iter().find(|each| cited.contains(&each.guideline)) {
            return Err(refused(
                af_review::GUIDELINE_TWICE,
                vec![twice.guideline.clone()],
            ));
        }
        let others = review.others_no_finding == Some(true);
        // Nothing said of the node is refused as `assess` with nothing is.
        let nothing_said = contents.is_empty() && items.is_empty() && !others;
        if !items.is_empty() || nothing_said || others {
            let (Some(open), Ok(catalogue)) = (self.open.as_ref(), af_sccg::built_in()) else {
                return Err(refused(codes::NO_CASE, Vec::new()));
            };
            let case = af_review::Case {
                document: open.session.document(),
                view: &open.view,
                catalogue,
            };
            if others {
                // An open finding, an earlier review's too, is no
                // no_finding: its guideline stays in `unassessed`.
                let finding = open.review.found_of(case, &node);
                let given: HashSet<String> =
                    items.iter().map(|each| each.guideline.clone()).collect();
                items.extend(
                    self.unassessed(&node, &cited, context)?
                        .guidelines
                        .into_iter()
                        .filter(|id| {
                            !cited.contains(id) && !given.contains(id) && !finding.contains(id)
                        })
                        .map(|guideline| af_review::Assess {
                            guideline,
                            code: af_review::AssessmentCode::NoFinding.word().to_owned(),
                            ..af_review::Assess::default()
                        }),
                );
            }
            if !items.is_empty() || nothing_said {
                (open.review.may_assess_by(case, &node, &items))
                    .map_err(|refusal| Refusal::new(refusal.code, refusal.arguments))?;
            }
        }
        // The shell's last word, of all the node's findings at once (#1151).
        if !contents.is_empty() {
            gate(count_of(contents.len()))?;
        }
        let mut recorded = RecordedNode {
            node: Some(clipped(&node)),
            assessed: count_of(items.len()),
            ..RecordedNode::default()
        };
        for content in contents {
            let answer =
                self.finding_filed(of.clone(), &node, &packet, content, reviewer, context)?;
            if let Answer::Filed(filed) = answer {
                recorded.findings.extend(filed.finding);
                recorded.unmarked.extend(filed.unmarked);
                recorded.warnings.extend(filed.warnings);
            }
        }
        if !items.is_empty() {
            self.assessed(of.clone(), &node, &packet, &items, reviewer, context)?;
        }
        let left = self.unassessed(&node, &HashSet::new(), context)?;
        recorded.unassessed = left.guidelines;
        recorded.prior_findings = left.findings;
        Ok(recorded)
    }

    /// Each guideline of `assessments` on its own, as `assess` takes them.
    /// One the node does not have or given twice is refused first: a group's
    /// reason is then said again for no more guidelines than the node has.
    fn each_assessed(
        &self,
        node: &str,
        assessments: Vec<AssessGuidelines>,
    ) -> Result<Vec<af_review::Assess>, Refusal> {
        let Some(open) = self.open.as_ref() else {
            return Err(refused(codes::NO_CASE, Vec::new()));
        };
        let case = af_review::Case {
            document: open.session.document(),
            view: &open.view,
            catalogue: built_in()?,
        };
        let held = af_review::reviewed(case.view, node)
            .and_then(|node| af_sccg::role(case.view, node))
            .and_then(|role| af_sccg::profile_of(case.catalogue, role))
            .map_or(&[][..], |profile| &profile.guideline_ids);
        let mut seen: HashSet<&str> = HashSet::new();
        for each in &assessments {
            if each.guidelines.is_empty() {
                return Err(refused(codes::ARGUMENT, vec!["guidelines".to_owned()]));
            }
            for guideline in &each.guidelines {
                if !held.contains(guideline) {
                    // Refused as `assess` refuses it.
                    let alone = af_review::Assess {
                        guideline: guideline.clone(),
                        code: each.code.clone(),
                        ..af_review::Assess::default()
                    };
                    (open.review.may_assess_by(case, node, &[alone]))
                        .map_err(|refusal| Refusal::new(refusal.code, refusal.arguments))?;
                }
                if !seen.insert(guideline) {
                    return Err(refused(af_review::GUIDELINE_TWICE, vec![guideline.clone()]));
                }
            }
        }
        Ok(assessments
            .into_iter()
            .flat_map(|each| {
                let AssessGuidelines {
                    guidelines,
                    code,
                    package,
                    reason,
                } = each;
                guidelines
                    .into_iter()
                    .map(move |guideline| af_review::Assess {
                        guideline,
                        code: code.clone(),
                        package: package.clone(),
                        reason: reason.clone(),
                    })
            })
            .collect())
    }
}

/// The active review request in the application; none on a file, and none
/// for a challenge.
fn active_review<'a>(
    open: Option<&'a crate::Open>,
    context: &Context<'_>,
) -> Option<&'a af_review::Request> {
    open.filter(|_| context.mode == af_agent::modes::APPLICATION)?
        .review
        .active_request()
        .filter(|request| request.kind.is_review())
}

fn count_of(count: usize) -> u32 {
    u32::try_from(count).unwrap_or(u32::MAX)
}

/// The catalogue, or the refusal there is without it.
fn built_in() -> Result<&'static Catalogue, Refusal> {
    af_sccg::built_in().map_err(|_| refused(crate::REVIEW_UNAVAILABLE, Vec::new()))
}

/// The profiles whose texts the agent has, each one the catalogue has; none
/// where what it has is of another version of SCCG.
fn known_profiles(
    catalogue: &Catalogue,
    have: Option<KnownTexts>,
) -> Result<HashSet<String>, Refusal> {
    let Some(have) = have.filter(|have| have.sccg_version == catalogue.sccg_version) else {
        return Ok(HashSet::new());
    };
    for id in &have.profiles {
        if !catalogue.review_profiles.iter().any(|each| each.id == *id) {
            return Err(refused(
                codes::ARGUMENT,
                vec!["have".to_owned(), clipped(id)],
            ));
        }
    }
    Ok(have.profiles.into_iter().collect())
}

/// `text`, cut where it is longer than an answer says again, as JSON writes
/// it: a control character is six bytes there.
fn clipped(text: &str) -> String {
    let mut said = 0;
    let end = text.char_indices().find(|(_, each)| {
        said += match each {
            '"' | '\\' => 2,
            each if each.is_control() => 6,
            each => each.len_utf8(),
        };
        said > ARGUMENT_SAID
    });
    match end {
        Some((at, _)) => format!("{}...", &text[..at]),
        None => text.to_owned(),
    }
}

/// `answer` as it goes out: each code with its meaning beside it (MF15).
fn text_sent(answer: &Answer) -> String {
    let mut value = answer.to_value();
    af_agent::explain(&mut value);
    value.to_string()
}

/// Why `text`, an answer as [`text_sent`] gives it, cannot be sent, when
/// af-mcp would find it larger than [`af_agent::ANSWER_BYTES_MAX`] (MF30):
/// it sends an answer twice, as structured content and as text between
/// quotation marks. JSON has no control characters of its own, so in the
/// second only its quotation marks and backslashes are escaped, by a byte.
fn over_what_is_sent(text: &str) -> Option<Refusal> {
    let escaped = text.bytes().filter(|each| matches!(each, b'"' | b'\\'));
    let size = 2 * text.len() + escaped.count() + 2 + AROUND_SENT;
    (size > af_agent::ANSWER_BYTES_MAX).then(|| {
        refused(
            codes::ANSWER_TOO_LARGE,
            vec![size.to_string(), af_agent::ANSWER_BYTES_MAX.to_string()],
        )
    })
}

/// `recorded` within [`af_agent::PACKET_BYTES_MAX`]: without the warnings of
/// the last nodes, then without their prior findings, which it counts. The
/// rest is small: at most [`af_agent::MAX_REVIEWS`] nodes, each with ids and
/// texts of [`ARGUMENT_SAID`].
fn within_size(recorded: Recorded) -> Recorded {
    let mut answer = Answer::Recorded(recorded);
    while text_sent(&answer).len() > af_agent::PACKET_BYTES_MAX {
        let Answer::Recorded(recorded) = &mut answer else {
            break;
        };
        let mut last = recorded.reviews.iter_mut().rev();
        if let Some(last) = last.find(|each| !each.warnings.is_empty()) {
            recorded.warnings_left_out += count_of(last.warnings.len());
            last.warnings.clear();
            continue;
        }
        let mut last = recorded.reviews.iter_mut().rev();
        let Some(last) = last.find(|each| !each.prior_findings.is_empty()) else {
            break;
        };
        last.prior_findings_left_out = count_of(last.prior_findings.len());
        last.prior_findings.clear();
    }
    match answer {
        Answer::Recorded(recorded) => recorded,
        _ => unreachable!("made above"),
    }
}

/// Adds `node` to those skipped for `refusal`'s code.
fn skip(skipped: &mut Vec<Skipped>, node: &str, refusal: &Refusal) {
    let at = SkippedNode {
        node: node.to_owned(),
        arguments: refusal.arguments.iter().map(|each| clipped(each)).collect(),
    };
    match skipped.iter_mut().find(|each| each.code == refusal.code) {
        Some(same) => same.nodes.push(at),
        None => skipped.push(Skipped {
            code: refusal.code.clone(),
            nodes: vec![at],
        }),
    }
}

/// The answer that gives `sent` and `skipped`, the first `done` of the nodes
/// wanted.
fn answer_of(
    catalogue: &Catalogue,
    of: Of,
    sent: &[Sent],
    skipped: &[Skipped],
    have: &HashSet<String>,
    wanted: &Wanted,
    done: usize,
) -> Packets {
    let shared = SharedData {
        elements: shared_elements(sent),
        terms: shared_terms(sent),
        packages: empty_packages(sent),
    };
    let left = wanted.fresh.saturating_sub(done);
    let next = wanted.nodes.get(done).cloned();
    let (next, next_skipped) = match left {
        0 => (None, next),
        _ => (next, None),
    };
    Packets {
        of,
        sccg_version: catalogue.sccg_version.clone(),
        catalogue: catalogue_texts(catalogue, sent, have),
        nodes: (sent.iter())
            .map(|each| node_packet(catalogue, each, &shared))
            .collect(),
        shared,
        skipped: skipped.to_vec(),
        // As large as it can be while the answer's size is taken.
        skipped_total: count_of(wanted.nodes.len() + wanted.before),
        next_skipped,
        no_profile: count_of(wanted.no_profile),
        left: count_of(left),
        next,
    }
}

/// `value` without its fields that are null.
fn said(value: &Value) -> Map<String, Value> {
    value
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(_, value)| !value.is_null())
        .map(|(name, value)| (name.clone(), value.clone()))
        .collect()
}

fn items(value: &Value) -> impl Iterator<Item = &Value> {
    value.as_array().into_iter().flatten()
}

/// The catalogue's texts for the profiles of `sent` that the agent does not
/// have, each once (MF14's fields of a guideline); none for no such profile.
fn catalogue_texts(catalogue: &Catalogue, sent: &[Sent], have: &HashSet<String>) -> Option<Value> {
    let given = |id: &str| -> Vec<&str> {
        (catalogue.review_profiles.iter())
            .filter(|profile| profile.id == id)
            .flat_map(|profile| profile.guideline_ids.iter().map(String::as_str))
            .collect()
    };
    let known: HashSet<&str> = have.iter().flat_map(|id| given(id)).collect();
    let mut profiles = Map::new();
    let mut guidelines: BTreeMap<usize, Value> = BTreeMap::new();
    let mut prechecks: Vec<Value> = Vec::new();
    for each in sent.iter().filter(|each| !have.contains(each.profile())) {
        let packet = &each.packet;
        if profiles.contains_key(each.profile()) {
            continue;
        }
        let profile = (catalogue.review_profiles.iter()).find(|one| one.id == each.profile())?;
        for guideline in items(&packet["guidelines"]) {
            let id = guideline["id"].as_str().unwrap_or_default();
            let place = catalogue.guidelines.iter().position(|one| one.id == id);
            if let Some(place) = place.filter(|_| !known.contains(id)) {
                guidelines.insert(place, guideline.clone());
            }
        }
        for precheck in items(&packet["prechecks"]) {
            let texts: Map<String, Value> = PRECHECK_TEXTS
                .iter()
                .map(|name| ((*name).to_owned(), precheck[*name].clone()))
                .collect();
            let texts = Value::Object(texts);
            if !prechecks.contains(&texts) {
                prechecks.push(texts);
            }
        }
        let packages: Vec<Value> = (profile.required_data.iter())
            .map(|id| (id, true))
            .chain(profile.optional_data.iter().map(|id| (id, false)))
            .map(|(id, required)| {
                let mut package = json!({ "id": id, "required": required });
                if let Some(absent) = when_absent(profile, id) {
                    package["when_absent"] = absent;
                }
                package
            })
            .collect();
        profiles.insert(
            each.profile().to_owned(),
            json!({
                "profile": packet["profile"],
                "passes": packet["passes"],
                "guideline_ids": given(each.profile()),
                "data_packages": packages,
            }),
        );
    }
    if profiles.is_empty() {
        return None;
    }
    let mut texts = json!({
        "profiles": profiles,
        "guidelines": guidelines.into_values().collect::<Vec<_>>(),
        "guideline_fields": packet_guideline_fields(),
        "prechecks": prechecks,
    });
    if let Some(first) = sent.first().filter(|_| have.is_empty()) {
        for name in COMMON {
            texts[name] = first.packet[name].clone();
        }
    }
    Some(texts)
}

/// What the profile says of its package `id` with nothing in it.
fn when_absent(profile: &af_sccg::catalogue::Profile, id: &str) -> Option<Value> {
    (profile.when_absent.iter())
        .find(|absent| absent.id == id)
        .map(|absent| json!(absent))
}

/// Whether a package holds nothing, so that its id says it all.
fn holds_nothing(package: &Value) -> bool {
    package["state"] == "empty" || package["state"] == "not_implemented"
}

/// What a package says beside what its profile does: its id, state, data and
/// reason.
fn package_said(package: &Value) -> Map<String, Value> {
    let mut own = said(package);
    own.remove("required");
    own.remove("when_absent");
    own
}

/// The packages of `sent` with nothing in them, by id: one of each, as an
/// empty one is the same for every node.
fn empty_packages(sent: &[Sent]) -> Map<String, Value> {
    let mut empty = Map::new();
    for package in sent
        .iter()
        .flat_map(|each| items(&each.packet["data_packages"]))
        .filter(|package| holds_nothing(package))
    {
        let id = package["id"].as_str().unwrap_or_default();
        if !empty.contains_key(id) {
            empty.insert(id.to_owned(), Value::Object(package_said(package)));
        }
    }
    empty
}

/// What of a node's packet may be shared: the data of its packages, but for
/// the node itself, whose own text stays where it is judged, and what its
/// element says of others.
fn shareable(packet: &Value) -> impl Iterator<Item = &Value> {
    items(&packet["data_packages"])
        .filter_map(|package| package["data"].as_object())
        .flat_map(|data| data.values())
        .chain(
            OF_OTHERS
                .iter()
                .filter_map(|name| packet["element"].get(*name)),
        )
}

/// Calls `found` on each object in `value`, itself among them.
fn each_object<'v>(value: &'v Value, found: &mut impl FnMut(&'v Map<String, Value>)) {
    match value {
        Value::Object(object) => {
            found(object);
            object.values().for_each(|each| each_object(each, found));
        }
        Value::Array(values) => values.iter().for_each(|each| each_object(each, found)),
        _ => {}
    }
}

/// An element as a package lists it: with its id and its text.
fn element_id(object: &Map<String, Value>) -> Option<&str> {
    object.get("text")?.as_str()?;
    object.get("element_id")?.as_str()
}

/// The elements that `sent` names more than once, by id, each with the
/// fields it has at every place, its text among them.
fn shared_elements(sent: &[Sent]) -> Map<String, Value> {
    let mut alike: BTreeMap<&str, (usize, Map<String, Value>)> = BTreeMap::new();
    for value in sent.iter().flat_map(|each| shareable(&each.packet)) {
        each_object(value, &mut |object| {
            let Some(id) = element_id(object) else {
                return;
            };
            match alike.get_mut(id) {
                Some((count, fields)) => {
                    *count += 1;
                    fields.retain(|name, value| object.get(name) == Some(value));
                }
                None => {
                    alike.insert(id, (1, object.clone()));
                }
            }
        });
    }
    alike
        .into_iter()
        .filter(|(_, (count, fields))| *count > 1 && fields.contains_key("text"))
        .map(|(id, (_, fields))| (id.to_owned(), Value::Object(fields)))
        .collect()
}

/// A glossary term as a package lists it.
fn term_of(object: &Map<String, Value>) -> Option<&str> {
    object.get("definition")?;
    object.get("term")?.as_str()
}

/// The glossary terms that `sent` holds more than once, by the term. A term
/// with two definitions is shared as it is first met.
fn shared_terms(sent: &[Sent]) -> Vec<Value> {
    let mut alike: BTreeMap<&str, (usize, &Map<String, Value>)> = BTreeMap::new();
    for value in sent.iter().flat_map(|each| shareable(&each.packet)) {
        each_object(value, &mut |object| {
            if let Some(term) = term_of(object) {
                let (count, first) = alike.entry(term).or_insert((0, object));
                if *first == object {
                    *count += 1;
                }
            }
        });
    }
    alike
        .into_iter()
        .filter(|(_, (count, _))| *count > 1)
        .map(|(_, (_, object))| Value::Object(object.clone()))
        .collect()
}

/// `value` with what `shared` holds of it named instead of repeated.
fn named(value: &Value, shared: &SharedData) -> Value {
    match value {
        Value::Array(values) => values.iter().map(|each| named(each, shared)).collect(),
        Value::Object(object) => {
            if let Some(term) = term_of(object)
                && (shared.terms.iter()).any(|each| each.as_object() == Some(object))
            {
                return json!(term);
            }
            let alike =
                element_id(object).and_then(|id| Some((id, shared.elements.get(id)?.as_object()?)));
            let mut own: Map<String, Value> = object
                .iter()
                .filter(|(name, _)| !alike.is_some_and(|(_, alike)| alike.contains_key(*name)))
                .map(|(name, value)| (name.clone(), named(value, shared)))
                .collect();
            if let Some((id, _)) = alike {
                own.insert(SHARED_ELEMENT.to_owned(), json!(id));
            }
            Value::Object(own)
        }
        other => other.clone(),
    }
}

/// One node's own part of its packet.
fn node_packet(catalogue: &Catalogue, sent: &Sent, shared: &SharedData) -> NodePacket {
    let packet = &sent.packet;
    let profile = (catalogue.review_profiles.iter()).find(|one| one.id == sent.profile());
    let data_packages = items(&packet["data_packages"])
        .map(|package| {
            let id = package["id"].as_str().unwrap_or_default();
            let mut own = package_said(package);
            // What the profile says of the package is said again only where
            // this one differs, such as the user's own intent.
            let required =
                profile.is_some_and(|one| one.required_data.iter().any(|each| each == id));
            let listed = required
                || profile.is_some_and(|one| one.optional_data.iter().any(|each| each == id));
            let as_profile = listed && package["required"] == required;
            let absent = profile
                .and_then(|one| when_absent(one, id))
                .filter(|_| holds_nothing(package))
                .unwrap_or_default();
            let as_absent = package["when_absent"] == absent;
            if as_profile
                && as_absent
                && holds_nothing(package)
                && shared.packages.get(id).and_then(Value::as_object) == Some(&own)
            {
                return json!(id);
            }
            if !as_profile {
                own.insert("required".to_owned(), package["required"].clone());
            }
            if !as_absent {
                own.insert("when_absent".to_owned(), package["when_absent"].clone());
            }
            if let Some(Value::Object(data)) = own.get_mut("data") {
                for value in data.values_mut() {
                    *value = named(value, shared);
                }
            }
            Value::Object(own)
        })
        .collect();
    let mut element = packet["element"].clone();
    for name in OF_OTHERS {
        if let Some(others) = element.get_mut(name) {
            *others = named(others, shared);
        }
    }
    let prechecks = items(&packet["prechecks"])
        .map(|precheck| {
            let mut own = json!({
                "precheck_id": precheck["precheck_id"],
                "result": precheck["result"],
            });
            if items(&precheck["missing_fields"]).next().is_some() {
                own["missing_fields"] = precheck["missing_fields"].clone();
            }
            own
        })
        .collect();
    NodePacket {
        packet_ref: sent.reference.clone(),
        profile: sent.profile().to_owned(),
        element,
        data_packages,
        prechecks,
    }
}

#[cfg(test)]
mod tests {
    use crate::agent::PassedOver;
    use af_review::{Request, RequestKind, RequestScope, RequestStatus};

    #[test]
    fn only_the_active_requests_nodes_are_remembered() {
        let request = |id: &str| Request {
            id: id.to_owned(),
            scope: RequestScope::Element,
            nodes: vec!["G1".to_owned(), "G2".to_owned()],
            by: None,
            at: 0.0,
            status: RequestStatus::Active,
            kind: RequestKind::Review,
        };
        let mut passed = PassedOver::default();
        let of = |nodes: &[&str]| nodes.iter().map(|each| (*each).to_owned()).collect();
        let none = std::iter::empty;
        passed.keep(
            &request("R1"),
            "s1",
            none(),
            of(&["G1", "G2", "no such node"]),
        );
        assert!(passed.has("R1", "s1", "G1") && passed.has("R1", "s1", "G2"));
        // An agent can name anything: it is not kept.
        assert!(!passed.has("R1", "s1", "no such node"));
        // Given meanwhile, or of another state or request: not passed over.
        passed.keep(&request("R1"), "s1", ["G1"].into_iter(), Vec::new());
        assert!(!passed.has("R1", "s1", "G1") && passed.has("R1", "s1", "G2"));
        assert!(!passed.has("R1", "s2", "G2") && !passed.has("R2", "s1", "G2"));
        passed.keep(&request("R2"), "s1", none(), Vec::new());
        assert!(!passed.has("R2", "s1", "G2"));
    }
}
