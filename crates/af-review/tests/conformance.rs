//! SCCG's conformance fixtures (G6 of `docs/roadmap/sccg-0.12.md`, lane L4
//! of #1397): every case of
//! `external/safety-case-core-guidelines/conformance/{cases,generated}` is
//! written as SACM XMI, read as Forge reads a file, and compared with what
//! it expects:
//!
//! - each pre-check the case `covers`, exactly: the candidates of the whole
//!   case, with `missing` (a check Forge does not run is not passed);
//! - each `packets` expectation: the package of the node's review packet,
//!   its state, `omitted`, the ids of each field (in order when `order` is
//!   `exact`), `details`, `count`, `via`, `support_origins` and `unavailable_citations`;
//! - an `ambiguous` result either way.
//!
//! What Forge does not match yet is listed in
//! `testdata/sccg/conformance-gaps.toml`, each entry by its case and item
//! with the lane that closes it. The test fails on an item that fails and
//! is not listed, and on one listed that passes or is not there: a lane
//! that closes a gap takes its entry off. Every packet of every node of
//! every case is checked against SCCG's payload schema too (D6), apart.
//!
//! How a case is written (the mapping of `docs/standards/sacm-gsn-mapping.md`,
//! as the editor writes it):
//!
//! - a module is an `argumentPackage` (one, `main`, for a case of none), a
//!   module a contract reference names an `ArgumentPackageBinding` between
//!   the module of the reference and those its citations cite, and a
//!   module's `interface` an `ArgumentPackageInterface` citing its claims;
//! - each node in the case's order within its module, so the case's order
//!   is the argument order but where modules interleave; tagged with its GSN
//!   type (R1), a Goal undeveloped as `needsSupport`, an Assumption
//!   `assumed`, a Justification `axiomatic`;
//! - `cites` as a citation (`isCitation`, `citedElement`; an element the
//!   case does not hold by an `href` into another file); `cites_module` as
//!   a module or contract reference, an `ArtifactReference` naming the
//!   package or the binding (R27, R28);
//! - `supported_by` as an `AssertedInference`, or `AssertedEvidence` to a
//!   Solution or a reference; through a Strategy one inference per parent,
//!   whose sources are the Strategy's children, or the Claim it holds for
//!   its first Goal when it has none (W2); `in_context_of` as an
//!   `AssertedContext`; `challenges` as a counter inference. A
//!   `supported_by` to a counter claim is both, as L1 wrote it: support,
//!   and the counter inference that makes it a counter claim;
//! - an evidence item as a `Resource` with its location, `cited_section`
//!   its fragment (the only carrier Forge reads, V17), and an `Artifact`
//!   with its version and date, its `owner` and `status` tagged values
//!   (V38); `artifact_type` has no carrier (V26);
//! - an assurance claim point on a relationship as its `metaClaim`; one on
//!   an element has no carrier (Forge draws an ACP only on a line, E11), and
//!   a `GSN Confidence Argument` is a Claim tagged as an ACP's description
//!   (R17, W34).
//!
//! CAE nodes are left out with their links and expectations: Forge is GSN.
//! A case holding some is listed as `out-of-scope` under the item `cae`.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use af_gsn::view::view;
use af_review::{Availability, Case, Packet, Review, Sources, packet};
use af_sccg::prechecks::{IMPLEMENTED, prechecks};
use af_sccg::{Catalogue, built_in};
use af_terms::glossary;
use serde::Deserialize;
use serde_json::Value;

mod payload_schema;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn catalogue() -> &'static Catalogue {
    built_in().unwrap_or_else(|error| panic!("{error:?}"))
}

/// Every fixture, by its id, in the order SCCG's own test reads them: the
/// hand-written cases, then the generated ones.
fn fixtures() -> Vec<(String, Value)> {
    let folder = root().join("external/safety-case-core-guidelines/conformance");
    let mut found = Vec::new();
    for kind in ["cases", "generated"] {
        let dir = folder.join(kind);
        let entries = std::fs::read_dir(&dir).unwrap_or_else(|error| {
            panic!(
                "{}: {error} (run `git submodule update --init external/safety-case-core-guidelines`)",
                dir.display()
            )
        });
        let mut paths: Vec<PathBuf> = entries
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
            .collect();
        paths.sort();
        for path in paths {
            found.push(read_fixture(&path));
        }
    }
    found
}

fn read_fixture(path: &Path) -> (String, Value) {
    let text =
        std::fs::read_to_string(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    let file: Value =
        serde_json::from_str(&text).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    let id = text_of(&file, "id").to_owned();
    (id, file)
}

fn text_of<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap_or_default()
}

fn list<'a>(value: &'a Value, key: &str) -> &'a [Value] {
    value[key].as_array().map_or(&[], Vec::as_slice)
}

fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}

fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

// The case as SACM XMI ---------------------------------------------------

/// The GSN type R1 reads from `sacm.import.extensionType`.
fn tag(id: &str, kind: &str) -> String {
    format!(
        r#"<taggedValue xmi:id="tv_{id}"><key><value content="sacm.import.extensionType"/></key><content><value content="{{http://acwg.org/3.0/gsn}}{kind}"/></content></taggedValue>"#
    )
}

/// The GSN identifier of an element whose name is not it.
fn identifier_tag(id: &str) -> String {
    format!(
        r#"<taggedValue xmi:id="ti_{id}"><key><value content="assuranceForge.gsn.identifier"/></key><content><value content="{id}"/></content></taggedValue>"#
    )
}

/// The counter relationship a challenge by a node of `kind` is.
fn counter_kind(kind: &str) -> &'static str {
    if kind == "GSN Solution" {
        "AssertedEvidence"
    } else {
        "AssertedInference"
    }
}

fn description(id: &str, text: &str) -> String {
    format!(
        r#"<description xmi:id="d_{id}"><content><value lang="en" content="{}"/></content></description>"#,
        escaped(text)
    )
}

/// A fragment of a location: what has no space, spaces escaped (RFC 3986).
fn fragment(section: &str) -> String {
    section.trim().replace('%', "%25").replace(' ', "%20")
}

