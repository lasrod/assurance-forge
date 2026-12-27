//! A pattern's parameters and the checks of a pattern file (pattern
//! templates plan, T3: TP5 to TP8; R34, W79, AF-GSN-027 to 032 and
//! AF-EDIT-091 to 093 of `docs/standards/sacm-gsn-mapping.md`).
//!
//! A token in curly brackets in a node's name, statement or label is a
//! parameter, declared by an abstract `Term` written as the token. A pattern
//! file is checked for each token no parameter declares, each parameter no
//! text uses, each token in an element that is not uninstantiated, its top,
//! its identifier and version, and its description; the first three are
//! repaired by declaring, removing and marking. A declaration is written and
//! read back strictly with no diagnostic; refused, the document is left as
//! it was.

use af_gsn::ElementKind;
use af_gsn::commands::{
    AcpKind, AddError, Challenged, Line, PatternNamed, Refusal, Repair, Target, TextField, TextSet,
    add, add_acp, challenge, declaration_refusal, declare_parameter, new_case, new_pattern,
    pattern_repairs, remove, set_ball, set_pattern_text, set_text, set_uninstantiated,
};
use af_gsn::parameters::{
    PatternFinding, PatternRule, check, node_tokens, parameters, token_used, tops,
};
use af_gsn::pattern::PatternTopic;
use af_gsn::view::{EdgeKind, MultiplicityKind, view};
use sacm::model::{Document, ElementKind as SacmKind};
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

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

/// Written and read back strictly, with no diagnostic from the read or
/// from libSACM's validation.
fn round_trip(document: &Document) -> Document {
    let read = strict(written(document).as_bytes());
    assert!(
        sacm::validation::validate(&read).is_empty(),
        "{:?}",
        sacm::validation::validate(&read)
    );
    read
}

/// A new pattern with its description, so that only what a test makes is
/// found.
fn described() -> Document {
    let mut document = new_pattern(
        "Argument over each item",
        "Main argument",
        PatternNamed {
            identifier: "argument-over-each-item",
            version: "0.1",
        },
    )
    .expect("made")
    .document;
    for (topic, text) in [
        (PatternTopic::Intent, "Argue over each item."),
        (PatternTopic::Applicability, "A list that is known."),
        (PatternTopic::Consequences, "Each item's evidence."),
    ] {
        changed(set_pattern_text(&mut document, topic, text, "en"));
    }
    document
}

fn changed(result: Result<TextSet, AddError>) {
    assert!(matches!(result, Ok(TextSet::Changed(_))), "{result:?}");
}

/// Adds a node of `kind` under `parent`, or a top Goal, with `statement`.
fn node(
    document: &mut Document,
    parent: Option<&str>,
    kind: ElementKind,
    statement: &str,
) -> String {
    let target = parent.map_or(Target::Canvas, Target::Node);
    let shown = view(document, "en");
    let added = add(document, &shown, target, kind).expect("added").element;
    let shown = view(document, "en");
    changed(set_text(
        document,
        &shown,
        &added,
        TextField::Statement,
        statement,
        "en",
    ));
    added
}

/// The Goal a new pattern starts with (W64), given `statement`.
fn first(document: &mut Document, statement: &str) -> String {
    let shown = view(document, "en");
    let goal = shown.nodes.first().expect("its Goal").id.clone();
    changed(set_text(
        document,
        &shown,
        &goal,
        TextField::Statement,
        statement,
        "en",
    ));
    goal
}

fn mark(document: &mut Document, id: &str) {
    let shown = view(document, "en");
    changed(set_uninstantiated(document, &shown, id, true));
}

fn found(document: &Document) -> Vec<PatternFinding> {
    check(document, &view(document, "en"))
}

fn of(document: &Document, rule: PatternRule) -> Vec<PatternFinding> {
    found(document)
        .into_iter()
        .filter(|finding| finding.rule == rule)
        .collect()
}

fn declare(document: &mut Document, token: &str, definition: &str) -> String {
    declare_parameter(document, token, definition, "Glossary", None)
        .expect("declared")
        .term
}

