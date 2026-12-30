//! Many nodes reviewed at a time (#1924, MF29): the packets of several
//! nodes in one answer, what they share given once, and their results
//! recorded in one call. Each packet is the one `review_packet` gives, made
//! by the same code, and each result passes the checks of `file_finding`
//! and `assess`.

use af_agent::{
    Answer, NodePacket, NodeReview, Of, Packets, PacketsRequest, RecordReviews, Recorded,
    RecordedNode, Refusal, SharedData, Skipped, SkippedNode, Warning, codes,
};
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, HashSet};

use crate::Core;
use crate::agent::{
    Context, asked_to_assess, packet_guideline_fields, packet_node, pass_ids, refused, too_large,
};

/// What every packet says alike, whatever its profile.
const COMMON: [&str; 7] = [
    "sccg_version",
    "schema_version",
    "when_unavailable",
    "when_partial",
    "availability_states",
    "review_pass_merge",
    "review_result",
];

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
    no_profile: usize,
}

impl Core {
    /// `review_packets`: as many of the packets asked for as
    /// [`af_agent::PACKET_BYTES_MAX`] holds, in order. The first is given
    /// whatever its size where it has no pass to ask for alone, so that each
    /// call gives or skips a node.
    pub(crate) fn agent_packets(
        &mut self,
        of: Of,
        asked: PacketsRequest,
        context: &Context<'_>,
    ) -> Result<Answer, Refusal> {
        let wanted = self.packets_wanted(asked.nodes, context)?;
        self.not_stopped(context, &wanted.nodes)?;
        let have = known_profiles(asked.have.unwrap_or_default())?;
        let current = self.filings(context);
        let intent = asked.intent.as_deref();
        let mut sent: Vec<Sent> = Vec::new();
        let mut skipped: Vec<Skipped> = Vec::new();
        let mut done = 0;
        let size_of = |sent: &[Sent], skipped: &[Skipped], done: usize| {
            let answer = answer_of(of.clone(), sent, skipped, &have, &wanted, done);
            let mut value = Answer::Packets(Box::new(answer)).to_value();
            // As it goes out: each code with its meaning beside it (MF15).
            af_agent::explain(&mut value);
            value.to_string().len()
        };
        for node in &wanted.nodes {
            let (packet, reference) = match self.packet_read(&of, node, intent, None, &current) {
                Ok(read) => read,
                Err(refusal) => {
                    skip(&mut skipped, node, refusal);
                    done += 1;
                    continue;
                }
            };
            // Nothing is filed from it, so it would be given again for ever.
            if packet["status"] == "not_performed" {
                let reason = packet["reason"].as_str().unwrap_or_default().to_owned();
                skip(
                    &mut skipped,
                    node,
                    refused(codes::NOT_PERFORMED, vec![reason]),
                );
                done += 1;
                continue;
            }
            sent.push(Sent {
                node: node.clone(),
                packet,
                reference,
            });
            let size = size_of(&sent, &skipped, done + 1);
            if size > af_agent::PACKET_BYTES_MAX {
                if sent.len() > 1 {
                    sent.pop();
                    break;
                }
                let passes = pass_ids(&sent[0].packet);
                done += 1;
                if passes.len() > 1 {
                    sent.clear();
                    skip(&mut skipped, node, too_large(size, passes));
                    continue;
                }
                break;
            }
            done += 1;
        }
        for each in &sent {
            self.packet_sent(&each.node, &each.packet);
        }
        Ok(Answer::Packets(Box::new(answer_of(
            of, &sent, &skipped, &have, &wanted, done,
        ))))
    }

