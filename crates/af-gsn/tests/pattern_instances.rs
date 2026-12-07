//! The case's checks of a pattern's use (pattern templates plan, T5; R36,
//! W82 and AF-GSN-033 of `docs/standards/sacm-gsn-mapping.md`).
//!
//! An instance names its pattern element by `abstractForm` (W81): what it
//! instantiates is read from that (R36); a token its pattern declares, left
//! in its texts, is a parameter left unfilled (AF-GSN-033); and the copy of
//! the pattern is removed whole only while no instance names it (W82).

use af_gsn::commands::{
    AddError, BallAnswer, PatternUse, Refusal, TextField, new_case, pattern_removal,
    remove_pattern, set_text, use_pattern,
};
use af_gsn::parameters::{PatternRule, check};
use af_gsn::pattern::instance_of;
use af_gsn::view::{View, view};
use af_terms::scope::{pattern_package_id, pattern_packages};
use sacm::edit::{self, SetReferences};
use sacm::model::{Document, ReferenceEnd};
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

/// Written and read back strictly, with no diagnostic from the read or
/// from libSACM's validation.
fn round_trip(document: &Document) -> Document {
    let written = xmi::write(document, &WriteOptions::default()).expect("written");
    let read = strict(written.as_bytes());
    assert!(
        sacm::validation::validate(&read).is_empty(),
        "{:?}",
        sacm::validation::validate(&read)
    );
    read
}

/// A new case with `pattern-use.sacm.xmi` used on its G1: `commands` the
/// instances of G2's solid ball, A1 included or not, `{list}` given as
/// `list`. The case, and the SACM id of the copy.
fn used(commands: &[&str], assumption: bool, list: &str) -> (Document, String) {
    let pattern = sample("pattern-use.sacm.xmi");
    let made = new_case("Shell case", "Main argument").expect("made");
    let mut document = made.document;
    let values = vec![("{list}".to_owned(), list.to_owned())];
    let balls = [
        BallAnswer::Optional {
            element: "A1".to_owned(),
            included: assumption,
        },
        BallAnswer::Many {
            element: "G2".to_owned(),
            instances: commands
                .iter()
                .map(|name| vec![("{command}".to_owned(), (*name).to_owned())])
                .collect(),
        },
    ];
    let request = PatternUse {
        pattern: &pattern,
        goal: Some(&made.goal),
        package: None,
        values: &values,
        balls: &balls,
        take_statement: true,
        language: "en",
    };
    let shown = view(&document, "en");
    let used = use_pattern(&mut document, &shown, &request).expect("built");
    (document, used.copy)
}

fn node_saying<'v>(view: &'v View, statement: &str) -> &'v af_gsn::view::Node {
    view.nodes
        .iter()
        .find(|node| node.statement.as_deref() == Some(statement))
        .unwrap_or_else(|| panic!("no node says {statement:?}"))
}

fn left(document: &Document) -> Vec<(Vec<String>, Option<String>)> {
    let shown = view(document, "en");
    check(document, &shown)
        .into_iter()
        .inspect(|finding| assert_eq!(finding.rule, PatternRule::TokenInInstance))
        .map(|finding| {
            (
                finding.elements,
                finding.argument.map(|(name, value)| {
                    assert_eq!(name, "tokens");
                    value
                }),
            )
        })
        .collect()
}

fn refusal(result: Result<sacm::edit::BatchMutation, AddError>) -> Refusal {
    match result {
        Err(AddError::Refused(refusal)) => refusal,
        Err(other) => panic!("refused by libSACM: {other:?}"),
        Ok(_) => panic!("removed"),
    }
}