#[test]
fn the_fixture_declares_command_and_has_nothing_to_find() {
    let document = sample("pattern-file.sacm.xmi");
    let english = parameters(&document, "en");
    assert_eq!(english.len(), 1, "{english:?}");
    assert_eq!(english[0].id, "term_command");
    assert_eq!(english[0].token, "{command}");
    assert_eq!(
        english[0].definition.as_deref(),
        Some("A command the desktop shell offers its interface.")
    );
    let japanese = parameters(&document, "ja");
    assert_eq!(
        japanese[0].definition.as_deref(),
        Some("デスクトップシェルがインターフェースに提供するコマンド。")
    );
    // Its statements use the token in both languages, its label none.
    for id in ["G2", "C2", "G3", "G4", "Sn1"] {
        assert_eq!(node_tokens(&document, id), ["{command}"], "{id}");
    }
    for id in ["G1", "S1", "C1"] {
        assert!(node_tokens(&document, id).is_empty(), "{id}");
    }
    assert_eq!(found(&document), []);
    // The glossary marks it a parameter.
    let glossary = af_terms::glossary(&document, "en");
    let terms: Vec<&af_terms::Term> = glossary
        .packages
        .iter()
        .flat_map(|package| &package.terms)
        .collect();
    assert_eq!(terms.len(), 1);
    assert!(terms[0].parameter);
}

#[test]
fn tokens_are_found_in_names_statements_in_every_language_and_labels() {
    let mut document = described();
    let top = first(&mut document, "{system} is safe.");
    let strategy = node(
        &mut document,
        Some(&top),
        ElementKind::Strategy,
        "Over each item.",
    );
    let item = node(
        &mut document,
        Some(&strategy),
        ElementKind::Goal,
        "{item} is safe.",
    );
    let shown = view(&document, "en");
    changed(set_text(
        &mut document,
        &shown,
        &item,
        TextField::Name,
        "G_{item}",
        "en",
    ));
    let shown = view(&document, "ja");
    changed(set_text(
        &mut document,
        &shown,
        &item,
        TextField::Statement,
        "{item} は安全である。{ja only}",
        "ja",
    ));
    let shown = view(&document, "en");
    changed(set_ball(
        &mut document,
        &shown,
        Line {
            relationship: &shown
                .edges
                .iter()
                .find(|edge| edge.to == item)
                .expect("a line")
                .relationship,
            from: &strategy,
            to: &item,
        },
        Some(MultiplicityKind::Many),
    ));
    let shown = view(&document, "en");
    changed(set_text(
        &mut document,
        &shown,
        &item,
        TextField::MultiplicityLabel,
        "one per {list}",
        "en",
    ));
    assert_eq!(
        node_tokens(&document, &item),
        ["{item}", "{ja only}", "{list}"]
    );
    assert_eq!(node_tokens(&document, &top), ["{system}"]);
    assert!(node_tokens(&document, &strategy).is_empty());
    // Each token is one finding, about every node that uses it.
    let undeclared: Vec<(String, Vec<String>)> = of(&document, PatternRule::UndeclaredToken)
        .into_iter()
        .map(|finding| (finding.argument.expect("its token").1, finding.elements))
        .collect();
    assert_eq!(
        undeclared,
        [
            ("{system}".to_owned(), vec![top.clone()]),
            ("{item}".to_owned(), vec![item.clone()]),
            ("{ja only}".to_owned(), vec![item.clone()]),
            ("{list}".to_owned(), vec![item.clone()]),
        ]
    );
}

#[test]
fn af_gsn_027_a_token_no_parameter_declares_is_repaired_by_declaring_it() {
    let mut document = described();
    let top = first(&mut document, "Every item is safe.");
    let item = node(
        &mut document,
        Some(&top),
        ElementKind::Goal,
        "{item} is safe.",
    );
    mark(&mut document, &item);
    let findings = of(&document, PatternRule::UndeclaredToken);
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0].rule.code(), "AF-GSN-027");
    assert_eq!(findings[0].elements, std::slice::from_ref(&item));
    assert_eq!(findings[0].argument, Some(("token", "{item}".to_owned())));
    let shown = view(&document, "en");
    assert_eq!(
        pattern_repairs(&document, &shown, &findings[0]),
        [Repair::DeclareParameter {
            token: "{item}".to_owned(),
            refusal: None
        }]
    );
    // The repair: one batch, which makes the glossary and the term.
    let made = declare_parameter(
        &mut document,
        "{item}",
        "An item of the list.",
        "Glossary",
        None,
    )
    .expect("declared");
    assert!(of(&document, PatternRule::UndeclaredToken).is_empty());
    assert_eq!(found(&document), []);
    let read = round_trip(&document);
    let declared = parameters(&read, "en");
    assert_eq!(declared.len(), 1);
    assert_eq!(declared[0].id, made.term);
    assert_eq!(declared[0].token, "{item}");
    assert_eq!(
        declared[0].definition.as_deref(),
        Some("An item of the list.")
    );
    let term = read.get(&made.term).expect("the term");
    assert_eq!(term.kind(), SacmKind::Term);
    assert!(term.is_abstract());
    // Named as it is written: SACM 2.3 §8.6 gives every element a name.
    assert_eq!(term.name().and_then(|name| name.content()), Some("{item}"));
    // In the glossary made for it, in the pattern's root.
    let package = term.parent().expect("its package");
    assert_eq!(package.kind(), SacmKind::TerminologyPackage);
    assert_eq!(
        package.name().and_then(|name| name.content()),
        Some("Glossary")
    );
    assert_eq!(
        package.parent().map(|root| root.kind()),
        Some(SacmKind::AssuranceCasePackage)
    );
    assert_eq!(found(&read), []);
}