    /// The nodes named, each once; without any, those of the active review
    /// request not yet assessed in full since it was asked, which the
    /// session then has taken, as with `review_request` (RP8).
    fn packets_wanted(
        &mut self,
        named: Option<Vec<String>>,
        context: &Context<'_>,
    ) -> Result<Wanted, Refusal> {
        if let Some(named) = named {
            let mut seen = HashSet::new();
            let nodes: Vec<String> = named
                .into_iter()
                .filter(|node| seen.insert(node.clone()))
                .collect();
            if nodes.is_empty() {
                return Err(refused(codes::ARGUMENT, vec!["nodes".to_owned()]));
            }
            return Ok(Wanted {
                nodes,
                no_profile: 0,
            });
        }
        self.not_stopped(context, &[])?;
        let Some((id, count, pending)) = self.request_pending(context) else {
            let stopped = (self.open.as_ref()).and_then(|open| open.sessions.cancelled.as_ref());
            return Err(match stopped {
                Some((id, _)) => refused(codes::REVIEW_STOPPED, vec![id.clone()]),
                None => refused(codes::ARGUMENT, vec!["nodes".to_owned()]),
            });
        };
        if let Some(open) = self.open.as_mut() {
            (open.sessions.taken).insert(context.session.to_owned(), id);
        }
        let no_profile = count.saturating_sub(pending.len());
        Ok(Wanted {
            nodes: pending
                .into_iter()
                .filter(|(_, left)| !left.is_empty())
                .map(|(node, _)| node)
                .collect(),
            no_profile,
        })
    }

    /// The active review request, in the application: its id, how many nodes
    /// it is of, and what is unassessed since it was asked of each that has a
    /// profile. None for a challenge, which assesses nothing, and on a file,
    /// whose report's request is not the user's now (DL16).
    #[allow(clippy::type_complexity)]
    fn request_pending(
        &self,
        context: &Context<'_>,
    ) -> Option<(String, usize, Vec<(String, Vec<String>)>)> {
        let open = self.open.as_ref()?;
        let request = (open.review.active_request())
            .filter(|request| request.kind.is_review())
            .filter(|_| context.mode == af_agent::modes::APPLICATION)?;
        let case = af_review::Case {
            document: open.session.document(),
            view: &open.view,
            catalogue: af_sccg::built_in().ok()?,
        };
        let since = request.at;
        let pending = (open.review).unassessed(case, &request.nodes, |looked| looked.since(since));
        Some((request.id.clone(), request.nodes.len(), pending))
    }

    /// The guidelines of `node` not looked at in the review under way: since
    /// the active review request, of one of its nodes; otherwise by what
    /// this session filed (MF17), an open finding counting as looked at.
    fn unassessed(&self, node: &str, context: &Context<'_>) -> Vec<String> {
        let (Some(open), Ok(catalogue)) = (self.open.as_ref(), af_sccg::built_in()) else {
            return Vec::new();
        };
        let case = af_review::Case {
            document: open.session.document(),
            view: &open.view,
            catalogue,
        };
        let since = (open.review.active_request())
            .filter(|request| request.kind.is_review())
            .filter(|_| context.mode == af_agent::modes::APPLICATION)
            .filter(|request| request.nodes.iter().any(|each| each == node))
            .map(|request| request.at);
        let current = self.filings(context);
        let nodes = [node.to_owned()];
        let left = open.review.unassessed(case, &nodes, |looked| match since {
            Some(since) => looked.since(since),
            None => match looked {
                af_review::Looked::Finding(finding) => finding.is_open_in(case.view),
                af_review::Looked::Mark(mark) => current.has_mark(mark),
                af_review::Looked::Assessment(each) => current.has_assessment(each),
            },
        });
        left.into_iter()
            .next()
            .map(|(_, left)| left)
            .unwrap_or_default()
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
        // Stopped for one node, the agent stops: nothing is recorded.
        let nodes: Vec<String> = (asked.reviews.iter())
            .flat_map(|review| packet_node(&review.packet))
            .collect();
        self.not_stopped(context, &nodes)?;
        let reviewer = asked.reviewer.as_deref();
        let mut reviews = Vec::with_capacity(asked.reviews.len());
        for review in asked.reviews {
            let node = packet_node(&review.packet).into_iter().next();
            let recorded = self.record_node(&of, review, reviewer, context, gate);
            reviews.push(match recorded {
                Ok(recorded) => recorded,
                Err(refusal) => RecordedNode {
                    node,
                    refused: Some(Warning {
                        code: refusal.code,
                        arguments: refusal.arguments,
                    }),
                    ..RecordedNode::default()
                },
            });
        }
        let left = self.request_pending(context).map(|(_, _, pending)| {
            count_of(pending.iter().filter(|(_, left)| !left.is_empty()).count())
        });
        Ok(Answer::Recorded(Recorded { of, reviews, left }))
    }

