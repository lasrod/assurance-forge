//! The recovery copy's envelope (plan decision R1): the document as SACM 2.3
//! XMI, with what tells it from a copy of another file's content.
//!
//! The core makes and reads it; the shells keep its bytes and do not read
//! them. It is JSON, one file, so it cannot be half new.

use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};

/// What names the format, so another JSON file is not taken for a copy.
const FORMAT: &str = "assurance-forge-recovery";
/// The versions this core writes and reads. A copy of a later one is set
/// aside, not read wrongly (R7). Version 2 carries the review's findings
/// (FI12 of "Review findings" in `ARCHITECTURE.md`), version 3 a review
/// with proposals (PP11 of `ARCHITECTURE.md`), version 4 a review with
/// marks of passes that found nothing (PK8 of
/// "Review packets" in `ARCHITECTURE.md`), version 5 a proposal accepted
/// or rejected, with who decided as `decidedBy` (PP11), version 6 a
/// proposal built on another, with its `after` (AU4), version 7 the
/// user's review requests (DL16), version 8 a finding an agent said still
/// applies, with its `stillApplies` (MF18), version 9 a new pattern
/// proposed, with its `pattern` (TP18 b; pattern templates plan, T8),
/// version 10 a use of a pattern that answers a choice, with usePattern's
/// `choices` (T9), version 11 why a proposal is proposed, with its `why`
/// (AU8), version 12 the linked files read beside the case, and those a
/// proposal was made with, with the digests of their bytes (`linked`;
/// module files plan SF6), version 13 a review with challenges (a
/// request's `kind`, a finding's `doubt`, a challenge's `outcome`, the nodes
/// `challenged` with nothing found; the challenge round, CR3 to CR7), version
/// 14 a finding its reviewer amended or withdrew (its `amended`, the status
/// `withdrawn`; #997), version 15 a finding an agent said no longer applies,
/// with its `noLongerApplies` (#832), version 16 a refuted challenge also
/// recorded in the case, with the counter goals its outcome names (CR8),
/// version 17 the guidelines assessed one by one, with their codes (its
/// `assessments`; D3 of the SCCG 0.12 plan); a copy
/// is written as the earliest version that holds it, so a build before what
/// it holds reads it, and one that would lose it sets it aside.
const VERSION: u32 = 1;
const VERSION_REVIEW: u32 = 2;
const VERSION_PROPOSALS: u32 = 3;
const VERSION_MARKS: u32 = 4;
const VERSION_DECIDED: u32 = 5;
const VERSION_CHAINED: u32 = 6;
const VERSION_REQUESTS: u32 = 7;
const VERSION_CITED: u32 = 8;
const VERSION_PATTERN: u32 = 9;
const VERSION_CHOICES: u32 = 10;
const VERSION_WHY: u32 = 11;
const VERSION_LINKED: u32 = 12;
const VERSION_CHALLENGES: u32 = 13;
const VERSION_AMENDED: u32 = 14;
const VERSION_NO_LONGER: u32 = 15;
const VERSION_REFUTED: u32 = 16;
const VERSION_ASSESSED: u32 = 17;

/// A recovery copy, as it is kept.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Envelope {
    format: String,
    version: u32,
    /// The file's name, as the page shows it.
    pub(crate) name: String,
    /// A digest of what the file held when these changes began (R6).
    pub(crate) base: String,
    /// When the copy was written, in milliseconds since 1970.
    pub(crate) written_at: f64,
    /// The document, by the checked write (S1).
    pub(crate) xmi: String,
    /// The review, in a version 2 to 17 copy.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) review: Option<af_review::Review>,
    /// The linked files read beside the case when the copy was made, with
    /// their digests, in a version 12 copy (SF6).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) linked: Vec<af_review::LinkedDigest>,
}