#[test]
fn w79_declares_in_the_first_glossary_and_without_a_definition() {
    let mut document = sample("pattern-file.sacm.xmi");
    let before: Vec<String> = document
        .elements()
        .filter(|element| element.kind() == SacmKind::TerminologyPackage)
        .map(|package| package.id().as_str().to_owned())
        .collect();
    let term = declare(&mut document, "  {threat}  ", "");
    let element = document.get(&term).expect("made");
    assert_eq!(element.value(), Some("{threat}"));
    assert_eq!(element.descriptions().count(), 0);
    assert_eq!(
        element
            .parent()
            .map(|package| package.id().as_str().to_owned()),
        Some("tp_pattern".to_owned())
    );
    let after: Vec<String> = document
        .elements()
        .filter(|element| element.kind() == SacmKind::TerminologyPackage)
        .map(|package| package.id().as_str().to_owned())
        .collect();
    assert_eq!(before, after);
    let read = round_trip(&document);
    assert_eq!(
        parameters(&read, "en")
            .iter()
            .map(|parameter| parameter.token.as_str())
            .collect::<Vec<_>>(),
        ["{command}", "{threat}"]
    );
}

#[test]
fn af_gsn_028_a_parameter_no_text_uses_is_repaired_by_removing_it() {
    let mut document = sample("pattern-file.sacm.xmi");
    let term = declare(&mut document, "{unused}", "Nothing uses it.");
    let findings = of(&document, PatternRule::UnusedParameter);
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0].rule.code(), "AF-GSN-028");
    assert_eq!(findings[0].elements, std::slice::from_ref(&term));
    assert_eq!(findings[0].argument, Some(("token", "{unused}".to_owned())));
    let shown = view(&document, "en");
    assert_eq!(
        pattern_repairs(&document, &shown, &findings[0]),
        [Repair::RemoveParameter {
            term: term.clone(),
            token: "{unused}".to_owned(),
            refusal: None
        }]
    );
    af_terms::edit::remove_term(&mut document, &term).expect("removed");
    assert_eq!(found(&document), []);
    round_trip(&document);
}

/// A pattern whose one Goal has a Context, and an ACP of `kind` on the
/// line between them: the Goal, and the Claim the ACP made.
fn with_acp(kind: AcpKind) -> (Document, String, String) {
    let mut document = described();
    let goal = first(&mut document, "Each command is safe.");
    let context = node(
        &mut document,
        Some(&goal),
        ElementKind::Context,
        "The commands.",
    );
    let shown = view(&document, "en");
    let edge = shown
        .edges
        .iter()
        .find(|edge| edge.from == goal && edge.to == context)
        .expect("the line");
    let claim = add_acp(
        &mut document,
        &shown,
        Line {
            relationship: &edge.relationship,
            from: &goal,
            to: &context,
        },
        kind,
        "Confidence",
    )
    .expect("the ACP")
    .element;
    (document, goal, claim)
}