struct Writer<'a> {
    nodes: &'a [Value],
    links: &'a [Value],
    acps: &'a [Value],
    kind: BTreeMap<&'a str, &'a str>,
    module: BTreeMap<&'a str, String>,
    /// The modules in the order the case first names them.
    modules: Vec<String>,
    elements: BTreeMap<String, String>,
    artifacts: String,
    next: usize,
    /// The relationship each link is written as, by its ends.
    relationships: BTreeMap<(String, String), String>,
    /// The challenges of relationships written, by challenger and of what.
    written: BTreeSet<(String, String)>,
    /// The relationships between two nodes, where the case holds several:
    /// one for each time one challenger challenges one of these ends.
    parallel: BTreeMap<(String, String), Vec<String>>,
    /// How many of a challenger's challenges of these ends are written.
    disputed: BTreeMap<(String, String, String), usize>,
    disputes: &'a [Value],
}

impl<'a> Writer<'a> {
    fn new(case: &'a Value) -> Self {
        let nodes = list(case, "nodes");
        let mut modules: Vec<String> = Vec::new();
        let mut module = BTreeMap::new();
        for node in nodes {
            let name = node["module"].as_str().unwrap_or("main").to_owned();
            if !modules.contains(&name) {
                modules.push(name.clone());
            }
            module.insert(text_of(node, "id"), name);
        }
        for node in nodes {
            if let Some(named) = node["cites_module"].as_str()
                && !modules.iter().any(|each| each == named)
                && (case["hollow_modules"] == true
                    || nodes
                        .iter()
                        .any(|other| other["module"].as_str() == Some(named)))
            {
                modules.push(named.to_owned());
            }
        }
        Self {
            nodes,
            links: list(case, "links"),
            acps: list(case, "acps"),
            kind: nodes
                .iter()
                .map(|node| (text_of(node, "id"), text_of(node, "type")))
                .collect(),
            module,
            modules,
            elements: BTreeMap::new(),
            artifacts: String::new(),
            next: 0,
            relationships: BTreeMap::new(),
            written: BTreeSet::new(),
            parallel: BTreeMap::new(),
            disputed: BTreeMap::new(),
            disputes: list(case, "relationship_challenges"),
        }
    }

    fn kind(&self, id: &str) -> &str {
        self.kind.get(id).copied().unwrap_or_default()
    }

    fn module_of(&self, id: &str) -> String {
        self.module
            .get(id)
            .cloned()
            .unwrap_or_else(|| "main".to_owned())
    }

    fn push(&mut self, module: &str, text: &str) {
        self.elements
            .entry(module.to_owned())
            .or_default()
            .push_str(text);
    }

    fn fresh(&mut self, prefix: &str) -> String {
        self.next += 1;
        format!("_{prefix}{}", self.next)
    }

    /// The modules a contract reference names: written as bindings.
    fn contracts(&self) -> BTreeSet<String> {
        self.nodes
            .iter()
            .filter(|node| text_of(node, "type") == "GSN Contract Reference")
            .filter_map(|node| node["cites_module"].as_str().map(str::to_owned))
            .collect()
    }