impl Envelope {
    pub(crate) fn new(
        name: &str,
        base: &str,
        written_at: f64,
        xmi: String,
        review: Option<af_review::Review>,
        linked: Vec<af_review::LinkedDigest>,
    ) -> Self {
        Self {
            format: FORMAT.to_owned(),
            version: match &review {
                Some(review) if review.holds_assessments() => VERSION_ASSESSED,
                Some(review) if review.holds_refutations_recorded() => VERSION_REFUTED,
                Some(review) if review.holds_no_longer_applies() => VERSION_NO_LONGER,
                Some(review) if review.holds_amendments() => VERSION_AMENDED,
                Some(review) if review.holds_challenges() => VERSION_CHALLENGES,
                _ if !linked.is_empty() => VERSION_LINKED,
                Some(review) if linked_with(review) => VERSION_LINKED,
                Some(review) if why(review) => VERSION_WHY,
                Some(review) if chosen(review) => VERSION_CHOICES,
                Some(review) if patterned(review) => VERSION_PATTERN,
                Some(review) if cited(review) => VERSION_CITED,
                Some(review) if !review.requests().is_empty() => VERSION_REQUESTS,
                Some(review) if chained(review) => VERSION_CHAINED,
                Some(review) if decided(review) => VERSION_DECIDED,
                Some(review) if !review.marks().is_empty() => VERSION_MARKS,
                Some(review) if !review.proposals().is_empty() => VERSION_PROPOSALS,
                Some(_) => VERSION_REVIEW,
                None => VERSION,
            },
            name: name.to_owned(),
            base: base.to_owned(),
            written_at,
            xmi,
            review,
            linked,
        }
    }

    /// The bytes kept.
    pub(crate) fn to_json(&self) -> Option<String> {
        serde_json::to_string(self).ok()
    }

    /// The envelope in `bytes`, if they are one of this version. No key is
    /// given twice in it, but one: a version 3 or 4 copy, written before
    /// version 5, holds `by` twice in each proposal decided (PP11).
    pub(crate) fn read(bytes: &[u8]) -> Option<Self> {
        let Raw::Object(fields) = serde_json::from_slice::<Raw>(bytes).ok()? else {
            return None;
        };
        let version = fields
            .iter()
            .find_map(|(key, value)| match (key.as_str(), value) {
                ("version", Raw::Value(version)) => version.as_u64(),
                _ => None,
            });
        let before_five = version == Some(u64::from(VERSION_PROPOSALS))
            || version == Some(u64::from(VERSION_MARKS));
        let mut root = serde_json::Map::new();
        for (key, value) in fields {
            let value = if key == "review" && before_five {
                review_before_five(value)?
            } else {
                value.into_value()?
            };
            if root.insert(key, value).is_some() {
                return None;
            }
        }
        let envelope: Self = serde_json::from_value(serde_json::Value::Object(root)).ok()?;
        // A version 1 copy has no review, a version 2 one no proposals,
        // a version 3 one no marks, a version 4 one marks, a version 5 one a
        // proposal decided, and a version 6 one a proposal built on another,
        // whatever else they hold; none before 6 holds one built on another,
        // and none before 7 a review request; a version 7 one holds a request
        // and at most one active; a version 8 one a finding said to still
        // apply, which none before 8 holds; a version 9 one a new pattern
        // proposed, which none before 9 holds; a version 10 one a use
        // answering a choice, which none before 10 holds; a version 11 one a
        // proposal's why, which none before 11 holds.
        let proposals = |review: &af_review::Review| !review.proposals().is_empty();
        let marks = |review: &af_review::Review| !review.marks().is_empty();
        let requests = |review: &af_review::Review| !review.requests().is_empty();
        let linked =
            !envelope.linked.is_empty() || envelope.review.as_ref().is_some_and(linked_with);
        let known = match (envelope.version, &envelope.review) {
            // Version 17 holds assessments, and whatever an earlier one
            // holds; none before it holds one (D3).
            (VERSION_ASSESSED, Some(review)) => review.holds_assessments(),
            (_, Some(review)) if review.holds_assessments() => false,
            // Version 16 holds a refuted challenge recorded in the case, and
            // whatever an earlier one holds; none before it holds one (CR8).
            (VERSION_REFUTED, Some(review)) => review.holds_refutations_recorded(),
            (_, Some(review)) if review.holds_refutations_recorded() => false,
            // Version 15 holds a finding an agent said no longer applies,
            // and whatever an earlier one holds; none before it holds one
            // (#832).
            (VERSION_NO_LONGER, Some(review)) => review.holds_no_longer_applies(),
            (_, Some(review)) if review.holds_no_longer_applies() => false,
            // Version 14 holds a finding amended or withdrawn, and whatever
            // an earlier one holds; none before it holds one (#997).
            (VERSION_AMENDED, Some(review)) => review.holds_amendments(),
            (_, Some(review)) if review.holds_amendments() => false,
            // Version 13 holds challenges, and whatever an earlier one
            // holds; none before it holds one.
            (VERSION_CHALLENGES, Some(review)) => review.holds_challenges(),
            (_, Some(review)) if review.holds_challenges() => false,
            // Version 12 holds linked files, and whatever an earlier one
            // holds; none before it holds one.
            (VERSION_LINKED, _) => linked,
            _ if linked => false,
            (VERSION, None) => true,
            (VERSION_WHY, Some(review)) => why(review),
            (_, Some(review)) if why(review) => false,
            (VERSION_CHOICES, Some(review)) => chosen(review),
            (_, Some(review)) if chosen(review) => false,
            (VERSION_PATTERN, Some(review)) => patterned(review),
            (_, Some(review)) if patterned(review) => false,
            (VERSION_CITED, Some(review)) => cited(review),
            (_, Some(review)) if cited(review) => false,
            (VERSION_REQUESTS, Some(review)) => requests(review),
            (_, Some(review)) if requests(review) => false,
            (VERSION_REVIEW, Some(review)) => !proposals(review) && !marks(review),
            (VERSION_PROPOSALS, Some(review)) => {
                proposals(review) && !marks(review) && !chained(review)
            }
            (VERSION_MARKS, Some(review)) => marks(review) && !chained(review),
            (VERSION_DECIDED, Some(review)) => decided(review) && !chained(review),
            (VERSION_CHAINED, Some(review)) => chained(review),
            _ => false,
        };
        let in_order = envelope.review.as_ref().is_none_or(|review| {
            af_review::Review::after_in_order(review) && review.one_request_active()
        });
        (envelope.format == FORMAT && known && in_order).then_some(envelope)
    }
}

