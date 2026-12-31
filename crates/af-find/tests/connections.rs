//! What a result is connected to (FN12 of `docs/architecture/find.md`).

use af_find::{Connection, Filters, Kind, Relation, Search, Texts, To, connections};
use af_gsn::view::{NodeKind, view};
use sacm::xmi::{self, Mode, ReadOptions};

const ELEMENTS: [NodeKind; 10] = [
    NodeKind::Goal,
    NodeKind::Strategy,
    NodeKind::Solution,
    NodeKind::Context,
    NodeKind::Assumption,
    NodeKind::Justification,
    NodeKind::ModuleReference,
    NodeKind::ContractReference,
    NodeKind::Choice,
    NodeKind::Neutral,
];

fn texts(name: &str) -> Texts {
    let path = format!("{}/../../testdata/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    read(&bytes)
}

fn read(bytes: &[u8]) -> Texts {
    let read = xmi::read(bytes, &ReadOptions::default().with_mode(Mode::Strict));
    let document = read
        .unwrap_or_else(|error| panic!("setup: {error:?}"))
        .into_document();
    Texts::new(&document, &view(&document, "en"), "en")
}

/// An element's id and identifier, and to how many it is connected in each way.
type Counted = (String, String, Vec<(Relation, usize)>);

/// Every element of the case.
fn elements(texts: &Texts) -> Vec<Counted> {
    let filters = Filters {
        kinds: ELEMENTS.map(Kind::Element).to_vec(),
        ..Filters::default()
    };
    let search = Search {
        reads: "en",
        limit: usize::MAX,
        filters: &filters,
        near: None,
    };
    let found = af_find::find(texts, "", search).unwrap_or_else(|_| panic!("too long"));
    let hits = found.groups.into_iter().flat_map(|group| group.hits);
    hits.map(|hit| (hit.id, hit.identifier, hit.connected))
        .collect()
}

fn id(texts: &Texts, identifier: &str) -> String {
    let all = elements(texts);
    let found = all.iter().find(|(_, shown, _)| shown == identifier);
    found.map_or_else(|| panic!("no {identifier}"), |(id, ..)| id.clone())
}

fn called(connection: &Connection) -> String {
    let to = match &connection.to {
        To::Element { identifier, .. } | To::Module { identifier, .. } => identifier.clone(),
        To::Document {
            name,
            version,
            date,
            ..
        } => {
            let parts = [name, version, date].into_iter().flatten();
            parts.map(String::as_str).collect::<Vec<_>>().join(" / ")
        }
        To::Location { address } => address.clone(),
    };
    let line = connection.line.as_ref();
    let line = line.map_or_else(String::new, |line| format!(" (line {line})"));
    let defeated = if connection.is_defeated {
        " defeated"
    } else {
        ""
    };
    let broken = if connection.is_line_defeated {
        " by a defeated line"
    } else {
        ""
    };
    format!("{to}{line}{defeated}{broken}")
}

fn of(texts: &Texts, identifier: &str) -> Vec<(Relation, Vec<String>)> {
    let all = connections(texts, &id(texts, identifier), "en");
    all.iter()
        .map(|each| (each.relation, each.to.iter().map(called).collect()))
        .collect()
}

/// As written, for a test to say what it expects.
fn shown(texts: &Texts, identifier: &str) -> String {
    let all = of(texts, identifier).into_iter();
    all.map(|(relation, to)| format!("{relation:?}: {}", to.join(", ")))
        .collect::<Vec<_>>()
        .join("; ")
}

const BRAKING: &str = "demo/braking/braking.sacm";

#[test]
fn an_element_is_connected_by_its_lines_its_challenges_first() {
    let texts = texts(BRAKING);
    assert_eq!(
        shown(&texts, "G6"),
        "ChallengedBy: CG1 defeated; Supports: S1; SupportedBy: Sn4"
    );
    assert_eq!(
        shown(&texts, "S2"),
        "Supports: G2; SupportedBy: G3, G4, G5; Context: J1"
    );
    assert_eq!(shown(&texts, "J1"), "InContextOf: S2");
    assert_eq!(
        shown(&texts, "CG1"),
        "ChallengedBy: CG2; Challenges: G6; SupportedBy: Sn5"
    );
}

#[test]
fn a_document_is_cited_once_whatever_its_location_and_by_whom_else_is_said() {
    let texts = texts(BRAKING);
    assert_eq!(
        shown(&texts, "Sn2"),
        "Supports: G4; Cites: Track test report TT-12 / 3 / 2026-10-02; SameDocument: Sn8, Sn7"
    );
}

#[test]
fn an_away_goal_leads_to_the_goal_it_repeats_and_back() {
    let texts = texts(BRAKING);
    let all = elements(&texts);
    let goals: Vec<&str> = all
        .iter()
        .filter(|(_, identifier, _)| identifier == "HG1")
        .map(|(id, ..)| id.as_str())
        .collect();
    let [away, own] = goals.as_slice() else {
        panic!("setup: {goals:?}");
    };
    let leads = |from: &str, relation: Relation| {
        let all = connections(&texts, from, "en");
        let to = all.into_iter().find(|each| each.relation == relation);
        to.and_then(|each| match each.to.into_iter().next()?.to {
            To::Element { id, module, .. } => Some((id, module.map(|(_, module)| module))),
            _ => None,
        })
    };
    let module = |name: &str| Some(name.to_owned());
    assert_eq!(
        leads(away, Relation::Cites),
        Some(((*own).to_owned(), module("Hazard analysis")))
    );
    assert_eq!(
        leads(own, Relation::CitedBy),
        Some(((*away).to_owned(), module("Braking function")))
    );
}

/// A challenge of a line is of the element the line leaves, and names the
/// other end: one of a challenge is of the challenger, not of what it
/// challenges.
#[test]
fn a_challenged_line_is_named_by_its_other_end() {
    let texts = texts("sacm/challenges.sacm.xmi");
    assert_eq!(
        shown(&texts, "g_top"),
        "ChallengedBy: cg_scope (line c_scope), cg_complete (line s_hazards); \
         SupportedBy: s_hazards; Context: c_scope, c_definition, a_maintained"
    );
    assert_eq!(
        shown(&texts, "cg_thin"),
        "ChallengedBy: cg_rebuttal (line g_trap); Challenges: g_trap; SupportedBy: sn_incident"
    );
    assert_eq!(
        shown(&texts, "g_trap"),
        "ChallengedBy: cg_thin, cg_sample (line sn_trials); Supports: s_hazards; \
         SupportedBy: sn_trials"
    );
}

#[test]
fn a_defeated_line_does_not_say_its_end_is_defeated() {
    let texts = texts("sacm/defeat.sacm.xmi");
    assert_eq!(shown(&texts, "G4"), "Supports: G1 by a defeated line",);
}

/// On every sample: seen from the other end each connection is there, the
/// other way round, and a result's counts are what it leads to.
#[test]
fn every_connection_leads_back() {
    use Relation as R;
    let mut seen = 0;
    let folder = format!("{}/../../testdata/sacm", env!("CARGO_MANIFEST_DIR"));
    let files = std::fs::read_dir(folder).unwrap_or_else(|error| panic!("setup: {error}"));
    for file in files.flatten() {
        let name = file.file_name().to_string_lossy().into_owned();
        // GSN Metamodel files are read another way.
        if !name.ends_with(".sacm.xmi") {
            continue;
        }
        let texts = texts(&format!("sacm/{name}"));
        for (id, identifier, connected) in elements(&texts) {
            let all = connections(&texts, &id, "en");
            let counts: Vec<_> = all
                .iter()
                .map(|each| (each.relation, each.to.len()))
                .collect();
            assert_eq!(connected, counts, "{name} {identifier}");
            for each in &all {
                let back = match each.relation {
                    R::ChallengedBy => R::Challenges,
                    R::Challenges => R::ChallengedBy,
                    R::Supports => R::SupportedBy,
                    R::SupportedBy => R::Supports,
                    R::Context => R::InContextOf,
                    R::InContextOf => R::Context,
                    R::Cites => R::CitedBy,
                    R::CitedBy => R::Cites,
                    R::SameDocument => R::SameDocument,
                };
                for to in &each.to {
                    let To::Element { id: other, .. } = &to.to else {
                        continue;
                    };
                    let there = connections(&texts, other, "en");
                    let returns = there.iter().any(|each| {
                        each.relation == back
                            && each.to.iter().any(
                                |to| matches!(&to.to, To::Element { id: first, .. } if *first == id),
                            )
                    });
                    assert!(returns, "{name} {identifier} {:?} {other}", each.relation);
                    seen += 1;
                }
            }
        }
    }
    assert!(seen > 500, "{seen}");
}

#[test]
fn what_is_no_element_or_not_there_is_connected_to_nothing() {
    let texts = texts(BRAKING);
    assert!(connections(&texts, "nope", "en").is_empty());
    let search = Search {
        reads: "en",
        limit: usize::MAX,
        filters: &Filters::default(),
        near: None,
    };
    let found = af_find::find(&texts, "hazard", search).unwrap_or_else(|_| panic!("too long"));
    let hits = found.groups.iter().flat_map(|group| &group.hits);
    let others: Vec<_> = hits
        .filter(|hit| !matches!(hit.kind, Kind::Element(_)))
        .collect();
    assert!(!others.is_empty(), "setup");
    assert!(others.iter().all(|hit| hit.connected.is_empty()));
}

const NO_NAMES: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case"><name lang="en" content="No names" />
<argumentPackage xmi:id="p"><name lang="en" content="Main" />
<argumentElement xmi:type="sacm:Claim" xmi:id="G1"><description xmi:id="d1"><content><value lang="en" content="The brakes hold." /><value lang="ja" content="JA1" /></content></description></argumentElement>
<argumentElement xmi:type="sacm:Claim" xmi:id="G2"><description xmi:id="d2"><content><value lang="en" content="The backup holds." /><value lang="ja" content="JA2" /></content></description></argumentElement>
<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1" referencedArtifactElement="R1"><description xmi:id="d3"><content><value lang="en" content="Test 7" /></content></description></argumentElement>
<argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1" source="G2" target="G1" />
<argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E1" source="Sn1" target="G2" />
</argumentPackage>
<artifactPackage xmi:id="a"><name lang="en" content="Documents" /><artifactElement xmi:type="sacm:Resource" xmi:id="R1"><location><value content="https://example.org/a/report.md#test-7" /></location></artifactElement></artifactPackage>
</sacm:AssuranceCasePackage>"#;

#[test]
fn an_element_without_a_name_says_what_it_states_and_a_location_is_no_name() {
    let texts = read(NO_NAMES.as_bytes());
    let stated = |reads: &str| {
        let all = connections(&texts, "G1", reads);
        match &all[0].to[0].to {
            To::Element { statement, .. } => statement.clone(),
            other => panic!("{other:?}"),
        }
    };
    let said = |text: &str, language: &str| Some((text.to_owned(), Some(language.to_owned())));
    assert_eq!(stated("en"), said("The backup holds.", "en"));
    assert_eq!(stated("ja"), said("JA2", "ja"));
    let cites = connections(&texts, "Sn1", "en");
    let address = "https://example.org/a/report.md#test-7".to_owned();
    assert_eq!(cites[1].to[0].to, To::Location { address });
}