#[test]
fn an_acp_description_uses_a_token_as_a_node_does_and_keeps_its_parameter() {
    // #847's blind spot: an ACP's description is drawn, though not a node.
    let (mut document, _, claim) = with_acp(AcpKind::Description);
    let shown = view(&document, "en");
    assert!(shown.descriptions.iter().any(|node| node.id == claim));
    changed(set_text(
        &mut document,
        &shown,
        &claim,
        TextField::Statement,
        "{command} is argued over well.",
        "en",
    ));
    // Undeclared, it is found there.
    let findings = of(&document, PatternRule::UndeclaredToken);
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0].elements, std::slice::from_ref(&claim));
    // Declared, it is used: not unused, and not asked for a mark the
    // description cannot take (W54 marks a node).
    let term = declare(&mut document, "{command}", "A command.");
    assert_eq!(found(&document), []);
    // Asked to remove it all the same, the repair refuses: a text uses it.
    assert!(token_used(&document, "{command}"));
    let stale = PatternFinding {
        rule: PatternRule::UnusedParameter,
        elements: vec![term.clone()],
        argument: Some(("token", "{command}".to_owned())),
    };
    let shown = view(&document, "en");
    assert_eq!(
        pattern_repairs(&document, &shown, &stale),
        [Repair::RemoveParameter {
            term,
            token: "{command}".to_owned(),
            refusal: Some(af_terms::edit::Refusal::InUse)
        }]
    );
    round_trip(&document);
}

#[test]
fn a_token_in_a_text_the_view_does_not_read_keeps_its_parameter() {
    // G2's rule, an implementation constraint that is not its ball's
    // label, uses {command}; no node's text does once they are changed.
    let mut document = sample("pattern-file.sacm.xmi");
    for id in ["G2", "C2", "G3", "G4", "Sn1"] {
        let shown = view(&document, "en");
        for language in ["en", "ja"] {
            changed(set_text(
                &mut document,
                &shown,
                id,
                TextField::Statement,
                "No token.",
                language,
            ));
        }
    }
    let findings = of(&document, PatternRule::UnusedParameter);
    assert_eq!(findings.len(), 1, "{:?}", found(&document));
    assert!(token_used(&document, "{command}"));
    let shown = view(&document, "en");
    assert!(matches!(
        pattern_repairs(&document, &shown, &findings[0]).as_slice(),
        [Repair::RemoveParameter {
            refusal: Some(af_terms::edit::Refusal::InUse),
            ..
        }]
    ));
    // A term's own text, in the glossary, is no use.
    declare(&mut document, "{spare}", "What {spare} stands for.");
    assert!(!token_used(&document, "{spare}"));
}

#[test]
fn af_gsn_029_a_token_in_a_concrete_element_is_repaired_by_marking_it() {
    let mut document = described();
    let top = first(&mut document, "{system} is safe.");
    declare(&mut document, "{system}", "The system argued over.");
    let findings = of(&document, PatternRule::TokenOnConcrete);
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0].rule.code(), "AF-GSN-029");
    assert_eq!(findings[0].elements, std::slice::from_ref(&top));
    assert_eq!(
        findings[0].argument,
        Some(("tokens", "{system}".to_owned()))
    );
    let shown = view(&document, "en");
    assert_eq!(
        pattern_repairs(&document, &shown, &findings[0]),
        [Repair::MarkUninstantiated {
            element: top.clone(),
            refusal: None
        }]
    );
    mark(&mut document, &top);
    assert_eq!(found(&document), []);
    // Several tokens: one finding, every token named.
    let other = node(
        &mut document,
        Some(&top),
        ElementKind::Goal,
        "{a} and {b}, then {a}.",
    );
    let findings = of(&document, PatternRule::TokenOnConcrete);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].elements, [other]);
    assert_eq!(findings[0].argument, Some(("tokens", "{a} {b}".to_owned())));
}

