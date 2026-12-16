//! A pattern file and the two editors (pattern templates plan, T1: TP2,
//! TP3, TP19 to TP21; R24, W64 and W65 of `docs/standards/sacm-gsn-mapping.md`).
//!
//! A file whose every root is an abstract `AssuranceCasePackage` is a
//! pattern: a new one is written and read back strictly with no diagnostic,
//! and AF-GSN-011 says nothing in it. In a pattern file the uninstantiated
//! mark, the balls and their labels are set; in a case they are only
//! removed, and every adding command is refused with AF-EDIT-069, leaving
//! the document as it was. A case's repairs of AF-GSN-012 and 013 remove
//! notation and add none.

use af_gsn::commands::{
    AddError, Line, PatternNamed, Refusal, Repair, TextField, TextSet, balls, label_removal,
    new_pattern, repairs, set_ball, set_text, set_uninstantiated, uninstantiated_change,
};
use af_gsn::pattern::{PatternFile, PatternTopic, is_pattern, pattern};
use af_gsn::view::{MultiplicityKind, View, view};
use af_gsn::wellformed::{Rule, check};
use sacm::model::{Document, ElementKind as SacmKind};
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

const NAMED: PatternNamed<'static> = PatternNamed {
    identifier: "argument-over-each-item",
    version: "0.1",
};

fn strict(bytes: &[u8]) -> Document {
    match xmi::read(bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => {
            assert!(
                output.diagnostics().is_empty(),
                "the strict read reported {:?}",
                output.diagnostics()
            );
            output.document().clone()
        }
        Err(error) => panic!("a strict read refused the file: {error:?}"),
    }
}

fn sample(name: &str) -> Document {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    strict(&bytes)
}

fn written(document: &Document) -> String {
    xmi::write(document, &WriteOptions::default()).expect("written")
}

/// A file of `roots`, each the text of one element at its top.
fn file(roots: &[&str]) -> Document {
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<xmi:XMI xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001">
{}
</xmi:XMI>"#,
        roots.concat()
    );
    strict(text.as_bytes())
}

/// One root `AssuranceCasePackage` with `attributes`, holding `body` in an
/// argument package.
fn package(id: &str, attributes: &str, body: &str) -> String {
    format!(
        r#"<sacm:AssuranceCasePackage xmi:id="{id}"{attributes}><name content="{id}"/><argumentPackage xmi:id="{id}_p"><name content="P"/>{body}</argumentPackage></sacm:AssuranceCasePackage>"#
    )
}

fn single(attributes: &str, body: &str) -> Document {
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case"{attributes}>
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    {body}
  </argumentPackage>
</sacm:AssuranceCasePackage>"#
    );
    strict(text.as_bytes())
}

/// A case, its root concrete.
fn case(body: &str) -> Document {
    single("", body)
}

/// A pattern file (TP2).
fn pattern_of(body: &str) -> Document {
    single(r#" isAbstract="true""#, body)
}

fn element(kind: &str, id: &str, attributes: &str, body: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:{kind}" xmi:id="{id}"{attributes}><name content="{id}"/>{body}</argumentElement>"#
    )
}

fn tag(id: &str, key: &str, value: &str) -> String {
    format!(
        r#"<taggedValue xmi:id="{id}"><key><value content="{key}"/></key><content><value content="{value}"/></content></taggedValue>"#
    )
}

/// The label of a ball as R18 reads it: a constraint, and the tag naming it.
fn label(constraint: &str, text: &str) -> String {
    format!(
        r#"<implementationConstraint xmi:id="{constraint}"><content><value lang="en" content="{text}"/></content></implementationConstraint>{}"#,
        tag(
            &format!("{constraint}_tag"),
            "assuranceForge.gsn.multiplicity.label",
            constraint
        )
    )
}

fn ball(id: &str, kind: &str) -> String {
    tag(id, "assuranceForge.gsn.multiplicity", kind)
}

