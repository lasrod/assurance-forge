//! The GSN checks of away elements (M5 of
//! `docs/roadmap/modular-extension.md`; "The codes"): AF-GSN-014, a line
//! from an away element outside a contract module (GSN v3 §1:4.3.2, MX8),
//! an error; and AF-GSN-015, an away element's own identifier, name or
//! statement that differs from the cited element's (Table 1:4-1, MX4), a
//! warning. Each names the requirement of its element's kind.

use af_gsn::commands::{Repair, clear_away_text, repairs};
use af_gsn::view::{NodeKind, View, view};
use af_gsn::wellformed::{self, Finding, OwnText, Rule, Severity};
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions};

fn read(bytes: &[u8]) -> Document {
    match xmi::read(bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => {
            assert!(
                output.diagnostics().is_empty(),
                "setup: the strict read reported {:?}",
                output.diagnostics()
            );
            output.document().clone()
        }
        Err(error) => panic!("setup: a strict read refused the file: {error:?}"),
    }
}

fn sample(name: &str) -> Document {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    read(&bytes)
}

/// Two argument packages: `a`, which cites, and `b`, which is cited.
fn modules(a: &str, b: &str) -> Document {
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="a"><name content="A"/>
    {a}
  </argumentPackage>
  <argumentPackage xmi:id="b"><name content="B"/>
    {b}
  </argumentPackage>
</sacm:AssuranceCasePackage>"#
    );
    read(text.as_bytes())
}

fn element(kind: &str, id: &str, attributes: &str, body: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:{kind}" xmi:id="{id}"{attributes}><name content="{id}"/>{body}</argumentElement>"#
    )
}

/// An element with its own name `name` and body, as another tool may write
/// a citation: `name` empty is no name.
fn named(kind: &str, id: &str, attributes: &str, name: &str, body: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:{kind}" xmi:id="{id}"{attributes}><name content="{name}"/>{body}</argumentElement>"#
    )
}