#[test]
fn af_gsn_030_the_top_is_not_exactly_one_goal() {
    let mut document = described();
    // The Goal a new pattern starts with is its one top.
    let goal = first(&mut document, "One claim.");
    assert!(of(&document, PatternRule::TopNotOneGoal).is_empty());
    // Context below the top is no top; a second top Goal is.
    node(
        &mut document,
        Some(&goal),
        ElementKind::Context,
        "Its context.",
    );
    assert!(of(&document, PatternRule::TopNotOneGoal).is_empty());
    // A counter goal challenging the top is no top, and leaves the top one.
    let shown = view(&document, "en");
    challenge(
        &mut document,
        &shown,
        Challenged::Node(&goal),
        ElementKind::Goal,
    )
    .expect("challenged");
    assert!(
        of(&document, PatternRule::TopNotOneGoal).is_empty(),
        "{:?}",
        found(&document)
    );
    let second = node(&mut document, None, ElementKind::Goal, "Another claim.");
    let findings = of(&document, PatternRule::TopNotOneGoal);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].rule.code(), "AF-GSN-030");
    assert_eq!(findings[0].elements, [goal.clone(), second.clone()]);
    let shown = view(&document, "en");
    assert_eq!(pattern_repairs(&document, &shown, &findings[0]), []);
    // Nothing at all: no top.
    for id in [&second, &goal] {
        let shown = view(&document, "en");
        remove(&mut document, &shown, id).expect("removed");
    }
    let findings = of(&document, PatternRule::TopNotOneGoal);
    assert_eq!(findings.len(), 1);
    assert!(findings[0].elements.is_empty());
    // One top that is not a Goal.
    let mut document = sample("pattern-file.sacm.xmi");
    let shown = view(&document, "en");
    remove(&mut document, &shown, "G1").expect("removed");
    let findings = of(&document, PatternRule::TopNotOneGoal);
    assert_eq!(findings.len(), 1, "{:?}", found(&document));
}

#[test]
fn af_gsn_030_another_module_has_a_top_of_its_own() {
    // An ACP's confidence argument is a module beside the pattern's, its
    // Claim its top Goal (W34): the main module still has one top.
    let (mut document, goal, claim) = with_acp(AcpKind::Argument);
    let shown = view(&document, "en");
    assert!(shown.nodes.iter().any(|node| node.id == claim));
    assert_ne!(
        shown
            .nodes
            .iter()
            .find(|node| node.id == claim)
            .map(|node| &node.module),
        shown
            .nodes
            .iter()
            .find(|node| node.id == goal)
            .map(|node| &node.module),
    );
    assert_eq!(tops(&shown), std::slice::from_ref(&goal));
    assert!(
        of(&document, PatternRule::TopNotOneGoal).is_empty(),
        "{:?}",
        found(&document)
    );
    // A second top in the main module is found, the other module's not.
    let second = node(&mut document, None, ElementKind::Goal, "Another claim.");
    let findings = of(&document, PatternRule::TopNotOneGoal);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].elements, [goal, second]);
}

