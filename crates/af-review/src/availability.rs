//! What a review actually received, independent of the reviewer's judgments.

use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};

use crate::{
    Availability, Packet, Review,
    packet::{HISTORY, OTHER_EVIDENCE},
};

/// The package whose claims each say their other evidence, a list cut on
/// its own and so counted beside the package's fields.
const SUPPORTED_CLAIMS: &str = "SUPPORTED_CLAIMS";

/// The fields of [`crate::packet::Beside`] that are the case's: not the
/// findings', which are the review's, as the history is.
const OF_THE_CASE: [&str; 6] = [
    "name",
    "context_names",
    "challenges",
    "challenges_unplaced",
    "undeveloped_below",
    "undeveloped_below_omitted",
];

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
    /// Its number in the review, from 1, which a mark and an assessment name
    /// it by (#1834); 0, not written, for one of before they were numbered.
    #[serde(default, skip_serializing_if = "unnumbered")]
    pub number: u32,
    pub node: String,
    pub profile: String,
    pub sccg_version: String,
    pub digest: String,
    pub package_availability: BTreeMap<String, Supplied>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub not_performed: Option<String>,
}

fn unnumbered(number: &u32) -> bool {
    *number == 0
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
            number: 0,
            node: self.element.element_id.clone(),
            profile: self.profile.id.clone(),
            sccg_version: self.sccg_version.clone(),
            digest: packet_digest(&data, &serde_json::json!(self.element)),
            package_availability,
            not_performed,
        }
    }
}

/// A change in the case's data as supplied, even without a change in
/// availability, starts a new review. The review's own history is left out:
/// filing, proposing and deciding go on while a node is reviewed, and none of
/// it makes the packet read untrue of the case. An optional user intent is
/// outside the profile. What is sent of the case beside the packages, in
/// `element` (PK11), is data of the case too; where there is none, the
/// digest is of the packages alone.
pub fn packet_digest(data: &serde_json::Value, element: &serde_json::Value) -> String {
    let mut hash = Sha256::new();
    for name in OF_THE_CASE {
        if let Some(said) = element.get(name) {
            hash.update(name);
            hash.update(said.to_string());
        }
    }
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

impl Snapshot {
    /// Whether a report holding it is read.
    pub(crate) fn is_valid(&self, catalogue: &af_sccg::Catalogue) -> bool {
        if self.node.trim().is_empty()
            || self.profile.trim().is_empty()
            || self.package_availability.is_empty()
            || self.digest.len() != 64
            || !(self.digest.bytes()).all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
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
                    package.has_list_field(name)
                        || (id == SUPPORTED_CLAIMS && name == OTHER_EVIDENCE)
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
    /// Its number, which what was filed keeps (#1834).
    pub fn record_packet(&mut self, mut snapshot: Snapshot) -> u32 {
        let last = self.snapshots.iter().map(|held| held.number).max();
        let next = last.unwrap_or(0).saturating_add(1);
        let held = self.snapshots.iter_mut().find(|held| {
            snapshot.number = held.number;
            **held == snapshot
        });
        match held {
            Some(held) if held.number > 0 => return held.number,
            // One recorded before they were numbered.
            Some(held) => held.number = next,
            None => {
                snapshot.number = next;
                self.snapshots.push(snapshot);
            }
        }
        self.revision += 1;
        next
    }

    /// [`Review::record_packet`] of a pass just marked as having found
    /// nothing: the mark keeps which packet it was judged from (#1834).
    pub fn record_packet_of_mark(&mut self, snapshot: Snapshot, pass: Option<&str>) {
        let node = snapshot.node.clone();
        let number = self.record_packet(snapshot);
        for mark in &mut self.marks {
            if mark.node == node && mark.pass.as_deref() == pass {
                mark.packet = Some(number);
            }
        }
    }

    /// [`Review::record_packet`] of guidelines just assessed, as
    /// [`Review::record_packet_of_mark`].
    pub fn record_packet_of_assessments(&mut self, snapshot: Snapshot, guidelines: &[String]) {
        let node = snapshot.node.clone();
        let number = self.record_packet(snapshot);
        for each in &mut self.assessments {
            if each.node == node && guidelines.contains(&each.guideline) {
                each.packet = Some(number);
            }
        }
    }

    /// The data of each packet recorded, by its number (#1834): read once
    /// for all nodes.
    pub fn packet_data(&self) -> PacketData<'_> {
        PacketData(
            (self.snapshots.iter())
                .map(|held| (held.number, held.digest.as_str()))
                .collect(),
        )
    }
}

/// The digest of each packet recorded, by its number.
pub struct PacketData<'a>(HashMap<u32, &'a str>);

impl PacketData<'_> {
    /// Whether the `passes` of a node were judged on different data (#1834):
    /// SCCG asks for one set for all passes of a review. Packets that differ
    /// in their history alone, which the digest leaves out, are the same
    /// data. Nothing is stale by it: that is the node's own change (PK7).
    pub fn differ(&self, passes: &[crate::PassCoverage]) -> bool {
        let mut data = (passes.iter())
            .flat_map(|pass| &pass.packets)
            .filter_map(|number| self.0.get(number));
        let first = data.next();
        data.any(|each| Some(each) != first)
    }
}