/// `g` supports `plain` and `concrete`; `concrete` carries a ball another
/// tool wrote on it with no mark; `marked` is uninstantiated with nothing
/// that needs it; `hollow` is a concrete node on a hollow ball with a label
/// (AF-GSN-012 and 013 both).
fn argument(root: fn(&str) -> Document) -> Document {
    root(
        &[
            element("Claim", "g", "", ""),
            element("Claim", "plain", "", ""),
            element("Claim", "concrete", "", &ball("tv_c", "many")),
            element("Claim", "marked", r#" isAbstract="true""#, ""),
            element(
                "Claim",
                "hollow",
                "",
                &format!(
                    "{}{}",
                    label("ic_h", "one per hazard"),
                    ball("tv_h", "optional")
                ),
            ),
            element(
                "AssertedInference",
                "i_plain",
                r#" source="plain" target="g""#,
                "",
            ),
            element(
                "AssertedInference",
                "i_concrete",
                r#" source="concrete" target="g""#,
                "",
            ),
            element(
                "AssertedInference",
                "i_marked",
                r#" source="marked" target="g""#,
                "",
            ),
            element(
                "AssertedInference",
                "i_hollow",
                r#" source="hollow" target="g""#,
                "",
            ),
        ]
        .concat(),
    )
}

fn line<'a>(relationship: &'a str, to: &'a str) -> Line<'a> {
    Line {
        relationship,
        from: "g",
        to,
    }
}

fn refused(result: Result<TextSet, AddError>) -> Refusal {
    match result {
        Err(AddError::Refused(refusal)) => refusal,
        Err(other) => panic!("not a refusal: {other}"),
        Ok(TextSet::Changed(_)) => panic!("changed"),
        Ok(TextSet::Unchanged) => panic!("unchanged, not refused"),
    }
}

fn changed(result: Result<TextSet, AddError>) {
    match result {
        Ok(TextSet::Changed(_)) => {}
        Ok(TextSet::Unchanged) => panic!("unchanged"),
        Err(error) => panic!("refused: {error}"),
    }
}

/// The ids of the abstract elements, and of every multiplicity and label tag.
fn notation(document: &Document) -> (Vec<String>, Vec<String>) {
    let abstract_ids = document
        .elements()
        .filter(|element| element.is_abstract())
        .map(|element| element.id().as_str().to_owned())
        .collect();
    let tags = document
        .elements()
        .filter(|element| element.kind() == SacmKind::TaggedValue)
        .filter(|element| {
            element
                .key()
                .and_then(|key| key.values().first())
                .and_then(|value| value.content())
                .is_some_and(|key| key.starts_with("assuranceForge.gsn.multiplicity"))
        })
        .map(|element| element.id().as_str().to_owned())
        .collect();
    (abstract_ids, tags)
}

fn rules(document: &Document) -> Vec<Rule> {
    check(document, &view(document, "en"))
        .into_iter()
        .map(|finding| finding.rule)
        .collect()
}

// --- A pattern file (TP2, TP3, R24, W64) ---

#[test]
fn a_new_pattern_is_an_abstract_case_package_with_its_identifier_and_version() {
    let made = new_pattern("New pattern", "Main argument", NAMED).expect("made");
    let document = &made.document;
    let roots: Vec<_> = document.roots().collect();
    assert_eq!(roots.len(), 1);
    assert_eq!(roots[0].kind(), SacmKind::AssuranceCasePackage);
    assert!(roots[0].is_abstract(), "TP2: the root is abstract");
    assert!(is_pattern(document));
    assert_eq!(
        pattern(document, "en"),
        Some(PatternFile {
            name: Some("New pattern".to_owned()),
            identifier: Some("argument-over-each-item".to_owned()),
            version: Some("0.1".to_owned()),
            description: Vec::new(),
        })
    );
    // W51's one Goal, G1, concrete: whether it is uninstantiated is the
    // author's to say.
    let shown = view(document, "en");
    assert_eq!(shown.nodes.len(), 1);
    assert_eq!(shown.nodes[0].identifier, "G1");
    assert!(!shown.nodes[0].uninstantiated);
    // Nothing else is abstract: the argument package is not.
    assert_eq!(notation(document).0, [roots[0].id().as_str().to_owned()]);
}

#[test]
fn a_new_pattern_is_written_and_read_back_strictly_with_no_diagnostic() {
    let made = new_pattern("New pattern", "Main argument", NAMED).expect("made");
    let text = written(&made.document);
    let read = strict(text.as_bytes());
    assert_eq!(read, made.document, "reads back as made");
    assert!(sacm::validation::validate(&read).is_empty());
    assert_eq!(written(&read), text, "writes the same bytes again");
    assert!(is_pattern(&read));
    assert_eq!(pattern(&read, "en"), pattern(&made.document, "en"));
}

#[test]
fn a_blank_identifier_or_version_is_not_written_and_the_texts_are_trimmed() {
    let made = new_pattern(
        "P",
        "Main argument",
        PatternNamed {
            identifier: "  id  ",
            version: "   ",
        },
    )
    .expect("made");
    let read = pattern(&made.document, "en").expect("a pattern");
    assert_eq!(read.identifier.as_deref(), Some("id"));
    assert_eq!(read.version, None);
    assert!(!written(&made.document).contains("assuranceForge.pattern.version"));
}

#[test]
fn the_fixture_is_a_pattern_read_strictly_with_no_diagnostic_and_no_af_gsn_011() {
    let document = sample("pattern-file.sacm.xmi");
    assert!(sacm::validation::validate(&document).is_empty());
    assert_eq!(
        pattern(&document, "en"),
        Some(PatternFile {
            name: Some("Argument over each command".to_owned()),
            identifier: Some("argument-over-each-command".to_owned()),
            version: Some("1.0".to_owned()),
            // T2 (R33): the intent and the applicability it holds.
            description: vec![
                (
                    PatternTopic::Intent,
                    "Argue that each command of a shell is safe by one branch per command."
                        .to_owned()
                ),
                (
                    PatternTopic::Applicability,
                    "A shell whose commands are listed, each with the arguments it accepts."
                        .to_owned()
                ),
                // T3: the consequences, so that no pattern check (TP8) has
                // anything to say of it.
                (
                    PatternTopic::Consequences,
                    "Each command's tests of refused arguments are to be found or written."
                        .to_owned()
                ),
            ],
        })
    );
    let found = rules(&document);
    assert!(!found.contains(&Rule::PatternNotation), "{found:?}");
    // The same argument in a case is pattern notation (§1:3.1.3).
    let in_a_case = sample("pattern.sacm.xmi");
    assert!(!is_pattern(&in_a_case));
    assert!(rules(&in_a_case).contains(&Rule::PatternNotation));
    // It draws the same: the file's being a pattern changes no node.
    assert_eq!(
        view(&document, "en").nodes,
        view(&in_a_case, "en").nodes,
        "drawn alike"
    );
}

#[test]
fn a_file_is_a_pattern_only_when_every_root_is_an_abstract_case_package() {
    let abstract_root = package("a", r#" isAbstract="true""#, "");
    let concrete_root = package("b", "", "");
    assert!(is_pattern(&file(&[&abstract_root])));
    assert!(is_pattern(&file(&[
        &abstract_root,
        &package("c", r#" isAbstract="true""#, "")
    ])));
    // A mix is a case: a pattern package beside a case's.
    assert!(!is_pattern(&file(&[&abstract_root, &concrete_root])));
    assert!(!is_pattern(&file(&[&concrete_root])));
    // An abstract root of another kind is no pattern.
    assert!(!is_pattern(&file(&[
        r#"<sacm:ArgumentPackage xmi:id="ap" isAbstract="true"><name content="P"/></sacm:ArgumentPackage>"#
    ])));
    // A sub-package that is abstract does not make the file a pattern.
    let nested = r#"<sacm:AssuranceCasePackage xmi:id="outer"><name content="O"/><assuranceCasePackage xmi:id="inner" isAbstract="true"><name content="I"/></assuranceCasePackage></sacm:AssuranceCasePackage>"#;
    assert!(!is_pattern(&file(&[nested])));
    assert_eq!(pattern(&file(&[&concrete_root]), "en"), None);
    assert!(!is_pattern(&Document::new()));
}

// --- In a case, only removal (TP20, W65, AF-EDIT-069) ---

#[test]
fn a_case_refuses_every_adding_command_and_is_left_byte_identical() {
    // From a hand-made case, and from the 99-command case of the pattern
    // plan, which holds notation from the file.
    let built = argument(case);
    let sample = sample("pattern.sacm.xmi");
    for document in [built, sample] {
        let before = written(&document);
        let shown: View = view(&document, "en");
        let each = |what: &str, run: &dyn Fn(&mut Document, &View) -> Result<TextSet, AddError>| {
            let mut edited = document.clone();
            assert_eq!(
                refused(run(&mut edited, &shown)),
                Refusal::PatternOnly,
                "{what}"
            );
            assert_eq!(Refusal::PatternOnly.code(), "AF-EDIT-069");
            assert_eq!(edited, document, "{what}: the document changed");
            assert_eq!(written(&edited), before, "{what}: the bytes changed");
        };
        // A concrete node of each file, a line into one with no ball, and
        // one into a node with a solid ball.
        let concrete = shown
            .nodes
            .iter()
            .find(|node| !node.uninstantiated)
            .expect("a concrete node")
            .id
            .clone();
        let bare = shown
            .edges
            .iter()
            .find(|edge| edge.multiplicity.is_none() && !edge.to_relationship)
            .expect("a line with no ball")
            .clone();
        let solid = shown
            .edges
            .iter()
            .find(|edge| {
                edge.multiplicity
                    .as_ref()
                    .is_some_and(|ball| ball.kind == MultiplicityKind::Many)
            })
            .expect("a solid ball")
            .clone();
        each("the mark", &|edited, shown| {
            set_uninstantiated(edited, shown, &concrete, true)
        });
        for kind in [MultiplicityKind::Many, MultiplicityKind::Optional] {
            each("a ball on a line with none", &|edited, shown| {
                let line = Line {
                    relationship: &bare.relationship,
                    from: &bare.from,
                    to: &bare.to,
                };
                set_ball(edited, shown, line, Some(kind))
            });
            // Changing a ball the file has is setting one too, and so is
            // the ball it has on a concrete node, which the ball would
            // mark; on an abstract one it changes nothing (W65).
            let solid_marked = shown
                .nodes
                .iter()
                .any(|node| node.id == solid.to && node.uninstantiated);
            if kind == MultiplicityKind::Many && solid_marked {
                continue;
            }
            each("a ball on a line with one", &|edited, shown| {
                let line = Line {
                    relationship: &solid.relationship,
                    from: &solid.from,
                    to: &solid.to,
                };
                set_ball(edited, shown, line, Some(kind))
            });
        }
        each("a label", &|edited, shown| {
            set_text(
                edited,
                shown,
                &solid.to,
                TextField::MultiplicityLabel,
                "one per item",
                "en",
            )
        });
        // What the menus ask says the same.
        assert_eq!(
            uninstantiated_change(&document, &shown, &concrete, true),
            Err(Refusal::PatternOnly)
        );
        let offered = balls(
            &document,
            &shown,
            Line {
                relationship: &bare.relationship,
                from: &bare.from,
                to: &bare.to,
            },
        )
        .expect("balls");
        assert_eq!(
            offered.choices,
            [
                (None, None),
                (Some(MultiplicityKind::Many), Some(Refusal::PatternOnly)),
                (Some(MultiplicityKind::Optional), Some(Refusal::PatternOnly)),
            ]
        );
        assert!(!offered.removable, "no ball to remove there");
    }
}

#[test]
fn a_case_removes_the_mark_a_ball_and_a_label() {
    let document = sample("pattern.sacm.xmi");
    let shown = view(&document, "en");
    let solid = shown
        .edges
        .iter()
        .find(|edge| {
            edge.multiplicity
                .as_ref()
                .is_some_and(|ball| ball.kind == MultiplicityKind::Many && ball.label.is_some())
        })
        .expect("a labelled solid ball")
        .clone();
    let line = Line {
        relationship: &solid.relationship,
        from: &solid.from,
        to: &solid.to,
    };
    assert!(balls(&document, &shown, line).expect("balls").removable);
    // An empty label removes it: the ball and the mark stay.
    let mut unlabelled = document.clone();
    changed(set_text(
        &mut unlabelled,
        &shown,
        &solid.to,
        TextField::MultiplicityLabel,
        "",
        "en",
    ));
    let after = view(&unlabelled, "en");
    let edge = after
        .edges
        .iter()
        .find(|edge| edge.to == solid.to)
        .expect("the line");
    assert_eq!(
        edge.multiplicity
            .as_ref()
            .map(|ball| (ball.kind, ball.label.clone())),
        Some((MultiplicityKind::Many, None))
    );
    assert!(unlabelled.get(&solid.to).expect("node").is_abstract());
    // None removes the ball, with its label; the mark stays.
    let mut unballed = document.clone();
    changed(set_ball(&mut unballed, &shown, line, None));
    let after = view(&unballed, "en");
    assert!(
        after
            .edges
            .iter()
            .filter(|edge| edge.to == solid.to)
            .all(|edge| edge.multiplicity.is_none())
    );
    assert!(unballed.get(&solid.to).expect("node").is_abstract());
    // Then the mark is cleared, nothing needing it but the element's own
    // constraints, which are not the label's: the 99-command Goal keeps
    // one (AF-EDIT-050). A mark nothing needs is cleared.
    let marked = argument(case);
    let mut cleared = marked.clone();
    changed(set_uninstantiated(
        &mut cleared,
        &view(&marked, "en"),
        "marked",
        false,
    ));
    assert!(!cleared.get("marked").expect("node").is_abstract());
    // Each leaves the file as valid as it was: the 99-command case is
    // valid, and the hand-made one holds another tool's label on a concrete
    // node (SACM-ABS-001) before and after.
    assert!(sacm::validation::validate(&document).is_empty());
    for edited in [unlabelled, unballed] {
        assert!(sacm::validation::validate(&edited).is_empty());
    }
    assert_eq!(
        sacm::validation::validate(&cleared).len(),
        sacm::validation::validate(&marked).len()
    );
}

#[test]
fn a_hollow_balls_label_is_removed_by_an_empty_label_in_a_case() {
    let document = argument(case);
    let shown = view(&document, "en");
    assert_eq!(label_removal(&document, &shown, "hollow"), Ok(true));
    assert_eq!(
        label_removal(&document, &shown, "plain"),
        Err(Refusal::NoSolidBall)
    );
    let mut edited = document.clone();
    changed(set_text(
        &mut edited,
        &shown,
        "hollow",
        TextField::MultiplicityLabel,
        "",
        "en",
    ));
    assert!(edited.get("ic_h").is_none() && edited.get("ic_h_tag").is_none());
    assert!(edited.get("tv_h").is_some(), "the ball stays");
    assert!(
        !edited.get("hollow").expect("node").is_abstract(),
        "no mark"
    );
}

// --- In a pattern file, the pattern editor's commands (TP19) ---

#[test]
fn a_pattern_file_takes_the_mark_a_ball_and_a_label() {
    let document = argument(pattern_of);
    let shown = view(&document, "en");
    let mut edited = document.clone();
    changed(set_uninstantiated(&mut edited, &shown, "g", true));
    let shown = view(&edited, "en");
    changed(set_ball(
        &mut edited,
        &shown,
        line("i_plain", "plain"),
        Some(MultiplicityKind::Many),
    ));
    let shown = view(&edited, "en");
    changed(set_text(
        &mut edited,
        &shown,
        "plain",
        TextField::MultiplicityLabel,
        "one per item",
        "en",
    ));
    let shown = view(&edited, "en");
    changed(set_ball(
        &mut edited,
        &shown,
        line("i_marked", "marked"),
        Some(MultiplicityKind::Optional),
    ));
    let after = view(&edited, "en");
    let ball = |to: &str| {
        after
            .edges
            .iter()
            .find(|edge| edge.to == to)
            .and_then(|edge| edge.multiplicity.as_ref())
            .map(|ball| (ball.kind, ball.label.clone()))
    };
    assert_eq!(
        ball("plain"),
        Some((MultiplicityKind::Many, Some("one per item".to_owned())))
    );
    assert_eq!(ball("marked"), Some((MultiplicityKind::Optional, None)));
    assert!(
        after
            .nodes
            .iter()
            .any(|node| node.id == "g" && node.uninstantiated)
    );
    // Still a pattern, written and read back strictly.
    let again = strict(written(&edited).as_bytes());
    assert!(is_pattern(&again));
    let offered =
        balls(&document, &view(&document, "en"), line("i_plain", "plain")).expect("balls");
    assert!(offered.choices.iter().all(|(_, refusal)| refusal.is_none()));
}

#[test]
fn af_gsn_011_is_raised_in_a_case_and_not_in_a_pattern_file() {
    assert!(rules(&argument(case)).contains(&Rule::PatternNotation));
    let found = rules(&argument(pattern_of));
    assert!(!found.contains(&Rule::PatternNotation), "{found:?}");
    // AF-GSN-012 and 013 are raised in both (TP8).
    for document in [argument(case), argument(pattern_of)] {
        let found = rules(&document);
        assert!(found.contains(&Rule::BallOnInstantiated));
        assert!(found.contains(&Rule::LabelOnHollowBall));
    }
}

// --- The repairs (TP20) ---

/// Every repair of `rule` in `document`, as offered.
fn offered(document: &Document, rule: Rule) -> Vec<Repair> {
    let shown = view(document, "en");
    check(document, &shown)
        .into_iter()
        .filter(|finding| finding.rule == rule)
        .flat_map(|finding| repairs(document, &shown, &finding))
        .collect()
}

fn make(document: &mut Document, repair: &Repair) {
    let now = view(document, "en");
    let result = match repair {
        Repair::RemoveBall {
            relationship,
            from,
            to,
            refusal: None,
            ..
        } => set_ball(
            document,
            &now,
            Line {
                relationship,
                from,
                to,
            },
            None,
        ),
        Repair::ClearLabel {
            element,
            refusal: None,
        } => set_text(
            document,
            &now,
            element,
            TextField::MultiplicityLabel,
            "",
            "en",
        ),
        other => panic!("not a case's repair: {other:?}"),
    };
    changed(result);
}

#[test]
fn a_case_repairs_a_ball_on_a_concrete_node_by_removing_the_ball() {
    let document = argument(case);
    let repairs = offered(&document, Rule::BallOnInstantiated);
    assert!(repairs.contains(&Repair::RemoveBall {
        relationship: "i_concrete".to_owned(),
        from: "g".to_owned(),
        to: "concrete".to_owned(),
        labelled: false,
        unmarks: false,
        refusal: None,
    }));
    assert!(
        repairs
            .iter()
            .all(|repair| matches!(repair, Repair::RemoveBall { .. })),
        "no mark offered in a case: {repairs:?}"
    );
    let (abstract_before, _) = notation(&document);
    let mut repaired = document.clone();
    make(&mut repaired, &repairs[0]);
    let (abstract_after, tags_after) = notation(&repaired);
    assert_eq!(abstract_after, abstract_before, "no mark added");
    assert!(!tags_after.contains(&"tv_c".to_owned()), "the ball went");
    assert!(!repaired.get("concrete").expect("node").is_abstract());
}

#[test]
fn a_case_does_not_offer_removing_a_ball_xmi_metadata_names() {
    // #799: libSACM does not delete the ball's tag while XMI metadata names
    // it, so the repair is offered refused, as set_ball(None) refuses it.
    let text = written(&argument(case));
    let body = text.find("?>").map_or(text.as_str(), |at| &text[at + 2..]);
    let named = format!(
        r#"<xmi:XMI xmlns:xmi="http://www.omg.org/spec/XMI/20131001"><xmi:Add addition="tv_c"/>{body}</xmi:XMI>"#
    );
    let document = strict(named.as_bytes());
    let repairs = offered(&document, Rule::BallOnInstantiated);
    let refused = Repair::RemoveBall {
        relationship: "i_concrete".to_owned(),
        from: "g".to_owned(),
        to: "concrete".to_owned(),
        labelled: false,
        unmarks: false,
        refusal: Some(Refusal::NamedByMetadata),
    };
    assert!(repairs.contains(&refused), "{repairs:?}");
    let mut edited = document.clone();
    let line = Line {
        relationship: "i_concrete",
        from: "g",
        to: "concrete",
    };
    let shown = view(&document, "en");
    assert!(matches!(
        set_ball(&mut edited, &shown, line, None),
        Err(AddError::Refused(Refusal::NamedByMetadata))
    ));
    assert!(edited == document, "unchanged");
}

#[test]
fn a_labelled_hollow_ball_on_a_concrete_node_offers_both_repairs_and_adds_no_notation() {
    let document = argument(case);
    let found = check(&document, &view(&document, "en"));
    let about_hollow = |rule: Rule| {
        found.iter().any(|finding| {
            finding.rule == rule && finding.nodes.get(1).map(String::as_str) == Some("hollow")
        })
    };
    assert!(about_hollow(Rule::BallOnInstantiated));
    assert!(about_hollow(Rule::LabelOnHollowBall));
    let remove_ball = Repair::RemoveBall {
        relationship: "i_hollow".to_owned(),
        from: "g".to_owned(),
        to: "hollow".to_owned(),
        labelled: true,
        unmarks: false,
        refusal: None,
    };
    let clear_label = Repair::ClearLabel {
        element: "hollow".to_owned(),
        refusal: None,
    };
    assert!(offered(&document, Rule::BallOnInstantiated).contains(&remove_ball));
    assert_eq!(
        offered(&document, Rule::LabelOnHollowBall),
        std::slice::from_ref(&clear_label)
    );
    let (abstract_before, tags_before) = notation(&document);

    // Removing the ball takes the label with it.
    let mut unballed = document.clone();
    make(&mut unballed, &remove_ball);
    let (abstract_after, tags_after) = notation(&unballed);
    assert_eq!(abstract_after, abstract_before, "no mark added");
    assert!(
        tags_after.iter().all(|tag| tags_before.contains(tag)),
        "no tag added"
    );
    assert!(unballed.get("tv_h").is_none() && unballed.get("ic_h").is_none());
    let left = rules(&unballed);
    let shown = view(&unballed, "en");
    assert!(
        !check(&unballed, &shown)
            .iter()
            .any(|finding| finding.nodes.get(1).map(String::as_str) == Some("hollow")),
        "{left:?}"
    );

    // Removing the label alone leaves the hollow ball and no mark: the
    // ball on a concrete node is still AF-GSN-012, repaired apart.
    let mut unlabelled = document.clone();
    make(&mut unlabelled, &clear_label);
    let (abstract_after, tags_after) = notation(&unlabelled);
    assert_eq!(abstract_after, abstract_before, "no mark added");
    assert!(
        tags_after.iter().all(|tag| tags_before.contains(tag)),
        "no tag added"
    );
    assert!(unlabelled.get("tv_h").is_some(), "the hollow ball stays");
    assert!(unlabelled.get("ic_h").is_none(), "the label went");
    let after = check(&unlabelled, &view(&unlabelled, "en"));
    assert!(
        !after
            .iter()
            .any(|finding| finding.rule == Rule::LabelOnHollowBall)
    );
    assert!(after.iter().any(|finding| {
        finding.rule == Rule::BallOnInstantiated
            && finding.nodes.get(1).map(String::as_str) == Some("hollow")
    }));
}

#[test]
fn a_pattern_file_keeps_the_pattern_editors_repairs() {
    let document = argument(pattern_of);
    let marks = offered(&document, Rule::BallOnInstantiated);
    assert!(!marks.is_empty());
    assert!(
        marks
            .iter()
            .all(|repair| matches!(repair, Repair::MarkUninstantiated { refusal: None, .. })),
        "{marks:?}"
    );
    assert_eq!(
        offered(&document, Rule::LabelOnHollowBall),
        [Repair::RemoveLabel {
            relationship: "i_hollow".to_owned(),
            from: "g".to_owned(),
            to: "hollow".to_owned(),
            marks: true,
            refusal: None,
        }]
    );
}

#[test]
fn a_case_answers_unchanged_for_the_ball_a_line_has_and_refuses_another() {
    // In a case the ball a line already carries, on an abstract node, adds
    // nothing, as marking a marked node adds nothing; another kind is
    // refused (W65).
    let document = sample("pattern.sacm.xmi");
    let shown = view(&document, "en");
    let solid = shown
        .edges
        .iter()
        .find(|edge| {
            edge.multiplicity
                .as_ref()
                .is_some_and(|ball| ball.kind == MultiplicityKind::Many)
        })
        .expect("a solid ball")
        .clone();
    let line = Line {
        relationship: &solid.relationship,
        from: &solid.from,
        to: &solid.to,
    };
    let mut held = document.clone();
    assert!(matches!(
        set_ball(&mut held, &shown, line, Some(MultiplicityKind::Many)),
        Ok(TextSet::Unchanged)
    ));
    assert_eq!(
        refused(set_ball(
            &mut held,
            &shown,
            line,
            Some(MultiplicityKind::Optional)
        )),
        Refusal::PatternOnly
    );
    assert_eq!(written(&held), written(&document));
}

#[test]
fn a_pattern_with_no_name_says_none() {
    let document = file(&[&package("a", r#" isAbstract="true""#, "")
        .replace(r#"<name content="a"/>"#, r#"<name content="  "/>"#)]);
    assert!(is_pattern(&document));
    assert_eq!(
        pattern(&document, "en"),
        Some(PatternFile {
            name: None,
            identifier: None,
            version: None,
            description: Vec::new(),
        })
    );
}

#[test]
fn a_case_answers_a_line_to_a_node_under_several_parents_with_nothing_offered() {
    // `both` is under `g` and `sub`, with no ball: in a case the adding
    // choices say AF-EDIT-069, None says there is nothing to remove there,
    // and nothing is removable, so the menu shows no Multiplicity (W65). A
    // pattern file refuses the line as before (PT7).
    let body = [
        element("Claim", "g", "", ""),
        element("Claim", "sub", "", ""),
        element("Claim", "both", "", ""),
        element("AssertedInference", "i1", r#" source="sub" target="g""#, ""),
        element(
            "AssertedInference",
            "i2",
            r#" source="both" target="g""#,
            "",
        ),
        element(
            "AssertedInference",
            "i3",
            r#" source="both" target="sub""#,
            "",
        ),
    ]
    .concat();
    let line = Line {
        relationship: "i2",
        from: "g",
        to: "both",
    };
    let in_case = case(&body);
    let offered = balls(&in_case, &view(&in_case, "en"), line).expect("answered in a case");
    assert_eq!(
        offered.choices,
        [
            (None, Some(Refusal::BallOnSeveralParents)),
            (Some(MultiplicityKind::Many), Some(Refusal::PatternOnly)),
            (Some(MultiplicityKind::Optional), Some(Refusal::PatternOnly)),
        ]
    );
    assert!(!offered.removable);
    let in_pattern = pattern_of(&body);
    assert_eq!(
        balls(&in_pattern, &view(&in_pattern, "en"), line).err(),
        Some(Refusal::BallOnSeveralParents)
    );
}

/// A pattern whose `g` is supported by `hollow`, on a hollow ball, and by
/// `solid`, a concrete node on a solid ball, each with a label in English
/// and Japanese.
fn two_language_labels() -> Document {
    let both = |constraint: &str| {
        format!(
            r#"<implementationConstraint xmi:id="{constraint}"><content><value lang="en" content="one per hazard"/><value lang="ja" content="ハザードごとに 1 つ"/></content></implementationConstraint>{}"#,
            tag(
                &format!("{constraint}_tag"),
                "assuranceForge.gsn.multiplicity.label",
                constraint
            )
        )
    };
    pattern_of(
        &[
            element("Claim", "g", "", ""),
            element(
                "Claim",
                "hollow",
                "",
                &format!("{}{}", both("ic_h"), ball("tv_h", "optional")),
            ),
            element(
                "Claim",
                "solid",
                "",
                &format!("{}{}", both("ic_s"), ball("tv_s", "many")),
            ),
            element(
                "AssertedInference",
                "i_hollow",
                r#" source="hollow" target="g""#,
                "",
            ),
            element(
                "AssertedInference",
                "i_solid",
                r#" source="solid" target="g""#,
                "",
            ),
        ]
        .concat(),
    )
}

fn label_text(document: &Document, constraint: &str) -> Option<String> {
    document.get(constraint).map(|element| {
        element
            .content()
            .map(|content| {
                content
                    .values()
                    .iter()
                    .map(|value| {
                        format!(
                            "{}:{}",
                            value.lang().unwrap_or("-"),
                            value.content().unwrap_or("")
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("|")
            })
            .unwrap_or_default()
    })
}

/// LG1, W56, W65: a label under a hollow ball, which may only be removed,
/// in English and Japanese. Emptying the English empties it alone; emptying
/// the Japanese then removes the label, the ball and the node as they were.
#[test]
fn a_hollow_balls_label_in_two_languages_is_emptied_one_at_a_time() {
    let mut document = two_language_labels();
    let empty = |document: &mut Document, language: &str| {
        let shown = view(document, language);
        set_text(
            document,
            &shown,
            "hollow",
            TextField::MultiplicityLabel,
            "",
            language,
        )
    };
    changed(empty(&mut document, "en"));
    assert_eq!(
        label_text(&document, "ic_h").as_deref(),
        // The English value goes, leaving no empty one (#1307).
        Some("ja:ハザードごとに 1 つ")
    );
    changed(empty(&mut document, "ja"));
    assert!(document.get("ic_h").is_none() && document.get("ic_h_tag").is_none());
    assert!(document.get("tv_h").is_some(), "the ball stays");
    assert!(
        !document.get("hollow").expect("node").is_abstract(),
        "no mark"
    );
}

/// LG1, W56: emptying one language of a solid ball's label on a concrete
/// node marks nothing: only a label written marks the node (PT6).
#[test]
fn emptying_one_language_of_a_label_marks_nothing() {
    let mut document = two_language_labels();
    let shown = view(&document, "en");
    changed(set_text(
        &mut document,
        &shown,
        "solid",
        TextField::MultiplicityLabel,
        "",
        "en",
    ));
    assert_eq!(
        label_text(&document, "ic_s").as_deref(),
        // The English value goes, leaving no empty one (#1307).
        Some("ja:ハザードごとに 1 つ")
    );
    assert!(
        !document.get("solid").expect("node").is_abstract(),
        "no mark"
    );
}