#[test]
fn an_instance_names_its_pattern_its_version_and_its_element() {
    let (document, copy) = used(&["open_case"], true, "the command table");
    let shown = view(&document, "en");
    let open = node_saying(
        &shown,
        "open_case checks its arguments and acts only on the open case.",
    );
    let instance = instance_of(&document, &open.id, "en").expect("an instance");
    assert_eq!(instance.package, copy);
    assert_eq!(instance.name.as_deref(), Some("Argument over each command"));
    assert_eq!(
        instance.identifier.as_deref(),
        Some("argument-over-each-command")
    );
    assert_eq!(instance.version.as_deref(), Some("1.1"));
    assert_eq!(
        pattern_package_id(&document, &instance.element).as_deref(),
        Some(copy.as_str())
    );
    // The element as the copy's diagram draws it.
    assert_eq!(instance.element_identifier, "G2");
    let assumption = node_saying(
        &shown,
        "The interface reaches the shell by no other way than its commands.",
    );
    assert_eq!(
        instance_of(&document, &assumption.id, "en")
            .map(|instance| instance.element_identifier)
            .as_deref(),
        Some("A1")
    );
    // The Goal used on stands for a concrete top: no instance. Nor is the
    // copy's own element, nor a node of the case's own.
    let top = shown.nodes.iter().find(|node| node.identifier == "G1");
    assert_eq!(
        top.and_then(|top| instance_of(&document, &top.id, "en")),
        None
    );
    assert_eq!(instance_of(&document, &instance.element, "en"), None);
    // The strategy is concrete in the pattern: copied, not linked.
    let strategy = node_saying(&shown, "Argument over each command of the desktop shell.");
    assert_eq!(instance_of(&document, &strategy.id, "en"), None);
}

#[test]
fn a_use_leaves_no_token_and_a_token_typed_back_is_found() {
    let (mut document, _) = used(&["open_case", "save_case"], true, "the command table");
    assert_eq!(left(&document), []);
    let shown = view(&document, "en");
    let open = node_saying(
        &shown,
        "open_case checks its arguments and acts only on the open case.",
    )
    .id
    .clone();
    set_text(
        &mut document,
        &shown,
        &open,
        TextField::Statement,
        "{command} checks its arguments and acts only on the open case.",
        "en",
    )
    .expect("set");
    let document = round_trip(&document);
    assert_eq!(
        left(&document),
        [(vec![open], Some("{command}".to_owned()))]
    );
}

#[test]
fn a_value_that_is_a_token_of_the_pattern_is_found_in_every_instance_it_fills() {
    // `{command}` given as the list: C1 says "The commands {command} lists."
    let (document, _) = used(&["open_case"], false, "{command}");
    let shown = view(&document, "en");
    let list = node_saying(&shown, "The commands {command} lists.");
    assert_eq!(
        left(&document),
        [(vec![list.id.clone()], Some("{command}".to_owned()))]
    );
}

#[test]
fn a_token_its_pattern_does_not_declare_or_in_no_instance_is_plain_text() {
    let (mut document, _) = used(&["open_case"], true, "the command table");
    let shown = view(&document, "en");
    let open = node_saying(
        &shown,
        "open_case checks its arguments and acts only on the open case.",
    )
    .id
    .clone();
    let top = shown
        .nodes
        .iter()
        .find(|node| node.identifier == "G1")
        .map(|node| node.id.clone())
        .expect("G1");
    // A token the pattern does not declare, in an instance.
    set_text(
        &mut document,
        &shown,
        &open,
        TextField::Statement,
        "{verb} checks its arguments.",
        "en",
    )
    .expect("set");
    // A token the pattern declares, in the case's own Goal, which is no
    // instance: the pattern's top is concrete.
    let shown = view(&document, "en");
    set_text(
        &mut document,
        &shown,
        &top,
        TextField::Statement,
        "Every {command} is checked.",
        "en",
    )
    .expect("set");
    assert_eq!(left(&document), []);
}

#[test]
fn a_token_in_the_japanese_statement_or_the_name_of_an_instance_is_found() {
    let (mut document, _) = used(&["open_case"], true, "the command table");
    let shown = view(&document, "en");
    let threat = node_saying(&shown, "The threat model's entry for open_case.")
        .id
        .clone();
    set_text(
        &mut document,
        &shown,
        &threat,
        TextField::Statement,
        "{list} の脅威モデルの項目。",
        "ja",
    )
    .expect("set");
    let shown = view(&document, "en");
    set_text(
        &mut document,
        &shown,
        &threat,
        TextField::Name,
        "Threat entry for {command}",
        "en",
    )
    .expect("set");
    assert_eq!(
        left(&document),
        [(vec![threat], Some("{command} {list}".to_owned()))]
    );
}