/// Whether `review` holds a proposal built on another: version 6.
fn chained(review: &af_review::Review) -> bool {
    review
        .proposals()
        .iter()
        .any(|proposal| proposal.after.is_some())
}

/// Whether `review` holds a new pattern proposed, or a use of a pattern by
/// its copy: version 9.
fn patterned(review: &af_review::Review) -> bool {
    review
        .proposals()
        .iter()
        .any(af_review::Proposal::needs_patterns_version)
}

/// Whether `review` holds a proposal made with a linked file read: version
/// 12.
fn linked_with(review: &af_review::Review) -> bool {
    review
        .proposals()
        .iter()
        .any(af_review::Proposal::needs_linked_version)
}

/// Whether `review` holds why a proposal is proposed: version 11.
fn why(review: &af_review::Review) -> bool {
    review
        .proposals()
        .iter()
        .any(af_review::Proposal::needs_why_version)
}

/// Whether `review` holds a use of a pattern that answers a choice:
/// version 10.
fn chosen(review: &af_review::Review) -> bool {
    review
        .proposals()
        .iter()
        .any(af_review::Proposal::needs_choices_version)
}

/// Whether `review` holds a finding an agent said still applies: version 8.
fn cited(review: &af_review::Review) -> bool {
    review
        .findings()
        .iter()
        .any(|finding| finding.still_applies.is_some())
}

/// Whether `review` holds a proposal accepted or rejected: version 5.
fn decided(review: &af_review::Review) -> bool {
    review
        .proposals()
        .iter()
        .any(|proposal| proposal.status != af_review::ProposalStatus::Open)
}

/// The review of a version 3 or 4 copy, written before version 5: each
/// proposal decided has `by` twice, who made it and then who decided, as
/// the proposal's fields were written in order, and the second is read as
/// `decidedBy`, so nothing is lost. A decided proposal without `by` twice,
/// or with a `decidedBy`, is no proposal such a build wrote, and any other
/// key twice is not read: which to keep would be a guess.
fn review_before_five(review: Raw) -> Option<serde_json::Value> {
    let Raw::Object(fields) = review else {
        return review.into_value();
    };
    let mut out = serde_json::Map::new();
    for (key, value) in fields {
        let value = match (key.as_str(), value) {
            ("proposals", Raw::Array(proposals)) => serde_json::Value::Array(
                proposals
                    .into_iter()
                    .map(proposal_before_five)
                    .collect::<Option<_>>()?,
            ),
            (_, value) => value.into_value()?,
        };
        if out.insert(key, value).is_some() {
            return None;
        }
    }
    Some(serde_json::Value::Object(out))
}