fn statement(id: &str, values: &[(&str, &str)]) -> String {
    let values: String = values
        .iter()
        .map(|(lang, text)| {
            if lang.is_empty() {
                format!(r#"<value content="{text}"/>"#)
            } else {
                format!(r#"<value lang="{lang}" content="{text}"/>"#)
            }
        })
        .collect();
    format!(r#"<description xmi:id="d_{id}"><content>{values}</content></description>"#)
}

fn identifier(id: &str, value: &str) -> String {
    format!(
        r#"<taggedValue xmi:id="tv_{id}"><key><value content="assuranceForge.gsn.identifier"/></key><content><value content="{value}"/></content></taggedValue>"#
    )
}

/// Module `b`: a Goal `g` with a Solution `sn`, a Context `c`, an
/// Assumption `as` and a Justification `j`, each with a statement in
/// English and Japanese.
fn cited() -> String {
    let said = |id: &str, en: &str, ja: &str| statement(id, &[("en", en), ("ja", ja)]);
    [
        element(
            "Claim",
            "g",
            "",
            &format!(
                "{}{}",
                said("g", "Braking is safe.", "制動は安全である。"),
                identifier("g", "G7")
            ),
        ),
        element(
            "ArtifactReference",
            "sn",
            "",
            &said("sn", "Brake test report.", "ブレーキ試験報告書。"),
        ),
        element(
            "ArtifactReference",
            "c",
            "",
            &said("c", "Public roads.", "公道。"),
        ),
        element(
            "Claim",
            "as",
            r#" assertionDeclaration="assumed""#,
            &said("as", "The driver brakes.", "運転者は制動する。"),
        ),
        element(
            "Claim",
            "j",
            r#" assertionDeclaration="axiomatic""#,
            &said("j", "Wear is bounded.", "摩耗は限られる。"),
        ),
        element("AssertedEvidence", "ev", r#" source="sn" target="g""#, ""),
        element(
            "AssertedContext",
            "cx",
            r#" source="c as j" target="g""#,
            "",
        ),
    ]
    .concat()
}

/// A citation of `cites` with `body` of its own and the name `name`.
fn away(kind: &str, id: &str, cites: &str, name: &str, body: &str) -> String {
    let declaration = if kind == "Claim" {
        r#" assertionDeclaration="asCited""#
    } else {
        ""
    };
    named(
        kind,
        id,
        &format!(r#" isCitation="true" citedElement="{cites}"{declaration}"#),
        name,
        body,
    )
}

fn found(document: &Document, view: &View, rule: Rule) -> Vec<Finding> {
    wellformed::check(document, view)
        .into_iter()
        .filter(|finding| finding.rule == rule)
        .collect()
}

fn finding(rule: Rule, nodes: &[&str], relationship: Option<&str>) -> Finding {
    Finding {
        rule,
        nodes: nodes.iter().map(|id| (*id).to_owned()).collect(),
        relationship: relationship.map(str::to_owned),
    }
}

#[test]
fn the_rules_are_numbered_after_the_pattern_extension_s_with_their_severities() {
    assert_eq!(Rule::AwayDeveloped.code(), "AF-GSN-014");
    assert_eq!(Rule::AwayTextDiffers.code(), "AF-GSN-015");
    assert_eq!(Rule::AwayDeveloped.severity(), Severity::Error);
    assert_eq!(Rule::AwayTextDiffers.severity(), Severity::Warning);
    // The away goal's, which a finding about another kind replaces.
    assert_eq!(Rule::AwayDeveloped.requirement(), "GSN3-MOD-003");
    assert_eq!(Rule::AwayTextDiffers.requirement(), "GSN3-MOD-003");
}

// ===== AF-GSN-014 =====

#[test]
fn af_gsn_014_each_line_from_an_away_goal_is_an_error_repaired_by_removing_it() {
    // §1:4.3.2: an away goal is "not decomposed and further supported by
    // sub-elements within the current argument module". Support and context
    // alike: Table 1:4-2 lists lines from an away goal only in a contract
    // module.
    let document = modules(
        &[
            element("Claim", "top", "", ""),
            away("Claim", "away", "g", "", ""),
            element("Claim", "below", "", ""),
            element("ArtifactReference", "ctx", "", ""),
            element(
                "AssertedInference",
                "into",
                r#" source="away" target="top""#,
                "",
            ),
            element(
                "AssertedInference",
                "under",
                r#" source="below" target="away""#,
                "",
            ),
            element(
                "AssertedContext",
                "beside",
                r#" source="ctx" target="away""#,
                "",
            ),
        ]
        .concat(),
        &cited(),
    );
    let view = view(&document, "en");
    assert_eq!(
        view.nodes
            .iter()
            .find(|node| node.id == "away")
            .map(|node| node.kind),
        Some(NodeKind::Goal),
        "setup"
    );
    let developed = found(&document, &view, Rule::AwayDeveloped);
    assert_eq!(
        developed,
        [
            finding(Rule::AwayDeveloped, &["away", "below"], Some("under")),
            finding(Rule::AwayDeveloped, &["away", "ctx"], Some("beside")),
        ]
    );
    for each in &developed {
        assert_eq!(each.requirement(&view), "GSN3-MOD-003");
    }
    // Each line is reported once, by this rule alone: not also as a Goal
    // given as context or a Goal supported by one.
    let all = wellformed::check(&document, &view);
    assert_eq!(all.len(), 2, "{all:?}");
    // The line to it is no problem; the repair removes the line from it.
    assert!(
        matches!(
            repairs(&document, &view, &developed[0]).as_slice(),
            [Repair::RemoveLine { relationship, from, to, refusal: None, .. }]
                if relationship == "under" && from == "away" && to == "below"
        ),
        "{:?}",
        repairs(&document, &view, &developed[0])
    );
}

#[test]
fn af_gsn_014_a_line_from_an_away_solution_context_assumption_or_justification_is_the_leaf_s_rule()
{
    // Nothing goes under a Solution, Context, Assumption or Justification
    // in any module, a contract module too: AF-GSN-002 and 003 say so, once.
    for (kind, cites) in [
        ("ArtifactReference", "sn"),
        ("ArtifactReference", "c"),
        ("Claim", "as"),
        ("Claim", "j"),
    ] {
        let document = modules(
            &[
                element("Claim", "top", "", ""),
                element("Claim", "below", "", ""),
                away(kind, "away", cites, "", ""),
                element(
                    if cites == "sn" {
                        "AssertedEvidence"
                    } else {
                        "AssertedContext"
                    },
                    "into",
                    r#" source="away" target="top""#,
                    "",
                ),
                element(
                    "AssertedInference",
                    "under",
                    r#" source="below" target="away""#,
                    "",
                ),
            ]
            .concat(),
            &cited(),
        );
        let view = view(&document, "en");
        let rules: Vec<Rule> = wellformed::check(&document, &view)
            .into_iter()
            .map(|finding| finding.rule)
            .collect();
        assert_eq!(rules, [Rule::LeafSupported], "{cites}");
    }
}

#[test]
fn af_gsn_014_a_line_to_an_away_element_and_a_local_goal_s_lines_are_no_problem() {
    let document = modules(
        &[
            element("Claim", "top", "", ""),
            element("Claim", "local", "", ""),
            away("Claim", "away", "g", "", ""),
            element(
                "AssertedInference",
                "into",
                r#" source="away local" target="top""#,
                "",
            ),
        ]
        .concat(),
        &cited(),
    );
    let view = view(&document, "en");
    assert_eq!(wellformed::check(&document, &view), []);
}

// ===== AF-GSN-015 =====

/// Module `a` with `away` under a Goal `top`, joined as its kind is.
#[test]
fn af_gsn_014_an_away_goal_citing_an_undeveloped_goal_is_not_also_af_gsn_010() {
    // Its mark is the cited goal's and cannot be cleared here (W62); the
    // line under it is the problem, and removing it is the repair.
    let document = modules(
        &[
            element("Claim", "top", "", ""),
            away("Claim", "away", "u", "", ""),
            element("Claim", "below", "", ""),
            element(
                "AssertedInference",
                "into",
                r#" source="away" target="top""#,
                "",
            ),
            element(
                "AssertedInference",
                "under",
                r#" source="below" target="away""#,
                "",
            ),
        ]
        .concat(),
        &element("Claim", "u", r#" assertionDeclaration="needsSupport""#, ""),
    );
    let view = view(&document, "en");
    let drawn = view
        .nodes
        .iter()
        .find(|node| node.id == "away")
        .expect("away");
    assert!(drawn.away.is_some() && drawn.undeveloped, "setup");
    assert_eq!(
        found(&document, &view, Rule::AwayDeveloped),
        [finding(
            Rule::AwayDeveloped,
            &["away", "below"],
            Some("under")
        )]
    );
    assert_eq!(found(&document, &view, Rule::UndevelopedSupported), []);
}

fn under_top(kind: &str, cites: &str, name: &str, body: &str) -> Document {
    let joined = match cites {
        "sn" => "AssertedEvidence",
        "g" => "AssertedInference",
        _ => "AssertedContext",
    };
    modules(
        &[
            element("Claim", "top", "", ""),
            away(kind, "away", cites, name, body),
            element(joined, "into", r#" source="away" target="top""#, ""),
        ]
        .concat(),
        &cited(),
    )
}

fn differing(document: &Document) -> Vec<OwnText> {
    let view = view(document, "en");
    let node = view
        .nodes
        .iter()
        .find(|node| node.id == "away")
        .expect("the away node");
    assert!(node.away.is_some(), "setup: an away element");
    wellformed::differing_texts(document, node)
}

#[test]
fn af_gsn_015_an_away_element_with_no_text_of_its_own_is_no_problem() {
    // As this editor writes it (W60, W66), and ACEditor.
    for (kind, cites) in [
        ("Claim", "g"),
        ("ArtifactReference", "sn"),
        ("ArtifactReference", "c"),
        ("Claim", "as"),
        ("Claim", "j"),
    ] {
        let document = under_top(kind, cites, "", "");
        assert_eq!(differing(&document), [], "{cites}");
        let view = view(&document, "en");
        assert_eq!(
            found(&document, &view, Rule::AwayTextDiffers),
            [],
            "{cites}"
        );
    }
    // A name of spaces, and an empty statement, are no text either.
    let document = under_top(
        "Claim",
        "g",
        "  ",
        &statement("away", &[("en", " "), ("ja", "")]),
    );
    assert_eq!(differing(&document), []);
}

#[test]
fn af_gsn_015_an_exact_repetition_is_no_problem_in_any_language() {
    // Table 1:4-1: "an exact repetition of the text of the referenced
    // element", and its identifier. Space around a text is not read.
    let document = under_top(
        "Claim",
        "g",
        " g ",
        &format!(
            "{}{}",
            statement(
                "away",
                &[("en", "Braking is safe. "), ("ja", "制動は安全である。")]
            ),
            identifier("away", "G7")
        ),
    );
    assert_eq!(differing(&document), []);
}

#[test]
fn af_gsn_015_each_text_that_differs_is_named_once() {
    let identifier_only = under_top("Claim", "g", "", &identifier("away", "G1"));
    assert_eq!(differing(&identifier_only), [OwnText::Identifier]);
    // Its SACM id is not an identifier it gives (T1 falls back to it).
    let name_only = under_top("Claim", "g", "OldName", "");
    assert_eq!(differing(&name_only), [OwnText::Name]);
    let statement_only = under_top(
        "ArtifactReference",
        "sn",
        "",
        &statement("away", &[("en", "Brake test report, 2025.")]),
    );
    assert_eq!(differing(&statement_only), [OwnText::Statement]);
    let all = under_top(
        "ArtifactReference",
        "c",
        "Roads",
        &format!(
            "{}{}",
            statement("away", &[("en", "Private roads.")]),
            identifier("away", "C9")
        ),
    );
    assert_eq!(
        differing(&all),
        [OwnText::Identifier, OwnText::Name, OwnText::Statement]
    );
}

#[test]
fn af_gsn_015_a_statement_is_compared_in_each_language_it_gives() {
    // Right in English, stale in Japanese: whichever language is shown.
    let stale_japanese = statement(
        "away",
        &[("en", "Braking is safe."), ("ja", "制動は十分である。")],
    );
    let document = under_top("Claim", "g", "", &stale_japanese);
    assert_eq!(differing(&document), [OwnText::Statement]);
    for language in ["en", "ja"] {
        let shown = view(&document, language);
        assert_eq!(
            found(&document, &shown, Rule::AwayTextDiffers),
            [finding(Rule::AwayTextDiffers, &["away"], None)],
            "{language}"
        );
    }
    // A language the cited element does not have is compared with the
    // text T3 reads for it, its first.
    let swedish = statement("away", &[("sv", "Bromsning är säker.")]);
    assert_eq!(
        differing(&under_top("Claim", "g", "", &swedish)),
        [OwnText::Statement]
    );
    let first = statement("away", &[("sv", "Braking is safe.")]);
    assert_eq!(differing(&under_top("Claim", "g", "", &first)), []);
    // A value with no language, the same.
    let untagged = statement("away", &[("", "Braking is safe.")]);
    assert_eq!(differing(&under_top("Claim", "g", "", &untagged)), []);
}

#[test]
fn af_gsn_015_is_a_warning_naming_the_requirement_of_its_kind() {
    for (kind, cites, requirement) in [
        ("Claim", "g", "GSN3-MOD-003"),
        ("ArtifactReference", "sn", "GSN3-MOD-004"),
        ("ArtifactReference", "c", "GSN3-MOD-005"),
        ("Claim", "as", "GSN3-MOD-006"),
        ("Claim", "j", "GSN3-MOD-007"),
    ] {
        let document = under_top(kind, cites, "Stale", "");
        let view = view(&document, "en");
        let warned = found(&document, &view, Rule::AwayTextDiffers);
        assert_eq!(
            warned,
            [finding(Rule::AwayTextDiffers, &["away"], None)],
            "{cites}"
        );
        assert_eq!(warned[0].requirement(&view), requirement, "{cites}");
        // W62 sets none of an away element's own text; W95 clears it
        // (#742), which repairs it.
        assert_eq!(
            repairs(&document, &view, &warned[0]),
            [Repair::ClearAwayText {
                element: "away".to_owned(),
                refusal: None,
            }],
            "{cites}"
        );
        let mut cleared = document.clone();
        clear_away_text(&mut cleared, &view, "away")
            .unwrap_or_else(|error| panic!("{cites}: {error:?}"));
        let after = af_gsn::view::view(&cleared, "en");
        assert_eq!(after, view, "{cites}: drawn the same");
        assert_eq!(
            found(&cleared, &after, Rule::AwayTextDiffers),
            [],
            "{cites}"
        );
    }
}

#[test]
fn af_gsn_015_a_citation_that_is_no_away_element_is_not_checked() {
    // Of its own package (AF-VIEW-004): drawn neutral, its own text drawn.
    let document = modules(
        &[
            element("Claim", "top", "", ""),
            away("Claim", "own", "top", "Different", ""),
        ]
        .concat(),
        &cited(),
    );
    let view = view(&document, "en");
    assert_eq!(found(&document, &view, Rule::AwayTextDiffers), []);
}

/// An away context, with `name` and `body` of its own, citing a term
/// context of module `b` that has no text of its own, so is drawn with the
/// term's label and definition (T4).
fn citing_a_term_context(name: &str, body: &str) -> Document {
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <terminologyPackage xmi:id="glossary"><name content="Glossary"/>
    <terminologyElement xmi:type="sacm:Term" xmi:id="term" value="ODD"><name content="Operating domain"/><description xmi:id="d_term"><content><value lang="en" content="Where the system runs."/><value lang="ja" content="システムが動く範囲。"/></content></description></terminologyElement>
  </terminologyPackage>
  <argumentPackage xmi:id="a"><name content="A"/>{}{}{}</argumentPackage>
  <argumentPackage xmi:id="b"><name content="B"/>{}{}{}</argumentPackage>
</sacm:AssuranceCasePackage>"#,
        element("Claim", "top", "", ""),
        away("ArtifactReference", "away", "c", name, body),
        element(
            "AssertedContext",
            "into",
            r#" source="away" target="top""#,
            ""
        ),
        element("Claim", "g", "", ""),
        r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="c" referencedArtifactElement="term"><name content=""/></argumentElement>"#,
        element("AssertedContext", "cx", r#" source="c" target="g""#, ""),
    );
    read(text.as_bytes())
}

#[test]
fn af_gsn_015_a_cited_term_context_is_repeated_with_the_term_s_label_and_definition() {
    // T4: what the cited context shows is its term's, and an away context
    // that repeats it repeats what is drawn.
    let drawn = view(&citing_a_term_context("", ""), "en");
    let cited = drawn.nodes.iter().find(|node| node.id == "c").expect("c");
    assert!(cited.term.is_some(), "setup: a term context");
    let repeated = citing_a_term_context(
        "Operating domain",
        &statement(
            "away",
            &[
                ("en", "Where the system runs."),
                ("ja", "システムが動く範囲。"),
            ],
        ),
    );
    assert_eq!(differing(&repeated), []);
    let view = view(&repeated, "ja");
    assert_eq!(found(&repeated, &view, Rule::AwayTextDiffers), []);
    // Anything else differs, the term's text in the other language too.
    let stale = citing_a_term_context(
        "ODD",
        &statement(
            "away",
            &[("ja", "システムが動く範囲。"), ("en", "Where it runs.")],
        ),
    );
    assert_eq!(differing(&stale), [OwnText::Name, OwnText::Statement]);
}

// ===== The fixture, and every other sample =====

#[test]
fn the_checks_fixture_reports_the_developed_away_goal_and_the_stale_away_solution() {
    let document = sample("modular-checks.sacm.xmi");
    let view = view(&document, "en");
    let away: Vec<&str> = view
        .nodes
        .iter()
        .filter(|node| node.away.is_some())
        .map(|node| node.id.as_str())
        .collect();
    assert_eq!(
        away,
        ["away_goal", "away_solution", "away_context"],
        "setup"
    );
    assert_eq!(
        wellformed::check(&document, &view),
        [
            finding(
                Rule::AwayDeveloped,
                &["away_goal", "G2"],
                Some("inf_developed")
            ),
            finding(
                Rule::AwayDeveloped,
                &["away_goal", "C1"],
                Some("ctx_developed")
            ),
            finding(Rule::AwayTextDiffers, &["away_solution"], None),
        ]
    );
    let solution = view
        .nodes
        .iter()
        .find(|node| node.id == "away_solution")
        .expect("the away solution");
    assert_eq!(
        wellformed::differing_texts(&document, solution),
        [OwnText::Identifier, OwnText::Statement]
    );
}

#[test]
fn no_other_sample_has_either_check_though_the_modular_one_has_away_elements() {
    // A loop over findings would pass with a check that never fires: the
    // modular sample's away elements are counted first, so the checks ran
    // over them and found nothing.
    let modular = sample("modular.sacm.xmi");
    let shown = view(&modular, "en");
    assert_eq!(
        shown
            .nodes
            .iter()
            .filter(|node| node.away.is_some())
            .count(),
        10,
        "setup"
    );
    let directory = format!("{}/../../testdata/sacm", env!("CARGO_MANIFEST_DIR"));
    let mut read = 0;
    for entry in std::fs::read_dir(&directory).expect("setup: the samples") {
        let path = entry.expect("setup").path();
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("");
        if !name.ends_with(".sacm.xmi") || name == "modular-checks.sacm.xmi" {
            continue;
        }
        let bytes = std::fs::read(&path).expect("setup: a sample");
        let Ok(output) = xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict)) else {
            continue;
        };
        let document = output.document();
        let view = view(document, "en");
        let away: Vec<Rule> = wellformed::check(document, &view)
            .into_iter()
            .map(|finding| finding.rule)
            .filter(|rule| matches!(rule, Rule::AwayDeveloped | Rule::AwayTextDiffers))
            .collect();
        assert_eq!(away, [], "{name}");
        read += 1;
    }
    assert!(read > 20, "setup: {read} samples read");
}
