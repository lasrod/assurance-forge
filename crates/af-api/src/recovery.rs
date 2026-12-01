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
/// "Review packets" in `ARCHITECTURE.md`); a copy is written
/// as the earliest version that holds it, so a build before what it holds
/// reads it, and one that would lose it sets it aside.
const VERSION: u32 = 1;
const VERSION_REVIEW: u32 = 2;
const VERSION_PROPOSALS: u32 = 3;
const VERSION_MARKS: u32 = 4;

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
    /// The review, in a version 2, 3 or 4 copy.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) review: Option<af_review::Review>,
}

impl Envelope {
    pub(crate) fn new(
        name: &str,
        base: &str,
        written_at: f64,
        xmi: String,
        review: Option<af_review::Review>,
    ) -> Self {
        Self {
            format: FORMAT.to_owned(),
            version: match &review {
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
        }
    }

    /// The bytes kept.
    pub(crate) fn to_json(&self) -> Option<String> {
        serde_json::to_string(self).ok()
    }

    /// The envelope in `bytes`, if they are one of this version.
    pub(crate) fn read(bytes: &[u8]) -> Option<Self> {
        let envelope: Self = serde_json::from_slice(bytes).ok()?;
        // A version 1 copy has no review, a version 2 one no proposals,
        // a version 3 one no marks, whatever they hold.
        let proposals = |review: &af_review::Review| !review.proposals().is_empty();
        let marks = |review: &af_review::Review| !review.marks().is_empty();
        let known = match (envelope.version, &envelope.review) {
            (VERSION, None) => true,
            (VERSION_REVIEW, Some(review)) => !proposals(review) && !marks(review),
            (VERSION_PROPOSALS, Some(review)) => proposals(review) && !marks(review),
            (VERSION_MARKS, Some(review)) => marks(review),
            _ => false,
        };
        (envelope.format == FORMAT && known).then_some(envelope)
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
        let envelope = Envelope::new("a.sacm", "sha256:00", 1.5e12, "<x/>".to_owned(), None);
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