/// A proposal of a copy written before version 5: if decided, with `by`
/// twice and the second read as `decidedBy`.
fn proposal_before_five(proposal: Raw) -> Option<serde_json::Value> {
    let Raw::Object(fields) = proposal else {
        return proposal.into_value();
    };
    let decided = fields.iter().any(|(key, value)| {
        key == "status"
            && matches!(value, Raw::Value(serde_json::Value::String(status))
                if status == "accepted" || status == "rejected")
    });
    if !decided {
        return Raw::Object(fields).into_value();
    }
    let by = fields.iter().filter(|(key, _)| key == "by").count();
    if by != 2 || fields.iter().any(|(key, _)| key == "decidedBy") {
        return None;
    }
    let mut seen = false;
    Raw::Object(
        fields
            .into_iter()
            .map(|(key, value)| {
                if key == "by" && std::mem::replace(&mut seen, true) {
                    ("decidedBy".to_owned(), value)
                } else {
                    (key, value)
                }
            })
            .collect(),
    )
    .into_value()
}

/// JSON read with every key of an object kept, a key given twice too.
enum Raw {
    Value(serde_json::Value),
    Array(Vec<Raw>),
    Object(Vec<(String, Raw)>),
}

impl Raw {
    /// As JSON, or `None` when an object gives a key twice.
    fn into_value(self) -> Option<serde_json::Value> {
        Some(match self {
            Self::Value(value) => value,
            Self::Array(items) => serde_json::Value::Array(
                items
                    .into_iter()
                    .map(Self::into_value)
                    .collect::<Option<_>>()?,
            ),
            Self::Object(fields) => {
                let mut out = serde_json::Map::new();
                for (key, value) in fields {
                    if out.insert(key, value.into_value()?).is_some() {
                        return None;
                    }
                }
                serde_json::Value::Object(out)
            }
        })
    }
}

impl<'de> Deserialize<'de> for Raw {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(RawVisitor)
    }
}

struct RawVisitor;

impl<'de> serde::de::Visitor<'de> for RawVisitor {
    type Value = Raw;

    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("JSON")
    }

    fn visit_bool<E>(self, value: bool) -> Result<Raw, E> {
        Ok(Raw::Value(value.into()))
    }

    fn visit_i64<E>(self, value: i64) -> Result<Raw, E> {
        Ok(Raw::Value(value.into()))
    }

    fn visit_u64<E>(self, value: u64) -> Result<Raw, E> {
        Ok(Raw::Value(value.into()))
    }

    fn visit_f64<E>(self, value: f64) -> Result<Raw, E> {
        Ok(Raw::Value(value.into()))
    }

    fn visit_str<E>(self, value: &str) -> Result<Raw, E> {
        Ok(Raw::Value(value.into()))
    }

    fn visit_string<E>(self, value: String) -> Result<Raw, E> {
        Ok(Raw::Value(value.into()))
    }

    fn visit_unit<E>(self) -> Result<Raw, E> {
        Ok(Raw::Value(serde_json::Value::Null))
    }

    fn visit_none<E>(self) -> Result<Raw, E> {
        Ok(Raw::Value(serde_json::Value::Null))
    }

    fn visit_some<D: serde::Deserializer<'de>>(self, deserializer: D) -> Result<Raw, D::Error> {
        deserializer.deserialize_any(self)
    }

    fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut seq: A) -> Result<Raw, A::Error> {
        let mut items = Vec::new();
        while let Some(item) = seq.next_element()? {
            items.push(item);
        }
        Ok(Raw::Array(items))
    }

    fn visit_map<A: serde::de::MapAccess<'de>>(self, mut map: A) -> Result<Raw, A::Error> {
        let mut fields = Vec::new();
        while let Some((key, value)) = map.next_entry::<String, Raw>()? {
            fields.push((key, value));
        }
        Ok(Raw::Object(fields))
    }
}

/// What tells one content of a file from another, across runs and across
/// shells: its SHA-256, in hex.
pub(crate) fn digest(bytes: &[u8]) -> String {
    let hash = Sha256::digest(bytes);
    let mut out = String::with_capacity(7 + hash.len() * 2);
    out.push_str("sha256:");
    for byte in hash {
        out.push(char::from(HEX[usize::from(byte >> 4)]));
        out.push(char::from(HEX[usize::from(byte & 0xf)]));
    }
    out
}

