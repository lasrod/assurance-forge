//! The recovery copy's envelope (plan decision R1): the document as SACM 2.3
//! XMI, with what tells it from a copy of another file's content.
//!
//! The core makes and reads it; the shells keep its bytes and do not read
//! them. It is JSON, one file, so it cannot be half new.

use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};

/// What names the format, so another JSON file is not taken for a copy.
const FORMAT: &str = "assurance-forge-recovery";
/// The version this core writes. It reads any up to it, as what a copy holds
/// says what is in it; one of a later version is set aside, not read wrongly
/// (R7).
/// 23 may hold how many findings were confirmed together, and a proposal that
/// answers several (#1929), 22 what an element was when an agent said a finding on it no
/// longer applies, and that a person confirmed it (#1929), 21 the files a
/// proposal cites that had no name from the folder the case was saved to
/// (#1823), 20 the language of the name a proposal gives a package it makes
/// (#1772), 19 guidelines assessed one by one
/// (#1397), 18 agents' suggestions of decisions (#1489) and 17 the decisions,
/// each of which a build before it would drop without a word.
const VERSION: u32 = 23;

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
    /// The review; absent when there was none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) review: Option<af_review::Review>,
    /// The linked files read beside the case when the copy was made, with
    /// their digests (SF6).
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
            version: VERSION,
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

    /// The envelope in `bytes`, if they are one this core reads: no field it
    /// knows is given twice in it, which serde refuses. How its review is
    /// numbered refuses none: the case's edits are in it too, and a build
    /// before 26 December 2026 kept one of a report it should have refused.
    pub(crate) fn read(bytes: &[u8]) -> Option<Self> {
        let envelope: Self = serde_json::from_slice(bytes).ok()?;
        let in_order = envelope.review.as_ref().is_none_or(|review| {
            review.after_in_order()
                && review.one_request_active()
                && review.decision_not_written().is_none()
                && review.confirmed_wrongly().is_none()
        });
        (envelope.format == FORMAT && (1..=VERSION).contains(&envelope.version) && in_order)
            .then_some(envelope)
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
    fn issue_1772_a_build_that_drops_a_package_names_language_does_not_read_a_copy() {
        // The last version of a build without `newPackageLanguage` is 19.
        const { assert!(VERSION > 19) }
    }

    #[test]
    fn the_digest_is_sha256_in_hex() {
        assert_eq!(
            digest(b"abc"),
            "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn an_envelope_reads_back_and_a_later_version_or_another_format_does_not() {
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
        let version = format!("\"version\":{VERSION}");
        let with = |other: &str| {
            let changed = json.replace(&version, other);
            assert_ne!(changed, json, "setup: the version is written");
            Envelope::read(changed.as_bytes())
        };
        // One of an earlier version says what it holds, and is read.
        assert!(with("\"version\":1").is_some());
        for unknown in [0, VERSION + 1] {
            assert_eq!(with(&format!("\"version\":{unknown}")), None, "{unknown}");
        }
        // A field given twice is not a copy this build wrote.
        assert_eq!(with(&format!("{version},{version}")), None);
        let other = json.replace(FORMAT, "something-else");
        assert_eq!(Envelope::read(other.as_bytes()), None);
        assert_eq!(Envelope::read(b"not json"), None);
    }
}