    /// Records one node: everything is checked before anything is filed.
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
        let mut items = asked_to_assess(review.assessments);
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
                let finding = open_findings(&open.review, case, &node);
                let given: HashSet<String> =
                    items.iter().map(|each| each.guideline.clone()).collect();
                items.extend(
                    self.unassessed(&node, context)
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
            node: Some(node.clone()),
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
        recorded.unassessed = self.unassessed(&node, context);
        Ok(recorded)
    }
}

fn count_of(count: usize) -> u32 {
    u32::try_from(count).unwrap_or(u32::MAX)
}

/// The guidelines of `node` an open finding is the assessment of.
fn open_findings(
    review: &af_review::Review,
    case: af_review::Case<'_>,
    node: &str,
) -> HashSet<String> {
    review
        .findings()
        .iter()
        .filter(|finding| finding.node == node && finding.is_open_in(case.view))
        .flat_map(|finding| finding.guidelines.iter().cloned())
        .collect()
}

/// The profiles the agent says it has, each one the catalogue has.
fn known_profiles(have: Vec<String>) -> Result<HashSet<String>, Refusal> {
    let catalogue =
        af_sccg::built_in().map_err(|_| refused(crate::REVIEW_UNAVAILABLE, Vec::new()))?;
    for id in &have {
        if !catalogue.review_profiles.iter().any(|each| each.id == *id) {
            return Err(refused(
                codes::ARGUMENT,
                vec!["have".to_owned(), id.clone()],
            ));
        }
    }
    Ok(have.into_iter().collect())
}

/// Adds `node` to those skipped for `refusal`'s code.
fn skip(skipped: &mut Vec<Skipped>, node: &str, refusal: Refusal) {
    let at = SkippedNode {
        node: node.to_owned(),
        arguments: refusal.arguments,
    };
    match skipped.iter_mut().find(|each| each.code == refusal.code) {
        Some(same) => same.nodes.push(at),
        None => skipped.push(Skipped {
            code: refusal.code,
            nodes: vec![at],
        }),
    }
}

/// The answer that gives `sent` and `skipped`, the first `done` of the nodes
/// wanted.
fn answer_of(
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
    Packets {
        of,
        catalogue: catalogue_texts(sent, have),
        nodes: sent.iter().map(|each| node_packet(each, &shared)).collect(),
        shared,
        skipped: skipped.to_vec(),
        no_profile: count_of(wanted.no_profile),
        left: count_of(wanted.nodes.len().saturating_sub(done)),
        next: wanted.nodes.get(done).cloned(),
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
fn catalogue_texts(sent: &[Sent], have: &HashSet<String>) -> Option<Value> {
    let catalogue = af_sccg::built_in().ok()?;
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
/// the node itself, whose own text stays where it is judged, and the ends of
/// the lines its ACPs are on.
fn shareable(packet: &Value) -> impl Iterator<Item = &Value> {
    items(&packet["data_packages"])
        .filter_map(|package| package["data"].as_object())
        .flat_map(|data| data.values())
        .chain(packet["element"].get("acp_of"))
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
                own.insert("element".to_owned(), json!(id));
            }
            Value::Object(own)
        }
        other => other.clone(),
    }
}

/// One node's own part of its packet.
fn node_packet(sent: &Sent, shared: &SharedData) -> NodePacket {
    let packet = &sent.packet;
    let profile = af_sccg::built_in().ok().and_then(|catalogue| {
        (catalogue.review_profiles.iter()).find(|one| one.id == sent.profile())
    });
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
    if let Some(ends) = element.get_mut("acp_of") {
        *ends = named(ends, shared);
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
