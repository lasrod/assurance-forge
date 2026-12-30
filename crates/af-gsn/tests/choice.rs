//! GSN's choice (GSN v3 Table 1:3-1, Figure 1:3-1), against the reading rule
//! R37 and the writing rules W83 to W85 of
//! `docs/standards/sacm-gsn-mapping.md` (G5 of
//! `docs/roadmap/pattern-multiplicity.md`; PT10 b).

use af_gsn::commands::{
    AddError, Line, Refusal, Repair, Target, TextField, TextSet, add, add_choice, balls,
    choice_addable, choice_removable, remove, remove_choice, remove_line, repairs, set_ball,
    set_text, set_uninstantiated,
};
use af_gsn::view::{Code, EdgeKind, MultiplicityKind, NodeKind, View, view};
use af_gsn::{ElementKind, wellformed};
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

fn read(bytes: &[u8]) -> Document {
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

/// A file with `body` in its argument package: a pattern file (TP2) when
/// `pattern`, else a case.
fn file(pattern: bool, body: &str) -> Document {
    let root = if pattern { r#" isAbstract="true""# } else { "" };
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case"{root}>
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    {body}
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

fn tag(id: &str, key: &str, value: &str) -> String {
    format!(
        r#"<taggedValue xmi:id="{id}"><key><value content="{key}"/></key><content><value content="{value}"/></content></taggedValue>"#
    )
}

fn description(text: &str) -> String {
    format!(
        r#"<description xmi:id="label"><content><value lang="en" content="{text}"/></content></description>"#
    )
}

/// `g` supported by `g2`, `g3` and `g4`, one inference each, as W1 adds
/// them, and in the context of `c`.
fn three_goals(pattern: bool) -> Document {
    file(
        pattern,
        &[
            element("Claim", "g", "", ""),
            element("Claim", "g2", "", ""),
            element("Claim", "g3", "", ""),
            element("Claim", "g4", "", ""),
            element("ArtifactReference", "c", "", ""),
            element("AssertedInference", "i2", r#" source="g2" target="g""#, ""),
            element("AssertedInference", "i3", r#" source="g3" target="g""#, ""),
            element("AssertedInference", "i4", r#" source="g4" target="g""#, ""),
            element("AssertedContext", "ic", r#" source="c" target="g""#, ""),
        ]
        .concat(),
    )
}

/// Figure 1:3-1 as PT10 (b) writes it: `g` supported through the choice
/// `ch`, labelled `label` with the tags `extra`, by `g2` to `g4`.
fn figure(pattern: bool, label: &str, extra: &str) -> Document {
    let body = if label.is_empty() {
        String::new()
    } else {
        description(label)
    };
    file(
        pattern,
        &[
            element("Claim", "g", "", ""),
            element("Claim", "g2", "", ""),
            element("Claim", "g3", "", ""),
            element("Claim", "g4", "", ""),
            element(
                "ArgumentReasoning",
                "ch",
                "",
                &format!(
                    "{body}{}{extra}",
                    tag("role", "assuranceForge.gsn.role", "Choice")
                ),
            ),
            element(
                "AssertedInference",
                "i",
                r#" source="g2 g3 g4" target="g" reasoning="ch""#,
                "",
            ),
        ]
        .concat(),
    )
}

fn written(document: &Document) -> Document {
    let bytes = xmi::write(document, &WriteOptions::default().with_mode(Mode::Strict))
        .unwrap_or_else(|error| panic!("{error:?}"));
    read(bytes.as_bytes())
}

fn kind_of(view: &View, id: &str) -> Option<NodeKind> {
    view.nodes
        .iter()
        .find(|node| node.id == id)
        .map(|node| node.kind)
}

/// The lines as (from, to, kind), in the view's order.
fn lines(view: &View) -> Vec<(String, String, EdgeKind)> {
    view.edges
        .iter()
        .map(|edge| (edge.from.clone(), edge.to.clone(), edge.kind))
        .collect()
}

fn codes(view: &View) -> Vec<(Code, String)> {
    view.findings
        .iter()
        .map(|finding| (finding.code, finding.element.clone()))
        .collect()
}

fn tags(document: &Document, id: &str, key: &str) -> Vec<String> {
    document
        .get(id)
        .expect("the element")
        .tagged_values()
        .filter(|tag| {
            tag.key()
                .and_then(|key| key.values().first())
                .and_then(|value| value.content())
                == Some(key)
        })
        .filter_map(|tag| {
            tag.content()
                .and_then(|content| content.values().first())
                .and_then(|value| value.content())
                .map(str::to_owned)
        })
        .collect()
}

fn refused(result: Result<TextSet, AddError>) -> Option<Refusal> {
    match result {
        Err(AddError::Refused(refusal)) => Some(refusal),
        _ => None,
    }
}

fn the_choice(view: &View) -> String {
    view.nodes
        .iter()
        .find(|node| node.kind == NodeKind::Choice)
        .map(|node| node.id.clone())
        .expect("a choice drawn")
}

fn xml(document: &Document) -> String {
    xmi::write(document, &WriteOptions::default()).expect("written")
}

#[test]
fn a_choice_reads_as_the_diamond_between_the_goal_and_its_alternatives() {
    let document = figure(false, "1 of 3", &tag("u", "upperBound", "1"));
    let view = view(&document, "en");
    assert_eq!(kind_of(&view, "ch"), Some(NodeKind::Choice));
    assert_eq!(
        lines(&view),
        [
            ("g".into(), "ch".into(), EdgeKind::SupportedBy),
            ("ch".into(), "g2".into(), EdgeKind::SupportedBy),
            ("ch".into(), "g3".into(), EdgeKind::SupportedBy),
            ("ch".into(), "g4".into(), EdgeKind::SupportedBy),
        ]
    );
    let choice = view.nodes.iter().find(|node| node.id == "ch").unwrap();
    assert_eq!(choice.statement.as_deref(), Some("1 of 3"));
    assert_eq!(codes(&view), []);
}

#[test]
fn a_choice_with_no_label_reads_with_none_and_no_code() {
    let document = figure(false, "", "");
    let view = view(&document, "en");
    assert_eq!(kind_of(&view, "ch"), Some(NodeKind::Choice));
    assert_eq!(codes(&view), []);
}

#[test]
fn bounds_the_label_does_not_say_are_a_view_code_and_the_label_is_drawn() {
    for (label, extra) in [
        ("1 of 3", tag("u", "upperBound", "2")),
        (
            "1 of 3",
            tag("l", "lowerBound", "0") + &tag("u", "upperBound", "1"),
        ),
        ("{m} of 3", tag("u", "upperBound", "1")),
        ("1 of 3", String::new()),
    ] {
        let document = figure(false, label, &extra);
        let view = view(&document, "en");
        assert_eq!(
            kind_of(&view, "ch"),
            Some(NodeKind::Choice),
            "{label} {extra}"
        );
        assert_eq!(
            codes(&view),
            [(Code::ChoiceBoundsDiffer, "ch".to_owned())],
            "{label} {extra}"
        );
    }
    // Exactly m, as both bounds, agrees with an upper bound alone.
    let both = tag("l", "lowerBound", "2") + &tag("u", "upperBound", "2");
    let document = figure(false, "2 out of 3", &both);
    assert_eq!(codes(&view(&document, "en")), []);
}

#[test]
fn a_choice_role_on_anything_but_a_strategy_is_a_view_code() {
    let document = file(
        false,
        &[
            element(
                "Claim",
                "g",
                "",
                &tag("role", "assuranceForge.gsn.role", "Choice"),
            ),
            element("Claim", "g2", "", ""),
            element("AssertedInference", "i", r#" source="g2" target="g""#, ""),
        ]
        .concat(),
    );
    let view = view(&document, "en");
    assert_eq!(kind_of(&view, "g"), Some(NodeKind::Goal));
    assert_eq!(codes(&view), [(Code::ChoiceNotDrawn, "g".to_owned())]);
}

#[test]
fn a_choice_added_over_three_goals_is_one_inference_through_it_and_reads_back() {
    let mut document = three_goals(true);
    let before = view(&document, "en");
    let plan = choice_addable(&document, &before, "g").expect("offered");
    assert_eq!(plan.alternatives, ["g2", "g3", "g4"]);
    let added = add_choice(&mut document, &before, "g").expect("added");
    let after = view(&document, "en");
    let choice = the_choice(&after);
    assert_eq!(added.element, choice);
    assert_eq!(
        lines(&after),
        [
            ("g".into(), choice.clone(), EdgeKind::SupportedBy),
            (choice.clone(), "g2".into(), EdgeKind::SupportedBy),
            (choice.clone(), "g3".into(), EdgeKind::SupportedBy),
            (choice.clone(), "g4".into(), EdgeKind::SupportedBy),
            ("g".into(), "c".into(), EdgeKind::InContextOf),
        ]
    );
    // The first inference keeps its id; the others are gone.
    let inference = document.get("i2").expect("kept");
    assert_eq!(
        inference.reasoning().map(|id| id.as_str()),
        Some(choice.as_str())
    );
    assert!(document.get("i3").is_none() && document.get("i4").is_none());
    assert_eq!(
        tags(&document, &choice, "assuranceForge.gsn.role"),
        ["Choice"]
    );
    assert_eq!(codes(&after), []);

    // The label "1 of 3" is the statement, and upperBound = 1 (PT10 b).
    let result = set_text(
        &mut document,
        &after,
        &choice,
        TextField::Statement,
        "  1 of 3 ",
        "en",
    );
    assert!(matches!(result, Ok(TextSet::Changed(_))), "{result:?}");
    assert_eq!(tags(&document, &choice, "upperBound"), ["1"]);
    assert!(tags(&document, &choice, "lowerBound").is_empty());
    let labelled = view(&document, "en");
    assert_eq!(
        labelled
            .nodes
            .iter()
            .find(|node| node.id == choice)
            .and_then(|node| node.statement.as_deref()),
        Some("1 of 3")
    );

    // Written strictly and read back: the same diagram, no code.
    let reread = written(&document);
    let again = view(&reread, "en");
    assert_eq!(lines(&again), lines(&labelled));
    assert_eq!(kind_of(&again, &choice), Some(NodeKind::Choice));
    assert_eq!(codes(&again), []);
    assert_eq!(tags(&reread, &choice, "upperBound"), ["1"]);
    assert_eq!(
        again
            .nodes
            .iter()
            .find(|node| node.id == choice)
            .and_then(|node| node.statement.as_deref()),
        Some("1 of 3")
    );
}

#[test]
fn a_label_that_is_a_parameter_stays_text_with_no_bound() {
    let mut document = figure(true, "1 of 3", &tag("u", "upperBound", "1"));
    let current = view(&document, "en");
    let result = set_text(
        &mut document,
        &current,
        "ch",
        TextField::Statement,
        "{m} of 3",
        "en",
    );
    assert!(matches!(result, Ok(TextSet::Changed(_))), "{result:?}");
    assert!(tags(&document, "ch", "upperBound").is_empty());
    let after = view(&document, "en");
    assert_eq!(codes(&after), []);
    // An empty label removes it, and the bounds with it.
    let mut document = figure(true, "2 of 3", &tag("u", "upperBound", "2"));
    let current = view(&document, "en");
    let result = set_text(
        &mut document,
        &current,
        "ch",
        TextField::Statement,
        "",
        "en",
    );
    assert!(matches!(result, Ok(TextSet::Changed(_))), "{result:?}");
    assert!(tags(&document, "ch", "upperBound").is_empty());
    assert!(document.get("ch").unwrap().descriptions().next().is_none());
    assert_eq!(codes(&view(&document, "en")), []);
}

/// LG1, W84: a label in English and Japanese, both "1 of 3". Editing the
/// English to "2 of 3" sets the bound from the value written, and keeps the
/// Japanese; the Japanese one, now saying another bound, never deletes it.
#[test]
fn a_label_edited_in_one_language_sets_the_bound_it_says_and_never_removes_it() {
    // The label's English value, then a Japanese one beside it.
    let both = |ja: &str| format!(r#"1 of 3"/><value lang="ja" content="{ja}"#);
    let mut document = figure(true, &both("1 of 3"), &tag("u", "upperBound", "1"));
    let current = view(&document, "en");
    let result = set_text(
        &mut document,
        &current,
        "ch",
        TextField::Statement,
        "2 of 3",
        "en",
    );
    assert!(matches!(result, Ok(TextSet::Changed(_))), "{result:?}");
    assert_eq!(tags(&document, "ch", "upperBound"), ["2"]);
    assert!(xml(&document).contains(r#"lang="ja" content="1 of 3""#));
    // A translation written says no bound; the English still says 2.
    let current = view(&document, "ja");
    let result = set_text(
        &mut document,
        &current,
        "ch",
        TextField::Statement,
        "3つのうち2つ",
        "ja",
    );
    assert!(matches!(result, Ok(TextSet::Changed(_))), "{result:?}");
    assert_eq!(tags(&document, "ch", "upperBound"), ["2"]);
    assert_eq!(codes(&view(&document, "en")), []);
}

/// LG1, W84: a label in English and Japanese. Emptying the English field
/// empties the English value alone: the Japanese is kept, and the bound
/// follows the values left. Emptying the last one removes the label.
#[test]
fn a_label_emptied_in_one_language_keeps_the_other() {
    let both = r#"2 of 3"/><value lang="ja" content="3つのうち2つ"#;
    let mut document = figure(true, both, &tag("u", "upperBound", "2"));
    let current = view(&document, "en");
    let result = set_text(
        &mut document,
        &current,
        "ch",
        TextField::Statement,
        "",
        "en",
    );
    assert!(matches!(result, Ok(TextSet::Changed(_))), "{result:?}");
    let written = xml(&document);
    assert!(
        written.contains(r#"lang="ja" content="3つのうち2つ""#),
        "{written}"
    );
    assert!(!written.contains("2 of 3"), "{written}");
    // The Japanese says no bound in the form R37 reads: none is left.
    assert!(tags(&document, "ch", "upperBound").is_empty());
    // The Japanese emptied too: nothing holds the label, which goes.
    let current = view(&document, "ja");
    let result = set_text(
        &mut document,
        &current,
        "ch",
        TextField::Statement,
        "",
        "ja",
    );
    assert!(matches!(result, Ok(TextSet::Changed(_))), "{result:?}");
    assert!(document.get("ch").unwrap().descriptions().next().is_none());
}

/// LG1, W84: a label with no text in English or the second language, held
/// untagged or in a third, is removed by an empty text, its bound with it:
/// there is no text in the language chosen to empty alone.
#[test]
fn a_label_held_only_untagged_or_in_another_language_is_removed_by_an_empty_text() {
    for other in [
        r#"" /><value content="2 of 3"#,
        r#"" /><value lang="fr" content="2 sur 3"#,
    ] {
        let mut document = figure(true, other, &tag("u", "upperBound", "2"));
        let current = view(&document, "en");
        let result = set_text(
            &mut document,
            &current,
            "ch",
            TextField::Statement,
            "",
            "en",
        );
        assert!(matches!(result, Ok(TextSet::Changed(_))), "{result:?}");
        assert!(
            document.get("ch").unwrap().descriptions().next().is_none(),
            "{other}"
        );
        assert!(tags(&document, "ch", "upperBound").is_empty(), "{other}");
    }
}

#[test]
fn removing_the_choice_leaves_the_goal_supported_by_each_alternative() {
    let mut document = figure(true, "1 of 3", &tag("u", "upperBound", "1"));
    let current = view(&document, "en");
    remove_choice(&mut document, &current, "ch").expect("removed");
    assert!(document.get("ch").is_none());
    assert!(document.get("i").unwrap().reasoning().is_none());
    let after = view(&document, "en");
    assert_eq!(
        lines(&after),
        [
            ("g".into(), "g2".into(), EdgeKind::SupportedBy),
            ("g".into(), "g3".into(), EdgeKind::SupportedBy),
            ("g".into(), "g4".into(), EdgeKind::SupportedBy),
        ]
    );
    assert_eq!(codes(&after), []);
    // A choice added then removed reads as the three lines it began with.
    let mut document = three_goals(true);
    let before = lines(&view(&document, "en"));
    let current = view(&document, "en");
    add_choice(&mut document, &current, "g").expect("added");
    let current = view(&document, "en");
    let choice = the_choice(&current);
    remove_choice(&mut document, &current, &choice).expect("removed");
    assert_eq!(lines(&view(&document, "en")), before);
}

#[test]
fn a_case_refuses_adding_a_choice_and_its_label_and_offers_only_removal() {
    let mut document = three_goals(false);
    let current = view(&document, "en");
    let before = xml(&document);
    assert_eq!(
        choice_addable(&document, &current, "g"),
        Err(Refusal::PatternOnly)
    );
    assert!(matches!(
        add_choice(&mut document, &current, "g"),
        Err(AddError::Refused(Refusal::PatternOnly))
    ));
    assert_eq!(xml(&document), before);
    assert_eq!(Refusal::PatternOnly.code(), "AF-EDIT-069");

    // A choice a case holds: its label is not given, but removed; the
    // choice is removed.
    let mut document = figure(false, "1 of 3", &tag("u", "upperBound", "1"));
    let current = view(&document, "en");
    let before = xml(&document);
    assert_eq!(
        refused(set_text(
            &mut document,
            &current,
            "ch",
            TextField::Statement,
            "2 of 3",
            "en"
        )),
        Some(Refusal::PatternOnly)
    );
    assert_eq!(xml(&document), before);
    assert!(matches!(
        set_text(
            &mut document,
            &current,
            "ch",
            TextField::Statement,
            "",
            "en"
        ),
        Ok(TextSet::Changed(_))
    ));
    let current = view(&document, "en");
    assert_eq!(
        choice_removable(&document, &current, "ch"),
        Ok(vec!["i".to_owned()])
    );
    remove_choice(&mut document, &current, "ch").expect("removed in a case");
}

#[test]
fn a_choice_in_a_case_is_pattern_notation_and_not_in_a_pattern() {
    let document = figure(false, "1 of 3", &tag("u", "upperBound", "1"));
    let current = view(&document, "en");
    let found: Vec<_> = wellformed::check(&document, &current)
        .into_iter()
        .filter(|finding| finding.rule.code() == "AF-GSN-011")
        .map(|finding| finding.nodes)
        .collect();
    assert_eq!(found, [vec!["ch".to_owned()]]);
    let document = figure(true, "1 of 3", &tag("u", "upperBound", "1"));
    let current = view(&document, "en");
    assert!(
        !wellformed::check(&document, &current)
            .iter()
            .any(|finding| finding.rule.code() == "AF-GSN-011")
    );
}

/// AF-GSN-007 and AF-GSN-008 report a choice as they report a Strategy: one
/// at an end of a relationship, and one that supports nothing. No fold is
/// offered for the choice (W39 folds a Strategy).
#[test]
fn a_choice_at_an_end_or_supporting_nothing_is_reported_as_a_strategy_is() {
    let codes_of = |document: &Document| {
        let current = view(document, "en");
        wellformed::check(document, &current)
            .into_iter()
            .map(|finding| (finding.rule.code(), finding.nodes))
            .collect::<Vec<_>>()
    };
    let at = |found: &[(&str, Vec<String>)], code: &str| {
        found
            .iter()
            .filter(|(at, _)| *at == code)
            .map(|(_, nodes)| nodes.clone())
            .collect::<Vec<_>>()
    };
    // Figure 1:3-1 has neither.
    let found = codes_of(&figure(true, "1 of 3", ""));
    assert!(at(&found, "AF-GSN-007").is_empty() && at(&found, "AF-GSN-008").is_empty());

    // The choice a premise of another inference too.
    let extra = [
        element("Claim", "g5", "", ""),
        element("AssertedInference", "j", r#" source="ch" target="g5""#, ""),
    ]
    .concat();
    let document = file(
        true,
        &[
            element("Claim", "g", "", ""),
            element("Claim", "g2", "", ""),
            element("Claim", "g3", "", ""),
            element(
                "ArgumentReasoning",
                "ch",
                "",
                &tag("role", "assuranceForge.gsn.role", "Choice"),
            ),
            element(
                "AssertedInference",
                "i",
                r#" source="g2 g3" target="g" reasoning="ch""#,
                "",
            ),
            extra,
        ]
        .concat(),
    );
    let current = view(&document, "en");
    assert_eq!(kind_of(&current, "ch"), Some(NodeKind::Choice));
    let found = codes_of(&document);
    assert_eq!(at(&found, "AF-GSN-007"), [vec!["ch".to_owned()]]);
    let finding = wellformed::check(&document, &current)
        .into_iter()
        .find(|finding| finding.rule.code() == "AF-GSN-007")
        .expect("AF-GSN-007");
    assert!(repairs(&document, &current, &finding).is_empty());

    // The choice the reasoning of an inference with no premise.
    let document = file(
        true,
        &[
            element("Claim", "g", "", ""),
            element(
                "ArgumentReasoning",
                "ch",
                "",
                &tag("role", "assuranceForge.gsn.role", "Choice"),
            ),
            element(
                "AssertedInference",
                "i",
                r#" target="g" reasoning="ch""#,
                "",
            ),
        ]
        .concat(),
    );
    let current = view(&document, "en");
    assert_eq!(kind_of(&current, "ch"), Some(NodeKind::Choice));
    assert_eq!(
        at(&codes_of(&document), "AF-GSN-008"),
        [vec!["ch".to_owned()]]
    );
}

/// G5-Q2: a choice and a Strategy on one line wait for the user.
#[test]
fn a_choice_with_a_strategy_above_or_below_it_is_refused() {
    let mut document = file(
        true,
        &[
            element("Claim", "g", "", ""),
            element("Claim", "g2", "", ""),
            element("Claim", "g3", "", ""),
            element("Claim", "h", "", ""),
            element("Claim", "h2", "", ""),
            element("ArgumentReasoning", "s", "", ""),
            element(
                "AssertedInference",
                "is",
                r#" source="g2 g3" target="g" reasoning="s""#,
                "",
            ),
            element("AssertedInference", "ih", r#" source="h2" target="h""#, ""),
        ]
        .concat(),
    );
    let current = view(&document, "en");
    let before = xml(&document);
    // Under a Strategy.
    assert_eq!(
        choice_addable(&document, &current, "s"),
        Err(Refusal::ChoiceWithStrategy)
    );
    // Over a line into a Strategy.
    assert_eq!(
        choice_addable(&document, &current, "g"),
        Err(Refusal::ChoiceWithStrategy)
    );
    assert!(matches!(
        add_choice(&mut document, &current, "s"),
        Err(AddError::Refused(Refusal::ChoiceWithStrategy))
    ));
    assert_eq!(xml(&document), before);
    assert_eq!(Refusal::ChoiceWithStrategy.code(), "AF-EDIT-112");
    // One line is no choice.
    assert_eq!(
        choice_addable(&document, &current, "h"),
        Err(Refusal::ChoiceTooFew)
    );
    // A Strategy under a choice.
    let document = figure(true, "", "");
    let current = view(&document, "en");
    let offered = af_gsn::commands::choices(&document, &current, Target::Node("ch"));
    let refusal = |kind: ElementKind| {
        offered
            .iter()
            .find(|choice| choice.kind == kind)
            .and_then(|choice| choice.refusal)
    };
    assert_eq!(
        refusal(ElementKind::Strategy),
        Some(Refusal::ChoiceWithStrategy)
    );
    assert_eq!(
        refusal(ElementKind::Solution),
        Some(Refusal::ChoiceOverNonGoal)
    );
    assert_eq!(refusal(ElementKind::Goal), None);
}

#[test]
fn a_new_goal_under_a_choice_is_one_more_alternative() {
    let mut document = figure(true, "1 of 3", &tag("u", "upperBound", "1"));
    let current = view(&document, "en");
    let added = add(
        &mut document,
        &current,
        Target::Node("ch"),
        ElementKind::Goal,
    )
    .expect("added");
    let after = view(&document, "en");
    assert!(lines(&after).contains(&("ch".into(), added.element.clone(), EdgeKind::SupportedBy)));
    assert_eq!(document.get("i").unwrap().sources().len(), 4);
}

#[test]
fn a_choice_over_evidence_or_a_cited_line_is_refused() {
    let document = file(
        true,
        &[
            element("Claim", "g", "", ""),
            element("Claim", "g2", "", ""),
            element("ArtifactReference", "e", "", ""),
            element("AssertedInference", "i2", r#" source="g2" target="g""#, ""),
            element("AssertedEvidence", "ie", r#" source="e" target="g""#, ""),
        ]
        .concat(),
    );
    let current = view(&document, "en");
    assert_eq!(
        choice_addable(&document, &current, "g"),
        Err(Refusal::ChoiceOverNonGoal)
    );
    // A support line by inference to another kind than a Goal, here an
    // Assumption, is no alternative either.
    let document = file(
        true,
        &[
            element("Claim", "g", "", ""),
            element("Claim", "g2", "", ""),
            element("Claim", "a", r#" assertionDeclaration="assumed""#, ""),
            element("AssertedInference", "i2", r#" source="g2" target="g""#, ""),
            element("AssertedInference", "ia", r#" source="a" target="g""#, ""),
        ]
        .concat(),
    );
    let current = view(&document, "en");
    assert_eq!(
        lines(&current),
        [
            ("g".into(), "g2".into(), EdgeKind::SupportedBy),
            ("g".into(), "a".into(), EdgeKind::SupportedBy),
        ]
    );
    assert_eq!(
        choice_addable(&document, &current, "g"),
        Err(Refusal::ChoiceOverNonGoal)
    );
    // An ACP on one of the lines is about that line, not the choice.
    let document = file(
        true,
        &[
            element("Claim", "g", "", ""),
            element("Claim", "g2", "", ""),
            element("Claim", "g3", "", ""),
            element("Claim", "acp", "", ""),
            element(
                "AssertedInference",
                "i2",
                r#" source="g2" target="g" metaClaim="acp""#,
                "",
            ),
            element("AssertedInference", "i3", r#" source="g3" target="g""#, ""),
        ]
        .concat(),
    );
    let current = view(&document, "en");
    assert_eq!(
        choice_addable(&document, &current, "g"),
        Err(Refusal::Entangled)
    );
}

/// G5-Q1, decided (a) on 13 December 2026: a ball on the line into a choice
/// is the choice's, as a ball on the line into a Strategy is the
/// Strategy's (E13). In a pattern file it is set, labelled and removed as
/// W55 and W56 say, the choice marked with it and the mark cleared with it.
#[test]
fn a_ball_before_a_choice_is_set_labelled_and_removed_in_a_pattern() {
    let mut document = figure(true, "1 of 3", &tag("u", "upperBound", "1"));
    let before = xml(&document);
    let current = view(&document, "en");
    let line = Line {
        relationship: "i",
        from: "g",
        to: "ch",
    };
    let offered = balls(&document, &current, line).expect("the line takes a ball");
    assert_eq!(offered.element, "ch");
    assert!(offered.marks);
    assert!(
        offered.choices.iter().all(|(_, refusal)| refusal.is_none()),
        "{:?}",
        offered.choices
    );
    assert!(matches!(
        set_ball(&mut document, &current, line, Some(MultiplicityKind::Many)),
        Ok(TextSet::Changed(_))
    ));
    assert_eq!(
        tags(&document, "ch", "assuranceForge.gsn.multiplicity"),
        ["many"]
    );
    assert!(document.get("ch").expect("ch").is_abstract());
    // Drawn on the line into the diamond, with no code and no problem: the
    // choice is uninstantiated (AF-GSN-012 is not raised).
    let current = view(&document, "en");
    let ball = current
        .edges
        .iter()
        .find(|edge| edge.from == "g" && edge.to == "ch")
        .and_then(|edge| edge.multiplicity.clone())
        .expect("a ball on the line into the choice");
    assert_eq!(ball.kind, MultiplicityKind::Many);
    assert_eq!(codes(&current), []);
    assert!(
        wellformed::check_pattern(&document, &current, &wellformed::Shared::of(&document))
            .iter()
            .all(|finding| finding.rule.code() != "AF-GSN-012")
    );
    // Its label, as W56 gives a solid ball's.
    assert!(matches!(
        set_text(
            &mut document,
            &current,
            "ch",
            TextField::MultiplicityLabel,
            "one per hazard",
            "en"
        ),
        Ok(TextSet::Changed(_))
    ));
    let current = view(&document, "en");
    let edge = current
        .edges
        .iter()
        .find(|edge| edge.from == "g" && edge.to == "ch")
        .expect("the line into the choice");
    assert_eq!(
        edge.multiplicity
            .as_ref()
            .and_then(|ball| ball.label.as_deref()),
        Some("one per hazard")
    );
    // The choice's own label and bound are untouched.
    assert_eq!(
        current
            .nodes
            .iter()
            .find(|node| node.id == "ch")
            .and_then(|node| node.statement.as_deref()),
        Some("1 of 3")
    );
    assert_eq!(tags(&document, "ch", "upperBound"), ["1"]);
    // Written and read back strictly, the same ball, label and choice.
    let back = written(&document);
    let shown = view(&back, "en");
    assert_eq!(lines(&shown), lines(&current));
    assert_eq!(
        shown
            .edges
            .iter()
            .map(|edge| edge.multiplicity.clone())
            .collect::<Vec<_>>(),
        current
            .edges
            .iter()
            .map(|edge| edge.multiplicity.clone())
            .collect::<Vec<_>>()
    );
    assert_eq!(xml(&back), xml(&document));
    // None takes the ball, its label and the mark it brought: the document
    // is as it was.
    assert!(matches!(
        set_ball(&mut document, &current, line, None),
        Ok(TextSet::Changed(_))
    ));
    assert!(!document.get("ch").expect("ch").is_abstract());
    assert_eq!(xml(&document), before);
    // A ball on an alternative's line, "just prior to the sink" (§2:8.1.6),
    // is a ball as any other.
    let current = view(&document, "en");
    let alternative = Line {
        relationship: "i",
        from: "ch",
        to: "g2",
    };
    assert!(matches!(
        set_ball(
            &mut document,
            &current,
            alternative,
            Some(MultiplicityKind::Many)
        ),
        Ok(TextSet::Changed(_))
    ));
    // The user marks no choice: its mark is its ball's.
    let current = view(&document, "en");
    assert!(matches!(
        set_uninstantiated(&mut document, &current, "ch", true),
        Err(AddError::Refused(Refusal::AtChoice))
    ));
}

/// G5-Q1 in a case (W65): a ball before a choice is only removed, as any
/// ball; and a ball a file puts there on a choice it did not mark is a
/// warning (AF-GSN-012) whose repair in a pattern marks the choice.
#[test]
fn a_ball_before_a_choice_in_a_case_is_only_removed() {
    let mut document = figure(false, "1 of 3", &tag("u", "upperBound", "1"));
    let current = view(&document, "en");
    let line = Line {
        relationship: "i",
        from: "g",
        to: "ch",
    };
    let before = xml(&document);
    assert_eq!(
        refused(set_ball(
            &mut document,
            &current,
            line,
            Some(MultiplicityKind::Many)
        )),
        Some(Refusal::PatternOnly)
    );
    assert_eq!(xml(&document), before);
    // A ball a file already has there, with its label, is removed with
    // None, the mark with it.
    let held = [
        tag("u", "upperBound", "1"),
        r#"<implementationConstraint xmi:id="ml_c"><content><value lang="en" content="each"/></content></implementationConstraint>"#.to_owned(),
        tag("m", "assuranceForge.gsn.multiplicity", "many"),
        tag("ml", "assuranceForge.gsn.multiplicity.label", "ml_c"),
    ]
    .concat();
    // The figure's choice is not abstract: marked, as W55 marks it.
    let text = xml(&figure(false, "1 of 3", &held))
        .replace(r#"xmi:id="ch""#, r#"xmi:id="ch" isAbstract="true""#);
    let mut case = read(text.as_bytes());
    let shown = view(&case, "en");
    assert_eq!(codes(&shown), []);
    let offered = balls(&case, &shown, line).expect("None is offered");
    assert!(offered.removable);
    // The mark goes with the ball, which the status says (W91).
    assert!(offered.unmarks);
    assert!(matches!(
        set_ball(&mut case, &shown, line, None),
        Ok(TextSet::Changed(_))
    ));
    assert!(tags(&case, "ch", "assuranceForge.gsn.multiplicity").is_empty());
    assert!(tags(&case, "ch", "assuranceForge.gsn.multiplicity.label").is_empty());
    assert!(
        case.get("ch")
            .expect("ch")
            .implementation_constraints()
            .next()
            .is_none()
    );
    assert!(!case.get("ch").expect("ch").is_abstract());
    assert_eq!(tags(&case, "ch", "upperBound"), ["1"]);

    // Another tool's pattern: a ball on a choice it did not mark.
    let unmarked = figure(
        true,
        "1 of 3",
        &[
            tag("u", "upperBound", "1"),
            tag("m", "assuranceForge.gsn.multiplicity", "many"),
        ]
        .concat(),
    );
    let shown = view(&unmarked, "en");
    let finding = wellformed::check_pattern(&unmarked, &shown, &wellformed::Shared::of(&unmarked))
        .into_iter()
        .find(|finding| finding.rule.code() == "AF-GSN-012")
        .expect("AF-GSN-012");
    assert!(matches!(
        repairs(&unmarked, &shown, &finding).as_slice(),
        [Repair::MarkUninstantiated { refusal: None, .. }]
    ));
    let mut marked = unmarked.clone();
    assert!(matches!(
        set_uninstantiated(&mut marked, &shown, "ch", true),
        Ok(TextSet::Changed(_))
    ));
    assert!(marked.get("ch").expect("ch").is_abstract());
}

/// The fixture: a ball on the line into a choice, read strictly with no
/// diagnostic and no view code, drawn on the line into the diamond with its
/// label, and written and read back with the same meaning.
#[test]
fn the_ball_before_a_choice_fixture_reads_draws_and_round_trips() {
    let path = format!(
        "{}/../../testdata/sacm/pattern-choice-ball.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let document = read(&bytes);
    let current = view(&document, "en");
    assert_eq!(kind_of(&current, "Ch1"), Some(NodeKind::Choice));
    assert_eq!(codes(&current), []);
    let into = current
        .edges
        .iter()
        .find(|edge| edge.from == "G1" && edge.to == "Ch1")
        .expect("the line into the choice");
    let ball = into.multiplicity.as_ref().expect("its ball");
    assert_eq!(ball.kind, MultiplicityKind::Many);
    assert_eq!(ball.label.as_deref(), Some("one per hazard"));
    assert!(
        current
            .edges
            .iter()
            .filter(|edge| edge.from == "Ch1")
            .all(|edge| edge.multiplicity.is_none())
    );
    assert!(
        wellformed::check_pattern(&document, &current, &wellformed::Shared::of(&document))
            .iter()
            .all(|finding| finding.rule.code() != "AF-GSN-012"),
    );
    assert!(sacm::validation::validate(&document).is_empty());
    // Read, written, read: the same lines, balls, labels and texts.
    let back = written(&document);
    let shown = view(&back, "en");
    assert_eq!(lines(&shown), lines(&current));
    assert_eq!(codes(&shown), []);
    let balls_of = |view: &View| -> Vec<_> {
        view.edges
            .iter()
            .map(|edge| {
                (
                    edge.from.clone(),
                    edge.to.clone(),
                    edge.multiplicity.clone(),
                )
            })
            .collect()
    };
    assert_eq!(balls_of(&shown), balls_of(&current));
    assert_eq!(xml(&back), xml(&document));
    let japanese = view(&back, "ja");
    assert_eq!(
        japanese
            .edges
            .iter()
            .find(|edge| edge.to == "Ch1")
            .and_then(|edge| edge.multiplicity.as_ref())
            .and_then(|ball| ball.label.as_deref()),
        Some("ハザードごとに 1 つ")
    );
}

/// The gallery's fixture: Figure 1:3-1 in a pattern file, read strictly
/// with no diagnostic, its choice drawn with its bound, and no view code.
#[test]
fn the_choice_fixture_reads_as_figure_1_3_1() {
    let path = format!(
        "{}/../../testdata/sacm/pattern-choice.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let document = read(&bytes);
    let current = view(&document, "en");
    assert_eq!(kind_of(&current, "Ch1"), Some(NodeKind::Choice));
    assert_eq!(codes(&current), []);
    let choice = current
        .nodes
        .iter()
        .find(|node| node.id == "Ch1")
        .expect("Ch1");
    assert_eq!(choice.statement.as_deref(), Some("1 of 3"));
    let values = af_gsn::view::choice_label_values(document.get("Ch1").expect("Ch1"));
    assert_eq!(
        af_gsn::view::choice_label_bound(values.iter().map(String::as_str)),
        Some(1)
    );
    // G2 is over three Goals with no choice, for Add choice to take.
    assert!(choice_addable(&document, &current, "G2").is_ok());
}

/// W91: None on the line into a choice clears the choice's mark only where
/// nothing but its ball needs it. Ch2 of the nested fixture is marked
/// because its label is a parameter, "{k} of 3" (Table 1:3-2, T3): a ball
/// set on its line (no mark to add) and removed again leaves it marked, and
/// the menu says None unmarks nothing. A choice marked only for its ball is
/// unmarked by None, which the menu says, for the status to say it.
#[test]
fn none_on_a_choice_keeps_a_mark_its_parameter_label_needs_and_clears_one_only_its_ball_did() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/sacm/pattern-choice-nested.sacm.xmi"
    );
    let mut document = read(&std::fs::read(path).expect("the fixture"));
    let line = Line {
        relationship: "I3",
        from: "G4",
        to: "Ch2",
    };
    assert!(document.get("Ch2").expect("Ch2").is_abstract(), "setup");
    let current = view(&document, "en");
    let offered = balls(&document, &current, line).expect("the line takes a ball");
    assert!(!offered.marks, "already marked");
    assert!(matches!(
        set_ball(&mut document, &current, line, Some(MultiplicityKind::Many)),
        Ok(TextSet::Changed(_))
    ));
    let current = view(&document, "en");
    let offered = balls(&document, &current, line).expect("the line takes a ball");
    assert!(!offered.unmarks, "the label's parameter needs the mark");
    assert!(matches!(
        set_ball(&mut document, &current, line, None),
        Ok(TextSet::Changed(_))
    ));
    assert!(tags(&document, "Ch2", "assuranceForge.gsn.multiplicity").is_empty());
    assert!(
        document.get("Ch2").expect("Ch2").is_abstract(),
        "Ch2 is still uninstantiated"
    );

    // A plain choice, marked by its ball alone: None unmarks it.
    let mut document = figure(true, "1 of 3", &tag("u", "upperBound", "1"));
    let line = Line {
        relationship: "i",
        from: "g",
        to: "ch",
    };
    let current = view(&document, "en");
    assert!(!balls(&document, &current, line).expect("balls").unmarks);
    assert!(matches!(
        set_ball(&mut document, &current, line, Some(MultiplicityKind::Many)),
        Ok(TextSet::Changed(_))
    ));
    assert!(document.get("ch").expect("ch").is_abstract());
    let current = view(&document, "en");
    assert!(balls(&document, &current, line).expect("balls").unmarks);
    assert!(matches!(
        set_ball(&mut document, &current, line, None),
        Ok(TextSet::Changed(_))
    ));
    assert!(!document.get("ch").expect("ch").is_abstract());
}

#[test]
fn w20_removing_the_last_alternative_by_its_node_keeps_the_choice_and_its_bound() {
    let bound = tag("u", "upperBound", "1");
    let mut by_node = figure(true, "1 of 3", &bound);
    for id in ["g2", "g3", "g4"] {
        let shown = view(&by_node, "en");
        remove(&mut by_node, &shown, id).unwrap_or_else(|error| panic!("{id}: {error}"));
        let after = view(&written(&by_node), "en");
        assert_eq!(kind_of(&after, id), None, "{id}");
        assert_eq!(kind_of(&after, "ch"), Some(NodeKind::Choice), "{id}");
        assert_eq!(tags(&by_node, "ch", "upperBound"), ["1"], "{id}");
    }
    // The place of the next alternative is held, as when its line goes.
    let shown = view(&by_node, "en");
    assert!(
        shown
            .unplaced
            .iter()
            .any(|item| item.code == Code::Placeholder)
    );
    let mut by_line = figure(true, "1 of 3", &bound);
    for id in ["g2", "g3", "g4"] {
        let shown = view(&by_line, "en");
        let line = Line {
            relationship: "i",
            from: "ch",
            to: id,
        };
        remove_line(&mut by_line, &shown, line).unwrap_or_else(|error| panic!("{id}: {error}"));
        let shown = view(&by_line, "en");
        remove(&mut by_line, &shown, id).unwrap_or_else(|error| panic!("{id}: {error}"));
    }
    assert_eq!(xml(&by_node), xml(&by_line));
}
