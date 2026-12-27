//! What a review actually received, independent of the reviewer's judgments.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};

use crate::{
    Availability, Packet, Review,
    packet::{HISTORY, OTHER_EVIDENCE},
};

/// The package whose claims each say their other evidence, a list cut on
/// its own and so counted beside the package's fields.
const SUPPORTED_CLAIMS: &str = "SUPPORTED_CLAIMS";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Supplied {
    pub state: Availability,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub omitted: BTreeMap<String, usize>,
}

/// Each distinct packet set of a node, in review order. Pass-specific
/// questions and guidelines are deliberately outside the packet digest.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Snapshot {
    pub node: String,
    pub profile: String,
    pub sccg_version: String,
    pub digest: String,
    pub package_availability: BTreeMap<String, Supplied>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub not_performed: Option<String>,
}

impl Packet {
    /// The state its history was sent in: the review goes on after a packet
    /// is read, so the history built again is not what the reviewer read.
    pub fn history_as_sent(&mut self, sent: Supplied) {
        if let Some(history) = self.data_packages.iter_mut().find(|p| p.id == HISTORY) {
            history.state = sent.state;
            history.omitted = sent.omitted;
        }
    }

    /// Use the same canonical JSON as the MCP packet, irrespective of pass.
    pub fn snapshot(&self) -> Snapshot {
        let data = serde_json::json!(self.data_packages);
        let package_availability = self
            .data_packages
            .iter()
            .filter(|p| p.id != "USER_REVIEW_INTENT")
            .map(|p| {
                (
                    p.id.clone(),
                    Supplied {
                        state: p.state,
                        omitted: p.omitted.clone(),
                    },
                )
            })
            .collect();
        let not_performed = self.reason.clone();
        Snapshot {
            node: self.element.element_id.clone(),
            profile: self.profile.id.clone(),
            sccg_version: self.sccg_version.clone(),
            digest: packet_digest(&data),
            package_availability,
            not_performed,
        }
    }
}

/// A change in the case's data as supplied, even without a change in
/// availability, starts a new review. The review's own history is left out:
/// filing, proposing and deciding go on while a node is reviewed, and none of
/// it makes the packet read untrue of the case. An optional user intent is
/// outside the profile.
pub fn packet_digest(data: &serde_json::Value) -> String {
    let mut hash = Sha256::new();
    for package in data
        .as_array()
        .into_iter()
        .flatten()
        .filter(|p| p["id"] != "USER_REVIEW_INTENT" && p["id"] != HISTORY)
    {
        hash.update(package.to_string());
    }
    hash.finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Whether `text` is written as [`packet_digest`] writes one.
pub(crate) fn is_digest(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(|b| b.is_ascii_hexdigit())
}

impl Snapshot {
    /// Whether a report holding it is read.
    pub(crate) fn is_valid(&self, catalogue: &af_sccg::Catalogue) -> bool {
        if self.node.trim().is_empty()
            || self.profile.trim().is_empty()
            || self.package_availability.is_empty()
            || !is_digest(&self.digest)
            || self.package_availability.values().any(|p| {
                (p.state == Availability::Partial) == p.omitted.is_empty()
                    || p.omitted.values().any(|&n| n == 0)
            })
        {
            return false;
        }
        if self.sccg_version != catalogue.sccg_version {
            return !self.sccg_version.trim().is_empty();
        }
        let Some(profile) = catalogue
            .review_profiles
            .iter()
            .find(|p| p.id == self.profile)
        else {
            return false;
        };
        let mut names = profile.required_data.iter().chain(&profile.optional_data);
        if !self
            .package_availability
            .keys()
            .all(|id| names.clone().any(|n| n == id))
        {
            return false;
        }
        // What was left out is counted by the field it was left out of.
        if !self.package_availability.iter().all(|(id, supplied)| {
            catalogue.data_package(id).is_some_and(|package| {
                supplied.omitted.keys().all(|name| {
                    package.has_field(name) || (id == SUPPORTED_CLAIMS && name == OTHER_EVIDENCE)
                })
            })
        }) {
            return false;
        }
        let Some(selected) = names.clone().find(|id| {
            catalogue
                .data_package(id)
                .is_some_and(|p| p.role == "selected_element")
        }) else {
            return false;
        };
        let Some(package) = self.package_availability.get(selected) else {
            return false;
        };
        match &self.not_performed {
            Some(reason) => {
                !reason.trim().is_empty()
                    && matches!(
                        package.state,
                        Availability::Empty | Availability::NotImplemented | Availability::Withheld
                    )
            }
            None => {
                package.state == Availability::Available
                    && names.all(|id| self.package_availability.contains_key(id))
            }
        }
    }
}

impl Review {
    pub fn snapshots(&self) -> &[Snapshot] {
        &self.snapshots
    }

    /// Called with a successful filing, never for a preview of a packet. Each
    /// distinct one is kept once: sessions reviewing a node in turn add none.
    pub fn record_packet(&mut self, snapshot: Snapshot) {
        if !self.snapshots.contains(&snapshot) {
            self.snapshots.push(snapshot);
            self.revision += 1;
        }
    }

    /// [`Review::record_packet`] of a pass just marked as having found
    /// nothing: the mark keeps which packet it was judged from (#1834).
    pub fn record_packet_of_mark(&mut self, snapshot: Snapshot, pass: Option<&str>) {
        for mark in &mut self.marks {
            if mark.node == snapshot.node && mark.pass.as_deref() == pass {
                mark.packet = Some(snapshot.digest.clone());
            }
        }
        self.record_packet(snapshot);
    }

    /// [`Review::record_packet`] of guidelines just assessed, as
    /// [`Review::record_packet_of_mark`].
    pub fn record_packet_of_assessments(&mut self, snapshot: Snapshot, guidelines: &[String]) {
        for each in &mut self.assessments {
            if each.node == snapshot.node && guidelines.contains(&each.guideline) {
                each.packet = Some(snapshot.digest.clone());
            }
        }
        self.record_packet(snapshot);
    }
}