#[test]
fn the_copy_is_not_removed_while_an_instance_names_it() {
    let (mut document, copy) = used(&["open_case"], true, "the command table");
    let before = document.clone();
    assert_eq!(
        pattern_removal(&document, &copy),
        Err(Refusal::PatternInUse)
    );
    assert_eq!(
        refusal(remove_pattern(&mut document, &copy)),
        Refusal::PatternInUse
    );
    assert_eq!(document, before);
    assert_eq!(Refusal::PatternInUse.code(), "AF-EDIT-106");
}

#[test]
fn the_copy_no_instance_names_is_removed_whole() {
    // Nothing built that names the copy: no command, no assumption.
    let (mut document, copy) = used(&[], false, "the command table");
    let shown = view(&document, "en");
    assert_eq!(pattern_removal(&document, &copy), Ok(()));
    let mutation = remove_pattern(&mut document, &copy).expect("removed");
    assert!(
        mutation
            .deleted_ids()
            .iter()
            .any(|id| id.as_str() == copy.as_str())
    );
    assert!(pattern_packages(&document).is_empty());
    let document = round_trip(&document);
    // The case is as it was.
    assert_eq!(view(&document, "en").nodes, shown.nodes);
}

#[test]
fn an_instance_removed_frees_the_copy() {
    let (mut document, copy) = used(&["open_case"], true, "the command table");
    let instances: Vec<String> = document
        .elements()
        .filter(|element| {
            element.abstract_form().is_some()
                && pattern_package_id(&document, element.id().as_str()).is_none()
        })
        .map(|element| element.id().as_str().to_owned())
        .collect();
    assert!(!instances.is_empty());
    for id in &instances {
        edit::apply(
            &mut document,
            SetReferences::clear(id.as_str(), ReferenceEnd::AbstractForm),
        )
        .expect("cleared");
    }
    remove_pattern(&mut document, &copy).expect("removed");
    round_trip(&document);
}

#[test]
fn what_is_no_pattern_package_is_not_removed_as_one() {
    let (mut document, copy) = used(&[], false, "the command table");
    let root = document
        .roots()
        .next()
        .map(|root| root.id().as_str().to_owned())
        .expect("a root");
    // A package inside the copy is the copy's, not a copy.
    let inner = document
        .get(&copy)
        .and_then(|copy| copy.children().find(|child| child.kind().is_package()))
        .map(|inner| inner.id().as_str().to_owned())
        .expect("a package in the copy");
    let before = document.clone();
    for id in [root.as_str(), inner.as_str(), "nothing"] {
        assert_eq!(
            refusal(remove_pattern(&mut document, id)),
            Refusal::NotAPatternPackage,
            "{id}"
        );
    }
    assert_eq!(document, before);
    assert_eq!(Refusal::NotAPatternPackage.code(), "AF-EDIT-107");
}

#[test]
fn the_copy_another_reference_reaches_into_is_not_removed() {
    let (mut document, copy) = used(&[], false, "the command table");
    let shown = view(&document, "en");
    let top = shown
        .nodes
        .iter()
        .find(|node| node.identifier == "G1")
        .map(|node| node.id.clone())
        .expect("G1");
    let held = document
        .get(&copy)
        .and_then(|copy| {
            copy.descendants()
                .map(|(held, _)| held)
                .find(|held| held.kind() == sacm::model::ElementKind::Claim)
        })
        .map(|claim| claim.id().as_str().to_owned())
        .expect("a claim in the copy");
    // As a file from another tool may: a case element citing the copy's.
    edit::apply(
        &mut document,
        SetReferences::new(top.as_str(), ReferenceEnd::CitedElement, [held.as_str()]),
    )
    .expect("cited");
    let before = document.clone();
    assert_eq!(
        refusal(remove_pattern(&mut document, &copy)),
        Refusal::ModuleReferredTo
    );
    assert_eq!(document, before);
}