#[test]
fn af_gsn_030_a_defeated_line_reaches_its_node() {
    // I1, G1's support by G2 through S1, defeated: drawn as support, with
    // the cross (DF4), below G1.
    let path = format!(
        "{}/../../testdata/sacm/pattern-file.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).expect("the sample");
    let from = r#"xmi:id="I1" source="G2" target="G1" reasoning="S1""#;
    assert_eq!(text.matches(from).count(), 1);
    let defeated = text.replace(from, &format!(r#"{from} assertionDeclaration="defeated""#));
    let document = strict(defeated.as_bytes());
    let shown = view(&document, "en");
    assert!(
        shown
            .edges
            .iter()
            .any(|edge| edge.to == "G2" && edge.kind == EdgeKind::SupportedBy && edge.defeated),
        "{:?}",
        shown.edges
    );
    assert_eq!(tops(&shown), ["G1"]);
    assert!(
        of(&document, PatternRule::TopNotOneGoal).is_empty(),
        "{:?}",
        found(&document)
    );
}

#[test]
fn af_gsn_031_and_032_the_identifier_version_and_description() {
    let mut document = new_pattern(
        "Bare",
        "Main argument",
        PatternNamed {
            identifier: "bare",
            version: "1",
        },
    )
    .expect("made")
    .document;
    node(&mut document, None, ElementKind::Goal, "One claim.");
    let topics = |document: &Document, rule: PatternRule| -> Vec<String> {
        of(document, rule)
            .into_iter()
            .map(|finding| {
                assert!(finding.elements.is_empty());
                let (name, topic) = finding.argument.expect("its topic");
                assert_eq!(name, "topic");
                topic
            })
            .collect()
    };
    assert!(topics(&document, PatternRule::NotIdentified).is_empty());
    assert_eq!(
        topics(&document, PatternRule::NotDescribed),
        ["intent", "applicability", "consequences"]
    );
    assert_eq!(PatternRule::NotDescribed.code(), "AF-GSN-032");
    assert!(!PatternRule::NotDescribed.is_warning());
    changed(set_pattern_text(
        &mut document,
        PatternTopic::Identifier,
        "",
        "en",
    ));
    changed(set_pattern_text(
        &mut document,
        PatternTopic::Version,
        "",
        "en",
    ));
    assert_eq!(
        topics(&document, PatternRule::NotIdentified),
        ["identifier", "version"]
    );
    assert_eq!(PatternRule::NotIdentified.code(), "AF-GSN-031");
    assert!(PatternRule::NotIdentified.is_warning());
    // A topic held only in Japanese is there.
    changed(set_pattern_text(
        &mut document,
        PatternTopic::Intent,
        "各項目について論証する。",
        "ja",
    ));
    assert_eq!(
        topics(&document, PatternRule::NotDescribed),
        ["applicability", "consequences"]
    );
}

#[test]
fn a_case_is_not_checked_and_declares_nothing() {
    let mut document = new_case("Case", "Main argument").expect("made").document;
    let top = node(&mut document, None, ElementKind::Goal, "{system} is safe.");
    assert_eq!(node_tokens(&document, &top), ["{system}"]);
    assert_eq!(found(&document), []);
    let before = written(&document);
    assert_eq!(
        declaration_refusal(&document, "{system}"),
        Some(Refusal::ParameterPatternOnly)
    );
    assert!(matches!(
        declare_parameter(&mut document, "{system}", "", "Glossary", None),
        Err(AddError::Refused(Refusal::ParameterPatternOnly))
    ));
    assert_eq!(written(&document), before);
    assert_eq!(Refusal::ParameterPatternOnly.code(), "AF-EDIT-091");
}

#[test]
fn w79_refuses_what_is_not_one_token_and_a_token_written_already() {
    let mut document = sample("pattern-file.sacm.xmi");
    // A concrete term written as a token: told apart by nothing (W40).
    af_terms::edit::add_term(
        &mut document,
        af_terms::edit::Place {
            package: None,
            new_package_name: "Glossary",
            new_package_language: None,
        },
        "",
        "{plain}",
        None,
        &[],
    )
    .expect("added");
    let before = written(&document);
    for (token, refusal) in [
        ("command", Refusal::NotAToken),
        ("{a} {b}", Refusal::NotAToken),
        ("{}", Refusal::NotAToken),
        ("<software Y>", Refusal::NotAToken),
        ("{command}", Refusal::TokenTaken),
        (" {command} ", Refusal::TokenTaken),
        ("{plain}", Refusal::TokenTaken),
    ] {
        assert_eq!(
            declaration_refusal(&document, token),
            Some(refusal),
            "{token}"
        );
        assert!(
            matches!(
                declare_parameter(&mut document, token, "", "Glossary", None),
                Err(AddError::Refused(found)) if found == refusal
            ),
            "{token}"
        );
        assert_eq!(written(&document), before, "{token}");
    }
    assert_eq!(Refusal::NotAToken.code(), "AF-EDIT-092");
    assert_eq!(Refusal::TokenTaken.code(), "AF-EDIT-093");
    // The concrete term declares nothing: the token stays undeclared, and
    // its repair says why it cannot be made.
    let shown = view(&document, "en");
    changed(set_text(
        &mut document,
        &shown,
        "G3",
        TextField::Statement,
        "{plain} refuses an argument.",
        "en",
    ));
    let findings = of(&document, PatternRule::UndeclaredToken);
    assert_eq!(findings.len(), 1);
    let shown = view(&document, "en");
    assert_eq!(
        pattern_repairs(&document, &shown, &findings[0]),
        [Repair::DeclareParameter {
            token: "{plain}".to_owned(),
            refusal: Some(Refusal::TokenTaken)
        }]
    );
}

/// #1770: a token only a line's description uses is a text's: undeclared, it
/// is said so, by the line's relationship; declared, it is used.
#[test]
fn issue_1770_a_token_in_a_lines_description_is_a_use() {
    let mut document = sample("pattern-use.sacm.xmi");
    let before = found(&document);
    sacm::edit::apply(
        &mut document,
        sacm::edit::CreateDescription::new("I1", sacm::model::LangString::new("By {basis}.")),
    )
    .expect("set");
    let undeclared = of(&document, PatternRule::UndeclaredToken);
    assert_eq!(undeclared.len(), 1);
    assert_eq!(undeclared[0].elements, ["I1"]);
    assert_eq!(
        undeclared[0].argument,
        Some(("token", "{basis}".to_owned()))
    );
    declare(
        &mut document,
        "{basis}",
        "How the list is known to be whole.",
    );
    assert_eq!(found(&document), before);
}