    /// The `metaClaim` attribute of the relationship from `from` to `to`:
    /// the confidence arguments of the assurance claim points on it.
    fn meta_claim(&self, from: &str, to: &str) -> String {
        let named: Vec<&str> = self
            .acps
            .iter()
            .filter(|acp| text_of(acp, "from") == from && text_of(acp, "to") == to)
            .map(|acp| text_of(acp, "argument"))
            .collect();
        if named.is_empty() {
            String::new()
        } else {
            format!(r#" metaClaim="{}""#, named.join(" "))
        }
    }

    fn node(&mut self, node: &Value) {
        let id = text_of(node, "id");
        let module = self.module_of(id);
        // Its name, and then its identifier in the tag the editor writes.
        let (name, identifier) = match node["name"].as_str() {
            Some(name) => (escaped(name), identifier_tag(id)),
            None => (id.to_owned(), String::new()),
        };
        let text = identifier + &description(id, text_of(node, "text"));
        let citation = match node["cites"].as_str() {
            Some(cited) if self.kind.contains_key(cited) => {
                format!(r#" isCitation="true" citedElement="{cited}""#)
            }
            Some(_) => r#" isCitation="true""#.to_owned(),
            None => String::new(),
        };
        let away = !citation.is_empty();
        let elsewhere = node["cites"]
            .as_str()
            .filter(|cited| !self.kind.contains_key(*cited))
            .map(|cited| format!(r#"<citedElement href="elsewhere.sacm.xmi#{cited}"/>"#))
            .unwrap_or_default();
        let claim = |declared: &str, kind: &str| {
            let declaration = if away { "asCited" } else { declared };
            let declaration = if declaration.is_empty() {
                String::new()
            } else {
                format!(r#" assertionDeclaration="{declaration}""#)
            };
            let recorded = if away { String::new() } else { tag(id, kind) };
            format!(
                r#"<argumentElement xmi:type="sacm:Claim" xmi:id="{id}"{citation}{declaration}><name content="{name}"/>{recorded}{text}{elsewhere}</argumentElement>"#
            )
        };
        let element = match text_of(node, "type") {
            "GSN Goal" | "GSN Counter Claim" => {
                // What a sustained challenge is of is defeated.
                let lost = self.links.iter().any(|link| {
                    text_of(link, "to") == id && text_of(link, "resolution") == "sustained"
                });
                let declared = if lost {
                    "defeated"
                } else if node["undeveloped"].as_bool() == Some(true) {
                    "needsSupport"
                } else {
                    ""
                };
                claim(declared, "Goal")
            }
            "GSN Assumption" => claim("assumed", "Assumption"),
            "GSN Justification" => claim("axiomatic", "Justification"),
            // An ACP's description (R17): a Claim the editor tags as one.
            "GSN Confidence Argument" => format!(
                r#"<argumentElement xmi:type="sacm:Claim" xmi:id="{id}"><name content="{id}"/><taggedValue xmi:id="tv_{id}"><key><value content="assuranceForge.gsn.acp"/></key><content><value content="description"/></content></taggedValue>{text}</argumentElement>"#
            ),
            "GSN Strategy" => format!(
                r#"<argumentElement xmi:type="sacm:ArgumentReasoning" xmi:id="{id}"><name content="{name}"/>{}{text}</argumentElement>"#,
                tag(id, "Strategy")
            ),
            "GSN Context" => {
                let recorded = if away {
                    String::new()
                } else {
                    tag(id, "Context")
                };
                format!(
                    r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="{id}"{citation}><name content="{name}"/>{recorded}{text}{elsewhere}</argumentElement>"#
                )
            }
            "GSN Solution" => {
                let cited = self.evidence_item(id, &node["evidence_item"]);
                let referenced = if cited.is_empty() {
                    String::new()
                } else {
                    format!(r#" referencedArtifactElement="{}""#, cited.join(" "))
                };
                let recorded = if away {
                    String::new()
                } else {
                    tag(id, "Solution")
                };
                format!(
                    r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="{id}"{referenced}{citation}><name content="{name}"/>{recorded}{text}{elsewhere}</argumentElement>"#
                )
            }
            "GSN Module Reference" | "GSN Contract Reference" => {
                let named = text_of(node, "cites_module");
                format!(
                    r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="{id}" referencedArtifactElement="{named}"><name content=""/>{text}</argumentElement>"#
                )
            }
            // R37: a Choice, the reasoning of the line into it.
            "GSN Choice" => format!(
                r#"<argumentElement xmi:type="sacm:ArgumentReasoning" xmi:id="{id}"><name content="{id}"/><taggedValue xmi:id="tv_{id}"><key><value content="assuranceForge.gsn.role"/></key><content><value content="Choice"/></content></taggedValue>{text}</argumentElement>"#
            ),
            // R7: a Claim declared `asCited` that cites nothing says no GSN
            // type; one of another notation is recorded as it is (V40).
            kind @ ("Unknown" | "Other") => {
                let recorded = if kind == "Other" {
                    format!(
                        r#"<taggedValue xmi:id="tv_{id}"><key><value content="sacm.import.extensionType"/></key><content><value content="{}"/></content></taggedValue>"#,
                        escaped(text_of(node, "source_type"))
                    )
                } else {
                    String::new()
                };
                format!(
                    r#"<argumentElement xmi:type="sacm:Claim" xmi:id="{id}" assertionDeclaration="asCited"><name content="{id}"/>{recorded}{text}</argumentElement>"#
                )
            }
            other => panic!("setup: a node of type {other} is not written here"),
        };
        self.push(&module, &element);
    }

    /// The artifacts an evidence item names, written to the artifact
    /// package: their ids.
    fn evidence_item(&mut self, id: &str, item: &Value) -> Vec<String> {
        let mut cited = Vec::new();
        let location = text_of(item, "location").trim();
        if !location.is_empty() {
            let section = text_of(item, "cited_section");
            let location = if section.trim().is_empty() {
                location.to_owned()
            } else {
                format!("{location}#{}", fragment(section))
            };
            let _ = write!(
                self.artifacts,
                r#"<artifactElement xmi:type="sacm:Resource" xmi:id="R_{id}"><name content="R_{id}"/><location xmi:id="l_{id}"><value lang="en" content="{}"/></location></artifactElement>"#,
                escaped(&location)
            );
            cited.push(format!("R_{id}"));
        }
        let mut attributes = String::new();
        for field in ["version", "date"] {
            let value = text_of(item, field);
            if !value.is_empty() {
                let _ = write!(attributes, r#" {field}="{}""#, escaped(value));
            }
        }
        let mut tags = String::new();
        for (field, key) in [
            ("owner", af_gsn::evidence::OWNER_KEY),
            ("status", af_gsn::evidence::STATUS_KEY),
        ] {
            let value = text_of(item, field);
            if !value.is_empty() {
                let _ = write!(
                    tags,
                    r#"<taggedValue xmi:id="{field}_{id}"><content><value content="{}"/></content><key><value content="{key}"/></key></taggedValue>"#,
                    escaped(value)
                );
            }
        }
        if !attributes.is_empty() || !tags.is_empty() {
            let _ = write!(
                self.artifacts,
                r#"<artifactElement xmi:type="sacm:Artifact" xmi:id="A_{id}"{attributes}><name content="A_{id}"/>{tags}</artifactElement>"#
            );
            cited.push(format!("A_{id}"));
        }
        cited
    }

    /// The links, each in the module of the node it leaves.
    fn link(&mut self, link: &Value) {
        let (from, to, type_) = (
            text_of(link, "from"),
            text_of(link, "to"),
            text_of(link, "type"),
        );
        let from_kind = self.kind(from).to_owned();
        let to_kind = self.kind(to).to_owned();
        let module = self.module_of(from);
        if self.parallels(from, to, &module) {
            return;
        }
        if type_ == "challenges" && text_of(link, "resolution") == "sustained" {
            self.joint(to, &module);
            return;
        }
        let defeated = self.defeated(from, to, text_of(link, "resolution"));
        let meta = self.meta_claim(from, to) + defeated;
        let written = match type_ {
            // A Strategy's support is written with the line into it.
            "supported_by" if from_kind == "GSN Strategy" => {
                // A nested strategy is a source of its parent's inference.
                // Its own outgoing links still need their SACM relationships.
                if !self.links.iter().any(|each| {
                    text_of(each, "to") == from
                        && self.kind(text_of(each, "from")) == "GSN Strategy"
                }) {
                    return;
                }
                let id = self.fresh("I");
                format!(
                    r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="{id}" source="{to}" target="{from}"{meta}><name content="{id}"/></argumentElement>"#
                )
            }
            "in_context_of" => {
                let id = self.fresh("X");
                format!(
                    r#"<argumentElement xmi:type="sacm:AssertedContext" xmi:id="{id}" source="{to}" target="{from}"{meta}><name content="{id}"/></argumentElement>"#
                )
            }
            "challenges" => {
                let id = self.fresh("K");
                let kind = counter_kind(&from_kind);
                format!(
                    r#"<argumentElement xmi:type="sacm:{kind}" xmi:id="{id}" source="{from}" target="{to}" isCounter="true"{meta}><name content="{id}"/></argumentElement>"#
                )
            }
            "supported_by" => match to_kind.as_str() {
                "GSN Solution" | "GSN Module Reference" | "GSN Contract Reference" => {
                    let id = self.fresh("E");
                    format!(
                        r#"<argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="{id}" source="{to}" target="{from}"{meta}><name content="{id}"/></argumentElement>"#
                    )
                }
                "GSN Strategy" | "GSN Choice" => {
                    let mut children: Vec<String> = self
                        .links
                        .iter()
                        .filter(|each| {
                            text_of(each, "from") == to && text_of(each, "type") == "supported_by"
                        })
                        .map(|each| text_of(each, "to").to_owned())
                        .collect();
                    let mut held = String::new();
                    if children.is_empty() {
                        // W2: the Claim a Strategy holds for its first Goal.
                        let placeholder = format!("P_{to}_{from}");
                        held = format!(
                            r#"<argumentElement xmi:type="sacm:Claim" xmi:id="{placeholder}"><name content=""/><taggedValue xmi:id="tv_{placeholder}"><key><value content="assuranceForge.gsn.placeholder"/></key><content><value content="subGoal"/></content></taggedValue></argumentElement>"#
                        );
                        children.push(placeholder);
                    }
                    let id = self.fresh("I");
                    format!(
                        r#"{held}<argumentElement xmi:type="sacm:AssertedInference" xmi:id="{id}" source="{}" target="{from}" reasoning="{to}"{meta}><name content="{id}"/></argumentElement>"#,
                        children.join(" ")
                    )
                }
                "GSN Counter Claim" => {
                    let (id, counter) = (self.fresh("I"), self.fresh("K"));
                    format!(
                        r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="{id}" source="{to}" target="{from}"{meta}><name content="{id}"/></argumentElement><argumentElement xmi:type="sacm:AssertedInference" xmi:id="{counter}" source="{to}" target="{from}" isCounter="true"><name content="{counter}"/></argumentElement>"#
                    )
                }
                _ => {
                    let id = self.fresh("I");
                    format!(
                        r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="{id}" source="{to}" target="{from}"{meta}><name content="{id}"/></argumentElement>"#
                    )
                }
            },
            other => panic!("setup: a link of type {other} is not written here"),
        };
        // The first written of a link is the one it is drawn by.
        let drawn = (written.split_once(r#"xmi:id="_"#))
            .and_then(|(_, rest)| rest.split_once('"'))
            .map(|(id, _)| format!("_{id}"))
            .unwrap_or_else(|| panic!("setup: no relationship in {written}"));
        self.relationships
            .insert((from.to_owned(), to.to_owned()), drawn);
        self.push(&module, &written);
    }

    /// Two or more relationships of evidence, where the case has one
    /// challenger challenge the same ends as often: each with its own
    /// challenge, defeated by it where that is sustained, and with one of
    /// the assurance claim points.
    fn parallels(&mut self, from: &str, to: &str, module: &str) -> bool {
        let of_ends: Vec<&Value> = (self.disputes.iter())
            .filter(|each| text_of(each, "from_id") == from && text_of(each, "to_id") == to)
            .collect();
        let one = of_ends.first().map(|each| text_of(each, "challenge"));
        if of_ends.len() < 2
            || of_ends
                .iter()
                .any(|each| Some(text_of(each, "challenge")) != one)
        {
            return false;
        }
        assert_eq!(self.kind(to), "GSN Solution", "setup: {from} to {to}");
        let points: Vec<&str> = (self.acps.iter())
            .filter(|acp| text_of(acp, "from") == from && text_of(acp, "to") == to)
            .map(|acp| text_of(acp, "argument"))
            .collect();
        let mut ids = Vec::new();
        for (at, dispute) in of_ends.into_iter().enumerate() {
            let id = self.fresh("E");
            let point =
                (points.get(at)).map_or(String::new(), |id| format!(r#" metaClaim="{id}""#));
            let lost = match text_of(dispute, "resolution") {
                "sustained" => r#" assertionDeclaration="defeated""#,
                _ => "",
            };
            self.push(module, &format!(
                r#"<argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="{id}" source="{to}" target="{from}"{point}{lost}><name content="{id}"/></argumentElement>"#
            ));
            ids.push(id);
        }
        self.parallel.insert((from.to_owned(), to.to_owned()), ids);
        true
    }

    /// The sustained challenges of `to`, as one that all their challengers
    /// make together, written once: two apart would each have defeated it,
    /// which SACM does not say.
    fn joint(&mut self, to: &str, module: &str) {
        let by: Vec<String> = (self.links.iter())
            .filter(|each| {
                text_of(each, "to") == to
                    && text_of(each, "type") == "challenges"
                    && text_of(each, "resolution") == "sustained"
            })
            .map(|each| text_of(each, "from").to_owned())
            .collect();
        let Some(first) = by.first() else { return };
        if self
            .relationships
            .contains_key(&(first.clone(), to.to_owned()))
        {
            return;
        }
        let (id, kind) = (self.fresh("K"), counter_kind(self.kind(first)));
        self.push(module, &format!(
            r#"<argumentElement xmi:type="sacm:{kind}" xmi:id="{id}" source="{}" target="{to}" isCounter="true"><name content="{id}"/></argumentElement>"#,
            by.join(" ")
        ));
        for each in by {
            self.relationships.insert((each, to.to_owned()), id.clone());
        }
    }

    /// Defeated, as the case says where a challenge stands: `answered` is
    /// one defeated itself, and a relationship a `sustained` one is of is
    /// defeated ([`Self::node`] says it of an element). Neither is `open`.
    fn defeated(&self, from: &str, to: &str, resolution: &str) -> &'static str {
        let sustained = self.disputes.iter().any(|dispute| {
            text_of(dispute, "from_id") == from
                && text_of(dispute, "to_id") == to
                && text_of(dispute, "resolution") == "sustained"
        });
        if resolution == "answered" || sustained {
            r#" assertionDeclaration="defeated""#
        } else {
            ""
        }
    }

    /// The relationship a challenge is of: that of the link its ends name;
    /// for a link that leaves a Strategy, the one the Strategy is in; with
    /// no `to_id`, that by which the challenger `from_id` challenges a
    /// relationship.
    fn of_dispute(&self, dispute: &Value) -> String {
        let [from, to] = ["from_id", "to_id"].map(|end| text_of(dispute, end).to_owned());
        let at = (from.clone(), to);
        let into = || {
            let link = self.links.iter().find(|link| {
                text_of(link, "to") == from && text_of(link, "type") == "supported_by"
            })?;
            (self.relationships).get(&(text_of(link, "from").to_owned(), from.clone()))
        };
        let of = (self.relationships.get(&at)).or_else(|| {
            let strategy = self.kind(&from) == "GSN Strategy";
            strategy.then(into).flatten()
        });
        of.cloned()
            .unwrap_or_else(|| panic!("setup: no link of {dispute}"))
    }

    /// A challenge of a relationship: a counter relationship to it, once
    /// for a challenger, whichever of its links the case names.
    fn dispute(&mut self, dispute: &Value) {
        let by = text_of(dispute, "challenge");
        let ends = ["from_id", "to_id"].map(|end| text_of(dispute, end).to_owned());
        let of = match self.parallel.get(&(ends[0].clone(), ends[1].clone())) {
            Some(ids) => {
                let [from, to] = ends;
                let at = self.disputed.entry((by.to_owned(), from, to)).or_default();
                *at += 1;
                ids[*at - 1].clone()
            }
            None => self.of_dispute(dispute),
        };
        if !self.written.insert((by.to_owned(), of.clone())) {
            return;
        }
        let (id, kind) = (self.fresh("K"), counter_kind(self.kind(by)));
        let defeated = self.defeated(
            "",
            "",
            match text_of(dispute, "resolution") {
                "answered" => "answered",
                _ => "",
            },
        );
        let written = format!(
            r#"<argumentElement xmi:type="sacm:{kind}" xmi:id="{id}" source="{by}" target="{of}" isCounter="true"{defeated}><name content="{id}"/></argumentElement>"#
        );
        self.relationships
            .insert((by.to_owned(), String::new()), id);
        self.push(&self.module_of(by), &written);
    }

    /// A module's interface: a citation of each claim it publishes.
    fn interface(&mut self, module: &Value) {
        let id = text_of(module, "id");
        let mut cited = String::new();
        for claim in strings(&module["interface"]) {
            let _ = write!(
                cited,
                r#"<argumentElement xmi:type="sacm:Claim" xmi:id="api_{id}_{claim}" isCitation="true" citedElement="{claim}" assertionDeclaration="asCited"><name content=""/></argumentElement>"#
            );
        }
        let written = format!(
            r#"<argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="api_{id}" implements="{id}"><name content="{id} interface"/>{cited}</argumentElement>"#
        );
        self.push(id, &written);
    }

    fn write(mut self, case: &Value) -> String {
        for node in self.nodes {
            self.node(node);
        }
        for link in self.links {
            self.link(link);
        }
        for dispute in self.disputes {
            self.dispute(dispute);
        }
        for module in list(case, "modules") {
            self.interface(module);
        }
        let contracts = self.contracts();
        let mut text = String::from(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case"><name content="Case"/>"#,
        );
        for module in &self.modules {
            let held = self.elements.get(module).cloned().unwrap_or_default();
            if contracts.contains(module) {
                // Between the module of each reference to it and the modules
                // its citations cite.
                let mut participants: Vec<String> = Vec::new();
                for node in self.nodes {
                    let id = text_of(node, "id");
                    let involved = if node["cites_module"].as_str() == Some(module.as_str()) {
                        Some(self.module_of(id))
                    } else if self.module_of(id) == *module {
                        node["cites"]
                            .as_str()
                            .filter(|cited| self.kind.contains_key(*cited))
                            .map(|cited| self.module_of(cited))
                    } else {
                        None
                    };
                    if let Some(involved) = involved
                        && involved != *module
                        && !participants.contains(&involved)
                    {
                        participants.push(involved);
                    }
                }
                let _ = write!(
                    text,
                    r#"<argumentPackage xmi:type="sacm:ArgumentPackageBinding" xmi:id="{module}" participantPackage="{}"><name content="{module}"/>{held}</argumentPackage>"#,
                    participants.join(" ")
                );
            } else {
                let _ = write!(
                    text,
                    r#"<argumentPackage xmi:id="{module}"><name content="{module}"/>{held}</argumentPackage>"#
                );
            }
        }
        if !self.artifacts.is_empty() {
            let _ = write!(
                text,
                r#"<artifactPackage xmi:id="artifacts"><name content="Artifacts"/>{}</artifactPackage>"#,
                self.artifacts
            );
        }
        text.push_str("</sacm:AssuranceCasePackage>");
        text
    }
}

fn xmi_of(case: &Value) -> String {
    Writer::new(case).write(case)
}

/// The fixture without its CAE nodes, their links, and what it expects of
/// them; and how many were left out.
fn gsn_only(mut file: Value) -> (Value, usize) {
    let cae = |value: &Value| text_of(value, "type").starts_with("CAE");
    let dropped: Vec<String> = list(&file["case"], "nodes")
        .iter()
        .filter(|node| cae(node))
        .map(|node| text_of(node, "id").to_owned())
        .collect();
    let gone = |id: &str| dropped.iter().any(|each| each == id);
    if let Some(nodes) = file["case"]["nodes"].as_array_mut() {
        nodes.retain(|node| !cae(node));
    }
    if let Some(links) = file["case"]["links"].as_array_mut() {
        links.retain(|link| !gone(text_of(link, "from")) && !gone(text_of(link, "to")));
    }
    if let Some(disputes) = file["case"]["relationship_challenges"].as_array_mut() {
        disputes.retain(|each| {
            !["challenge", "from_id", "to_id"]
                .map(|end| gone(text_of(each, end)))
                .contains(&true)
        });
    }
    for kind in ["prechecks", "packets", "ambiguous"] {
        if let Some(expect) = file["expect"][kind].as_array_mut() {
            expect.retain(|each| !gone(text_of(each, "element")));
        }
    }
    (file, dropped.len())
}

/// A case about siblings whose strategies are at the top: each gets a goal,
/// at the end of the order. SACM holds a strategy's line as an inference,
/// which needs a conclusion; a goal above adds no sibling.
fn with_goals_above(mut file: Value) -> Value {
    if !list(&file["expect"], "packets")
        .iter()
        .any(|each| text_of(each, "package") == "SIBLING_CLAIMS")
    {
        return file;
    }
    let tops: Vec<String> = list(&file["case"], "nodes")
        .iter()
        .filter(|node| text_of(node, "type") == "GSN Strategy")
        .map(|node| text_of(node, "id").to_owned())
        .filter(|id| {
            !list(&file["case"], "links")
                .iter()
                .any(|link| text_of(link, "to") == id)
        })
        .collect();
    for id in tops {
        let goal = format!("Above{id}");
        if let Some(nodes) = file["case"]["nodes"].as_array_mut() {
            nodes.push(serde_json::json!({"id": goal, "type": "GSN Goal", "text": goal}));
        }
        if let Some(links) = file["case"]["links"].as_array_mut() {
            links.push(serde_json::json!({"from": goal, "to": id, "type": "supported_by"}));
        }
    }
    file
}

/// A case with counter claims that challenge nothing: each gets a goal to
/// challenge, at the end of the order. Forge reads a counter claim by the
/// challenge line that leaves it (V10), so one with none is a claim.
fn with_goals_challenged(mut file: Value) -> Value {
    let loose: Vec<String> = list(&file["case"], "nodes")
        .iter()
        .filter(|node| text_of(node, "type") == "GSN Counter Claim")
        .map(|node| text_of(node, "id").to_owned())
        .filter(|id| {
            !list(&file["case"], "relationship_challenges")
                .iter()
                .any(|each| text_of(each, "challenge") == id)
        })
        .filter(|id| {
            !list(&file["case"], "links")
                .iter()
                .any(|link| match text_of(link, "type") {
                    // Itself, or by an away element that repeats it.
                    "challenges" => {
                        let from = text_of(link, "from");
                        from == id
                            || list(&file["case"], "nodes").iter().any(|node| {
                                text_of(node, "id") == from && text_of(node, "cites") == id
                            })
                    }
                    // Written as a challenge too.
                    "supported_by" => text_of(link, "to") == id,
                    _ => false,
                })
        })
        .collect();
    for id in loose {
        let goal = format!("Challenged{id}");
        if let Some(nodes) = file["case"]["nodes"].as_array_mut() {
            nodes.push(serde_json::json!({"id": goal, "type": "GSN Goal", "text": goal}));
        }
        if let Some(links) = file["case"]["links"].as_array_mut() {
            links.push(serde_json::json!({"from": id, "to": goal, "type": "challenges"}));
        }
    }
    file
}

/// The cases about how a module or contract reference is typed, whose
/// modules they show nothing of: each is written, empty. Forge draws a
/// reference by the module it names (R27, R28), and one whose module is not
/// in the file by the lines that reach it (V40).
const HOLLOW_MODULES: [&str; 1] = ["packet-element-types"];

fn with_hollow_modules(mut file: Value) -> Value {
    let hollow = HOLLOW_MODULES.contains(&text_of(&file, "id"));
    file["case"]["hollow_modules"] = hollow.into();
    file
}

/// A payload as Forge words it: the names of `relationship_types` are the
/// tool's own, and the fixture gives those of its links.
fn in_forge_words(payload: &Value) -> Value {
    fn worded(name: &Value) -> Value {
        match name.as_str() {
            Some("supported_by") => "SupportedBy".into(),
            Some("in_context_of") => "InContextOf".into(),
            Some("challenges") => "Challenges".into(),
            Some("challenged_relationship_end") => "ChallengedRelationshipEnd".into(),
            _ => name.clone(),
        }
    }
    match payload {
        Value::Object(fields) => (fields.iter())
            .map(|(field, value)| {
                let value = match (field.as_str(), value) {
                    ("relationship_type", name) => worded(name),
                    ("relationship_types", Value::Array(names)) => {
                        names.iter().map(worded).collect()
                    }
                    _ => in_forge_words(value),
                };
                (field.clone(), value)
            })
            .collect::<serde_json::Map<_, _>>()
            .into(),
        Value::Array(items) => items.iter().map(in_forge_words).collect(),
        other => other.clone(),
    }
}

// Comparing --------------------------------------------------------------

/// An item of a case compared, and what is wrong with it, if anything.
struct Outcome {
    item: String,
    wrong: Option<String>,
}

/// A candidate as (check, element, missing), sorted.
type Row = (String, String, Vec<String>);

struct Read {
    document: sacm::model::Document,
    view: af_gsn::view::View,
}

fn read(file: &Value) -> Result<Read, String> {
    let text = xmi_of(&file["case"]);
    let document = sacm::xmi::read(
        text.as_bytes(),
        &sacm::xmi::ReadOptions::default().with_mode(sacm::xmi::Mode::Strict),
    )
    .map_err(|error| format!("not read: {error:?}"))?
    .into_document();
    let view = view(&document, "en");
    // Every node of the case is a node of the view, or nothing it expects
    // of one can be compared.
    let missing: Vec<&str> = list(&file["case"], "nodes")
        .iter()
        .map(|node| text_of(node, "id"))
        .filter(|id| !view.nodes.iter().any(|node| node.id == *id))
        .collect();
    if !missing.is_empty() {
        return Err(format!("not drawn as nodes: {missing:?}"));
    }
    Ok(Read { document, view })
}

fn prechecks_compared(file: &Value, held: &Read) -> Vec<Outcome> {
    let covers = strings(&file["covers"]);
    let ambiguous: BTreeSet<(String, String)> = list(&file["expect"], "ambiguous")
        .iter()
        .map(|each| {
            (
                text_of(each, "check").to_owned(),
                text_of(each, "element").to_owned(),
            )
        })
        .collect();
    let found: Vec<Row> = prechecks(&held.document, &held.view, catalogue())
        .into_iter()
        .map(|candidate| {
            (
                candidate.check.to_owned(),
                candidate.element,
                candidate
                    .missing
                    .iter()
                    .map(|field| (*field).to_owned())
                    .collect(),
            )
        })
        .collect();
    let expected: Vec<Row> = list(&file["expect"], "prechecks")
        .iter()
        .map(|each| {
            (
                text_of(each, "check").to_owned(),
                text_of(each, "element").to_owned(),
                strings(&each["missing"]),
            )
        })
        .collect();
    covers
        .iter()
        .map(|check| {
            let of = |rows: &[Row]| {
                let mut rows: Vec<Row> = rows
                    .iter()
                    .filter(|row| row.0 == *check)
                    .filter(|row| !ambiguous.contains(&(row.0.clone(), row.1.clone())))
                    .cloned()
                    .collect();
                rows.sort();
                rows
            };
            let (want, got) = (of(&expected), of(&found));
            let wrong = if !IMPLEMENTED.contains(&check.as_str()) {
                Some("not run by Forge".to_owned())
            } else if want == got {
                None
            } else {
                let show = |rows: &[Row]| {
                    rows.iter()
                        .map(|row| {
                            if row.2.is_empty() {
                                row.1.clone()
                            } else {
                                format!("{} missing {:?}", row.1, row.2)
                            }
                        })
                        .collect::<Vec<_>>()
                };
                Some(format!(
                    "expected {:?}, found {:?}",
                    show(&want),
                    show(&got)
                ))
            };
            Outcome {
                item: check.clone(),
                wrong,
            }
        })
        .collect()
}

/// The ids a field of a package carries: an element's `element_id`, an
/// assurance claim point's `to`, and a list of names (`CHILDREN`'s
/// `relationship_types`) as they are, so that its count is compared too.
fn ids_of(value: &Value) -> Vec<String> {
    match value {
        Value::String(id) => vec![id.clone()],
        Value::Array(items) => items
            .iter()
            .filter_map(|item| {
                item.as_str()
                    .or_else(|| item["element_id"].as_str())
                    .or_else(|| item["to"]["element_id"].as_str())
                    .map(str::to_owned)
            })
            .collect(),
        _ => Vec::new(),
    }
}

fn state_name(state: Availability) -> &'static str {
    match state {
        Availability::Withheld => "withheld",
        Availability::Available => "available",
        Availability::Partial => "partial",
        Availability::Empty => "empty",
        Availability::NotImplemented => "not_implemented",
    }
}

/// Compare the complete maps in contract 5 fixtures, including empty maps.
/// The order of links within each entry matters even for unordered fields.
fn compare_paths(expected: &Value, data: &serde_json::Map<String, Value>, wrong: &mut Vec<String>) {
    for (key, fields) in [
        ("via", ["supported_claims", "intermediates"]),
        ("support_origins", ["path_elements", "evidence_items"]),
        ("unavailable_citations", ["path_elements", "evidence_items"]),
    ] {
        let Some(want) = expected.get(key) else {
            continue;
        };
        let mut got = serde_json::Map::new();
        for field in fields {
            for item in data
                .get(field)
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                let value = if key == "unavailable_citations" {
                    if item["citation_unavailable"] != true {
                        continue;
                    }
                    &item["cites"]
                } else {
                    &item[key]
                };
                let id = text_of(item, "element_id");
                if got.insert(id.to_owned(), value.clone()).is_some() {
                    wrong.push(format!("{key}: repeated element {id}"));
                }
            }
        }
        let got = Value::Object(got);
        if &got != want {
            wrong.push(format!("{key} {got}, expected {want}"));
        }
    }
}

#[test]
fn path_maps_check_both_lists_and_the_order_of_each_elements_links() {
    use serde_json::json;
    let data = json!({
        "supported_claims": [{"element_id":"G", "via":["S"]}],
        "intermediates": [{"element_id":"S", "via":["E"]}],
        "path_elements": [{"element_id":"A", "support_origins":["G"], "cites":"X", "citation_unavailable":true}],
        "evidence_items": [{"element_id":"E", "support_origins":["G","J"]}]
    });
    let data = data.as_object().expect("package fields");
    let expected = json!({
        "via":{"G":["S"], "S":["E"]},
        "support_origins":{"A":["G"], "E":["G","J"]},
        "unavailable_citations":{"A":"X"}
    });
    let mut wrong = Vec::new();
    compare_paths(&expected, data, &mut wrong);
    assert!(wrong.is_empty(), "{wrong:?}");
    for mismatch in [
        json!({"via":{"G":["S"]}}),
        json!({"support_origins":{"A":["G"], "E":["J","G"]}}),
        json!({"unavailable_citations":{}}),
        json!({"unavailable_citations":{"A":"Y"}}),
    ] {
        wrong.clear();
        compare_paths(&mismatch, data, &mut wrong);
        assert_eq!(wrong.len(), 1, "{mismatch}");
    }
}

fn packet_compared(expected: &Value, built: &Result<Packet, String>) -> Option<String> {
    let name = text_of(expected, "package");
    let packet = match built {
        Ok(packet) => packet,
        Err(refused) => return Some(refused.clone()),
    };
    let Some(package) = packet.data_packages.iter().find(|each| each.id == name) else {
        return Some(format!(
            "not in the packet of profile {}",
            packet.profile.id
        ));
    };
    let mut wrong: Vec<String> = Vec::new();
    let state = state_name(package.state);
    if state != text_of(expected, "state") {
        let why = package
            .reason
            .as_ref()
            .map(|reason| format!(" ({} {:?})", reason.code, reason.arguments))
            .unwrap_or_default();
        wrong.push(format!(
            "state {state}{why}, expected {}; omitted {:?}",
            text_of(expected, "state"),
            package.omitted
        ));
    }
    if let Some(omitted) = expected["omitted"].as_object() {
        let want: BTreeMap<String, usize> = omitted
            .iter()
            .map(|(field, count)| (field.clone(), count.as_u64().unwrap_or(0) as usize))
            .collect();
        if want != package.omitted {
            wrong.push(format!("omitted {:?}, expected {want:?}", package.omitted));
        }
    }
    let data = package.data.clone().unwrap_or_default();
    compare_paths(expected, &data, &mut wrong);
    // The whole data as a tool sends it (contract 5.1.0's cases).
    if expected["payload"].is_object()
        && in_forge_words(&expected["payload"]) != Value::Object(data.clone())
    {
        wrong.push(format!(
            "payload {}, expected {}",
            serde_json::json!(data),
            expected["payload"]
        ));
    }
    let exact = text_of(expected, "order") == "exact";
    if let Some(fields) = in_forge_words(&expected["ids"]).as_object() {
        for (field, want) in fields {
            let Some(value) = data.get(field) else {
                if package.data.is_some() {
                    wrong.push(format!("no field {field}"));
                }
                continue;
            };
            let (mut got, mut want) = (ids_of(value), strings(want));
            if !exact {
                got.sort();
                want.sort();
            }
            if got != want {
                wrong.push(format!("{field} {got:?}, expected {want:?}"));
            }
        }
    }
    if let Some(details) = expected["details"].as_object() {
        for (field, items) in details {
            let sent = data.get(field).and_then(Value::as_array);
            for (element, want) in items.as_object().into_iter().flatten() {
                let got = sent
                    .into_iter()
                    .flatten()
                    .find(|item| item["element_id"] == element.as_str())
                    .map(|item| {
                        serde_json::json!({"distance": item["distance"], "through": item["through"]})
                    });
                if got.as_ref() != Some(want) {
                    wrong.push(format!(
                        "{field}.{element} {}, expected {want}",
                        got.map_or("absent".to_owned(), |got| got.to_string())
                    ));
                }
            }
        }
    }
    if let Some(counts) = expected["count"].as_object() {
        for (field, want) in counts {
            let got = data.get(field).map_or(0, |value| ids_of(value).len());
            if Some(got as u64) != want.as_u64() {
                wrong.push(format!(
                    "{field}: {got} elements, expected {want}: {:?}",
                    data.get(field).map(ids_of)
                ));
            }
        }
    }
    (!wrong.is_empty()).then(|| wrong.join("; "))
}

fn packets_compared(file: &Value, held: &Read) -> Vec<Outcome> {
    let terms = glossary(&held.document, "en");
    let review = Review::new();
    let current = BTreeSet::new();
    let case = Case {
        document: &held.document,
        view: &held.view,
        catalogue: catalogue(),
    };
    let mut built: BTreeMap<String, Result<Packet, String>> = BTreeMap::new();
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    list(&file["expect"], "packets")
        .iter()
        .map(|expected| {
            let element = text_of(expected, "element");
            let packet = built.entry(element.to_owned()).or_insert_with(|| {
                packet(
                    case,
                    Sources {
                        glossary: &terms,
                        review: &review,
                        current: &current,
                    },
                    element,
                    None,
                )
                .map_err(|refused| format!("no packet: {} {:?}", refused.code, refused.arguments))
            });
            let mut item = format!("{} of {element}", text_of(expected, "package"));
            let count = seen.entry(item.clone()).or_default();
            *count += 1;
            if *count > 1 {
                let _ = write!(item, " ({count})");
            }
            Outcome {
                item,
                wrong: packet_compared(expected, packet),
            }
        })
        .collect()
}

/// Every item of a fixture, compared.
fn compared(file: Value) -> Vec<Outcome> {
    let (file, cae) = gsn_only(file);
    let file = with_hollow_modules(with_goals_challenged(with_goals_above(file)));
    let mut outcomes = Vec::new();
    if cae > 0 {
        outcomes.push(Outcome {
            item: "cae".to_owned(),
            wrong: Some(format!("{cae} CAE nodes left out: Forge is GSN")),
        });
    }
    match read(&file) {
        Err(wrong) => outcomes.push(Outcome {
            item: "case".to_owned(),
            wrong: Some(wrong),
        }),
        Ok(held) => {
            outcomes.extend(prechecks_compared(&file, &held));
            outcomes.extend(packets_compared(&file, &held));
        }
    }
    outcomes
}

// The gaps ---------------------------------------------------------------

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Gaps {
    #[serde(default)]
    gap: Vec<Gap>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Gap {
    case: String,
    item: String,
    lane: String,
    reason: String,
    issue: Option<u32>,
    /// All that is wrong with the item, where the rest of it is to stay as
    /// expected.
    wrong: Option<String>,
}

/// The lanes of the plan that close a gap, and what else an entry may say.
const LANES: [&str; 8] = [
    "L2a",
    "L2b",
    "L3",
    "L6",
    "L7",
    "defect",
    "sccg",
    "out-of-scope",
];

fn gaps() -> Vec<Gap> {
    let path = root().join("testdata/sccg/conformance-gaps.toml");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("setup: {}: {error}", path.display()));
    let gaps: Gaps =
        toml::from_str(&text).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    gaps.gap
}

#[test]
fn g6_forge_answers_every_sccg_conformance_case_but_the_gaps_listed() {
    let gaps = gaps();
    let mut problems: Vec<String> = Vec::new();
    for gap in &gaps {
        if !LANES.contains(&gap.lane.as_str()) {
            problems.push(format!(
                "{} / {}: lane {} is none of {LANES:?}",
                gap.case, gap.item, gap.lane
            ));
        }
        if (gap.lane == "defect") != gap.issue.is_some() {
            problems.push(format!(
                "{} / {}: a defect names its issue, and only a defect",
                gap.case, gap.item
            ));
        }
        if gap.reason.trim().is_empty() {
            problems.push(format!("{} / {}: no reason", gap.case, gap.item));
        }
    }
    let mut listed: BTreeSet<(&str, &str)> = BTreeSet::new();
    for gap in &gaps {
        if !listed.insert((gap.case.as_str(), gap.item.as_str())) {
            problems.push(format!("{} / {}: listed twice", gap.case, gap.item));
        }
    }
    let mut met: BTreeSet<(String, String)> = BTreeSet::new();
    let (mut total, mut passing) = (0, 0);
    for (case, file) in fixtures() {
        for outcome in compared(file) {
            total += 1;
            let is_listed = listed.contains(&(case.as_str(), outcome.item.as_str()));
            match (&outcome.wrong, is_listed) {
                (None, false) => passing += 1,
                (None, true) => problems.push(format!(
                    "{case} / {}: passes, and is listed as a gap: take its entry off",
                    outcome.item
                )),
                (Some(wrong), false) => {
                    problems.push(format!("{case} / {}: {wrong}", outcome.item));
                }
                (Some(wrong), true) => {
                    let known = (gaps.iter())
                        .find(|gap| gap.case == case && gap.item == outcome.item)
                        .and_then(|gap| gap.wrong.as_ref());
                    if known.is_some_and(|known| known != wrong) {
                        problems.push(format!(
                            "{case} / {}: not only what its entry says: {wrong}",
                            outcome.item
                        ));
                    }
                }
            }
            met.insert((case.clone(), outcome.item));
        }
    }
    for gap in &gaps {
        if !met.contains(&(gap.case.clone(), gap.item.clone())) {
            problems.push(format!(
                "{} / {}: listed, and no such item of a case",
                gap.case, gap.item
            ));
        }
    }
    assert!(
        problems.is_empty(),
        "{} of {total} items pass; testdata/sccg/conformance-gaps.toml lists {}.\n{}",
        passing,
        gaps.len(),
        problems.join("\n")
    );
}

/// Every packet Forge builds of every node of every conformance case, not
/// only those a case expects one of, matches SCCG's published payload
/// schema (D6; #1397, L2b): each field of each package the type and shape
/// contract 4.0.0 gives it.
#[test]
fn d6_every_packet_of_every_conformance_case_matches_sccgs_payload_schema() {
    let payloads = payload_schema::Payloads::published(catalogue());
    let review = Review::new();
    let current = BTreeSet::new();
    let (mut checked, mut problems) = (0, Vec::new());
    for (case, file) in fixtures() {
        let (file, _) = gsn_only(file);
        let Ok(held) = read(&file) else {
            continue;
        };
        let terms = glossary(&held.document, "en");
        for node in &held.view.nodes {
            let built = packet(
                Case {
                    document: &held.document,
                    view: &held.view,
                    catalogue: catalogue(),
                },
                Sources {
                    glossary: &terms,
                    review: &review,
                    current: &current,
                },
                &node.id,
                None,
            );
            let Ok(built) = built else {
                continue;
            };
            checked += 1;
            problems.extend(
                payloads
                    .problems(&built)
                    .into_iter()
                    .map(|wrong| format!("{case}: {wrong}")),
            );
        }
    }
    assert!(checked > 500, "setup: {checked} packets");
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