const HEX: &[u8; 16] = b"0123456789abcdef";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_digest_is_sha256_in_hex() {
        assert_eq!(
            digest(b"abc"),
            "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn an_envelope_reads_back_and_another_version_or_format_does_not() {
        let envelope = Envelope::new(
            "a.sacm",
            "sha256:00",
            1.5e12,
            "<x/>".to_owned(),
            None,
            Vec::new(),
        );
        let json = envelope.to_json().unwrap_or_default();
        assert_eq!(Envelope::read(json.as_bytes()), Some(envelope));
        let later = json.replace("\"version\":1", "\"version\":5");
        assert_ne!(later, json, "setup: the version is written");
        assert_eq!(Envelope::read(later.as_bytes()), None);
        // Version 2 is the one that carries findings: one without is not it.
        let without = json.replace("\"version\":1", "\"version\":2");
        assert_eq!(Envelope::read(without.as_bytes()), None);
        let without = json.replace("\"version\":1", "\"version\":3");
        assert_eq!(Envelope::read(without.as_bytes()), None);
        // A review with a proposal is version 3, and only version 3 holds one.
        let case = sacm::model::Document::new();
        let mut review = af_review::Review::new();
        if let Err(refusal) = review.start(&case, None, None, 1.0) {
            panic!("{refusal:?}");
        }
        // One that holds a command: one started and unchanged is not kept.
        let step = af_session::Step {
            command: af_session::Command::Remove {
                element: "G1".to_owned(),
            },
            created: Vec::new(),
        };
        if let Err(refusal) = review.record(vec![step]) {
            panic!("{refusal:?}");
        }
        let proposing = Envelope::new(
            "a.sacm",
            "sha256:00",
            1.5e12,
            "<x/>".to_owned(),
            Some(review.kept(&case, 1.0)),
            Vec::new(),
        );
        let proposing_json = proposing.to_json().unwrap_or_default();
        assert!(proposing_json.contains("\"version\":3"), "{proposing_json}");
        // Read back, what is not kept (the case it was made against, which is
        // open) is not there.
        let read = Envelope::read(proposing_json.as_bytes());
        assert_eq!(
            read.and_then(|read| read.review)
                .map(|review| review.proposals().len()),
            Some(1)
        );
        drop(proposing);
        let as_two = proposing_json.replace("\"version\":3", "\"version\":2");
        assert_eq!(Envelope::read(as_two.as_bytes()), None);
        // A review with marks is version 4, with proposals too; only version
        // 4 holds marks, and version 4 holds them always.
        let mut marked = review.kept(&case, 1.0);
        marked.restore(
            serde_json::from_str(
                r#"{"findings":[],"last":0,"marks":[{"node":"G1","pass":null,"by":null,"at":1.0,"sccgVersion":"0.11.0","filedAgainst":{"role":"claim","identifier":"G1","statement":[]}}]}"#,
            )
            .unwrap_or_else(|error| panic!("{error}")),
            &case,
        );
        assert_eq!(marked.marks().len(), 1, "setup: a mark");
        let marks_only = Envelope::new(
            "a.sacm",
            "sha256:00",
            1.5e12,
            "<x/>".to_owned(),
            Some(marked),
            Vec::new(),
        );
        let marks_json = marks_only.to_json().unwrap_or_default();
        assert!(marks_json.contains("\"version\":4"), "{marks_json}");
        assert!(Envelope::read(marks_json.as_bytes()).is_some());
        for version in ["\"version\":2", "\"version\":3"] {
            let wrong = marks_json.replace("\"version\":4", version);
            assert_eq!(
                Envelope::read(wrong.as_bytes()),
                None,
                "{version} with marks"
            );
        }
        // Version 4 without marks, with a review or without one, is not it.
        let as_four = proposing_json.replace("\"version\":3", "\"version\":4");
        assert_eq!(Envelope::read(as_four.as_bytes()), None);
        let bare_four = json.replace("\"version\":1", "\"version\":4");
        assert_eq!(Envelope::read(bare_four.as_bytes()), None);
        let other = json.replace(FORMAT, "something-else");
        assert_eq!(Envelope::read(other.as_bytes()), None);
        assert_eq!(Envelope::read(b"not json"), None);
    }
}
