//! SCCG 0.12.0's conformance cases for the five pre-checks Forge runs (G6
//! of `docs/roadmap/sccg-0.12.md`, as far as #1397's L1 needs it): each
//! case of `external/safety-case-core-guidelines/conformance/cases` listed
//! below is written as SACM XMI, in node order, and the candidates of the
//! checks it `covers` must be exactly what it expects. The full harness,
//! every case and the packets, is lane L4.
//!
//! The cases left out need what this writer does not make (a Strategy with
//! no child, a module's interface, a module or contract reference) or what
//! the case has no carrier for in SACM (`cited_section`, `owner`, `status`;
//! V17, V18), or are CAE.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use af_gsn::view::view;
use af_sccg::built_in;
use af_sccg::prechecks::prechecks;
use sacm::xmi::{self, Mode, ReadOptions};
use serde_json::Value;

const CASES: [&str; 33] = [
    // AR.2: 0.12.0 counts only a child whose role is a claim.
    "ar2-supported-by-a-counter-claim",
    "ar2-through-strategy",
    "ar2-evidence-beside-sub-claim",
    "ar2-direct-evidence-only",
    // EV.1: a citation the case cannot follow ends the trace, not a
    // candidate.
    "ev1-citation-not-available",
    "ev1-away-goal-without-evidence",
    "ev1-away-solution",
    "ev1-citation-cycle",
    "ev1-evidence-in-another-module",
    "ev1-evidence-attached-as-context",
    "ev1-evidence-through-strategy",
    "ev1-no-evidence-path",
    "ev1-deliberately-undeveloped",
    // EV.4: a file that is not a document is precise; a path in the text
    // counts; evidence citing nothing is a candidate.
    "ev1-linked-but-vague-report",
    "ev4-broad-citation",
    "ev4-document-fragment",
    "ev4-file-name-without-separator-in-text",
    "ev4-located-in-text",
    "ev4-located-test-file",
    "ev4-marker-inside-a-word",
    "ev4-no-artifact-named",
    "ev4-path-in-text",
    // EV.7: evidence citing nothing has an item with none of the five.
    "ev7-draft-with-version",
    "ev7-empty-fields",
    "ev7-attribute-stated-in-text",
    "ev7-uncontrolled-reference",
    // EV.8: a version or a date in the item fixes the reference.
    "ev8-live-wiki-page",
    "ev8-marker-inside-a-word",
    "ev8-page-of-a-report",
    "ev8-snapshot",
    "ev8-version-only-in-the-item",
    // Read beside the others: a claim's checks on evidence-only support.
    "ar2-claim-to-sub-claim-gsn-only",
    "ev1-cycle-with-evidence",
];

fn case_file(id: &str) -> Value {
    let path = format!(
        "{}/../../external/safety-case-core-guidelines/conformance/cases/{id}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| {
        panic!("{path}: {error} (run `git submodule update --init external/safety-case-core-guidelines`)")
    });
    serde_json::from_str(&text).unwrap_or_else(|error| panic!("{path}: {error}"))
}

fn text_of<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap_or_default()
}

fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// The case as SACM XMI: a module per `module` (one, `main`, for a case of
/// none), each node in the case's order as GSN's mapping writes it, each
/// link as the assertion that carries it, an evidence item as a Resource
/// with its location and an Artifact with its version and date.
fn xmi_of(case: &Value) -> String {
    let nodes = case["nodes"].as_array().cloned().unwrap_or_default();
    let links = case["links"].as_array().cloned().unwrap_or_default();
    let kind: BTreeMap<String, String> = nodes
        .iter()
        .map(|node| {
            (
                text_of(node, "id").to_owned(),
                text_of(node, "type").to_owned(),
            )
        })
        .collect();
    let mut packages: Vec<String> = Vec::new();
    let mut elements: BTreeMap<String, String> = BTreeMap::new();
    let mut artifacts = String::new();
    let module_of =
        |node: &Value| -> String { node["module"].as_str().unwrap_or("main").to_owned() };
    for node in &nodes {
        let module = module_of(node);
        if !packages.contains(&module) {
            packages.push(module.clone());
        }
        let id = text_of(node, "id");
        let description = format!(
            r#"<description xmi:id="d_{id}"><content><value lang="en" content="{}"/></content></description>"#,
            escaped(text_of(node, "text"))
        );
        let citation = match node["cites"].as_str() {
            Some(cited) if kind.contains_key(cited) => {
                format!(
                    r#" isCitation="true" citedElement="{cited}" assertionDeclaration="asCited""#
                )
            }
            Some(_) => r#" isCitation="true" assertionDeclaration="asCited""#.to_owned(),
            None => String::new(),
        };
        let absent = node["cites"]
            .as_str()
            .filter(|cited| !kind.contains_key(*cited))
            .map(|cited| format!(r#"<citedElement href="elsewhere.sacm.xmi#{cited}"/>"#))
            .unwrap_or_default();
        let element = match text_of(node, "type") {
            "GSN Goal" | "GSN Counter Claim" => {
                let declaration = if node["undeveloped"].as_bool() == Some(true) {
                    r#" assertionDeclaration="needsSupport""#
                } else {
                    ""
                };
                format!(
                    r#"<argumentElement xmi:type="sacm:Claim" xmi:id="{id}"{citation}{declaration}><name content="{id}"/>{description}{absent}</argumentElement>"#
                )
            }
            "GSN Strategy" => format!(
                r#"<argumentElement xmi:type="sacm:ArgumentReasoning" xmi:id="{id}"><name content="{id}"/>{description}</argumentElement>"#
            ),
            "GSN Solution" => {
                let item = &node["evidence_item"];
                let mut cited = Vec::new();
                let location = text_of(item, "location");
                if !location.is_empty() {
                    let _ = write!(
                        artifacts,
                        r#"<artifactElement xmi:type="sacm:Resource" xmi:id="R_{id}"><name content="R_{id}"/><location xmi:id="l_{id}"><value lang="en" content="{}"/></location></artifactElement>"#,
                        escaped(location)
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
                if !attributes.is_empty() {
                    let _ = write!(
                        artifacts,
                        r#"<artifactElement xmi:type="sacm:Artifact" xmi:id="A_{id}"{attributes}><name content="A_{id}"/></artifactElement>"#
                    );
                    cited.push(format!("A_{id}"));
                }
                // Its GSN type recorded (R1): a Solution no line reaches is
                // still one.
                let tag = format!(
                    r#"<taggedValue xmi:id="tv_{id}"><key><value content="sacm.import.extensionType"/></key><content><value content="{{http://acwg.org/3.0/gsn}}Solution"/></content></taggedValue>"#
                );
                let referenced = if cited.is_empty() {
                    String::new()
                } else {
                    format!(r#" referencedArtifactElement="{}""#, cited.join(" "))
                };
                format!(
                    r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="{id}"{referenced}{citation}><name content="{id}"/>{tag}{description}</argumentElement>"#
                )
            }
            other => panic!("setup: a node of type {other} is not written here"),
        };
        elements.entry(module).or_default().push_str(&element);
    }
    // Links, each in the module of the node it leaves. A Strategy's are one
    // inference per child, through it, from the claim above it.
    let mut assertion = 0;
    let mut next = || {
        assertion += 1;
        format!("X{assertion}")
    };
    let module_by_id: BTreeMap<String, String> = nodes
        .iter()
        .map(|node| (text_of(node, "id").to_owned(), module_of(node)))
        .collect();
    let strategy = |id: &str| kind.get(id).is_some_and(|kind| kind == "GSN Strategy");
    for link in &links {
        let (from, to, type_) = (
            text_of(link, "from"),
            text_of(link, "to"),
            text_of(link, "type"),
        );
        if strategy(from) {
            continue;
        }
        let module = module_by_id.get(from).cloned().unwrap_or_default();
        let id = next();
        let written = match (type_, kind.get(to).map(String::as_str)) {
            ("in_context_of", _) => format!(
                r#"<argumentElement xmi:type="sacm:AssertedContext" xmi:id="{id}" source="{to}" target="{from}"><name content="{id}"/></argumentElement>"#
            ),
            ("supported_by", Some("GSN Solution")) => format!(
                r#"<argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="{id}" source="{to}" target="{from}"><name content="{id}"/></argumentElement>"#
            ),
            ("supported_by", Some("GSN Strategy")) => {
                let children: Vec<&str> = links
                    .iter()
                    .filter(|each| text_of(each, "from") == to)
                    .map(|each| text_of(each, "to"))
                    .collect();
                assert!(!children.is_empty(), "setup: a Strategy with no child");
                format!(
                    r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="{id}" source="{}" target="{from}" reasoning="{to}"><name content="{id}"/></argumentElement>"#,
                    children.join(" ")
                )
            }
            ("supported_by", Some("GSN Counter Claim")) => {
                // A counter claim is one that challenges: here, the claim
                // that has it as support.
                let counter = next();
                format!(
                    r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="{id}" source="{to}" target="{from}"><name content="{id}"/></argumentElement><argumentElement xmi:type="sacm:AssertedInference" xmi:id="{counter}" source="{to}" target="{from}" isCounter="true"><name content="{counter}"/></argumentElement>"#
                )
            }
            ("supported_by", _) => format!(
                r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="{id}" source="{to}" target="{from}"><name content="{id}"/></argumentElement>"#
            ),
            (other, _) => panic!("setup: a link of type {other} is not written here"),
        };
        elements.entry(module).or_default().push_str(&written);
    }
    let mut text = String::from(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case"><name content="Case"/>"#,
    );
    for module in &packages {
        let _ = write!(
            text,
            r#"<argumentPackage xmi:id="{module}"><name content="{module}"/>{}</argumentPackage>"#,
            elements.get(module).cloned().unwrap_or_default()
        );
    }
    if !artifacts.is_empty() {
        let _ = write!(
            text,
            r#"<artifactPackage xmi:id="artifacts"><name content="Artifacts"/>{artifacts}</artifactPackage>"#
        );
    }
    text.push_str("</sacm:AssuranceCasePackage>");
    text
}

/// A case's candidates, or what it expects, as (check, element, missing),
/// sorted.
type Row = (String, String, Vec<String>);

fn expected(file: &Value) -> Vec<Row> {
    let mut rows: Vec<Row> = file["expect"]["prechecks"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|each| {
            (
                text_of(each, "check").to_owned(),
                text_of(each, "element").to_owned(),
                each["missing"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect(),
            )
        })
        .collect();
    rows.sort();
    rows
}

fn found(file: &Value) -> Vec<Row> {
    let text = xmi_of(&file["case"]);
    let document = xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    )
    .unwrap_or_else(|error| panic!("setup: {error:?}\n{text}"))
    .into_document();
    let catalogue = built_in().unwrap_or_else(|error| panic!("{error:?}"));
    let covers: Vec<&str> = file["covers"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    let mut rows: Vec<Row> = prechecks(&document, &view(&document, "en"), catalogue)
        .into_iter()
        .filter(|candidate| covers.contains(&candidate.check))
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
    rows.sort();
    rows
}

/// The CAE nodes of `ar2-claim-to-sub-claim` left out: GSN alone.
fn gsn_only(mut file: Value) -> Value {
    let cae = |value: &Value| text_of(value, "type").starts_with("CAE");
    let dropped: Vec<String> = file["case"]["nodes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|node| cae(node))
        .map(|node| text_of(node, "id").to_owned())
        .collect();
    if let Some(nodes) = file["case"]["nodes"].as_array_mut() {
        nodes.retain(|node| !cae(node));
    }
    if let Some(links) = file["case"]["links"].as_array_mut() {
        links.retain(|link| !dropped.iter().any(|id| id == text_of(link, "from")));
    }
    if let Some(expect) = file["expect"]["prechecks"].as_array_mut() {
        expect.retain(|each| !dropped.iter().any(|id| id == text_of(each, "element")));
    }
    file
}

#[test]
fn g6_the_five_prechecks_answer_sccgs_conformance_cases() {
    let mut wrong = Vec::new();
    for id in CASES {
        let file = match id.strip_suffix("-gsn-only") {
            Some(base) => gsn_only(case_file(base)),
            None => case_file(id),
        };
        let (want, got) = (expected(&file), found(&file));
        if want != got {
            wrong.push(format!("{id}: expected {want:?}, found {got:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
