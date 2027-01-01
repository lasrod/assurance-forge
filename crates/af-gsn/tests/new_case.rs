//! A new case (W51): an `AssuranceCasePackage` holding one `ArgumentPackage`
//! with one top-level Goal, G1, that says nothing yet. It reads back by a
//! strict read with no diagnostics, is valid, writes the same bytes again,
//! and is drawn as that one Goal, with nothing the GSN checks object to.

use af_gsn::commands::{Target, add, new_case};
use af_gsn::view::{NodeKind, view};
use af_gsn::wellformed::check;
use af_gsn::{ElementKind, view::Code};
use sacm::model::{AssertionDeclaration, ElementKind as SacmKind};
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

fn strict(bytes: &[u8]) -> sacm::xmi::ReadOutput {
    xmi::read(bytes, &ReadOptions::default().with_mode(Mode::Strict))
        .unwrap_or_else(|error| panic!("a strict read refused the new case: {error:?}"))
}

#[test]
fn a_new_case_is_a_case_package_an_argument_package_and_one_goal() {
    let made = new_case("New assurance case", "Main argument").expect("made");
    let document = &made.document;
    let roots: Vec<_> = document.roots().collect();
    assert_eq!(roots.len(), 1, "one root");
    let case = roots[0];
    assert_eq!(case.kind(), SacmKind::AssuranceCasePackage);
    assert_eq!(
        case.name().and_then(|name| name.content()),
        Some("New assurance case")
    );
    let children: Vec<_> = case.children().collect();
    assert_eq!(children.len(), 1, "one package in the case");
    let package = children[0];
    assert_eq!(package.kind(), SacmKind::ArgumentPackage);
    assert_eq!(
        package.name().and_then(|name| name.content()),
        Some("Main argument")
    );
    let elements: Vec<_> = package.children().collect();
    assert_eq!(elements.len(), 1, "one element in the package");
    let goal = elements[0];
    assert_eq!(goal.id().as_str(), made.goal);
    assert_eq!(goal.kind(), SacmKind::Claim);
    // W8: asserted, as an add from the empty canvas makes a Goal.
    assert!(matches!(
        goal.assertion_declaration(),
        None | Some(AssertionDeclaration::Asserted)
    ));
    // W12: no text the author did not write.
    assert_eq!(
        goal.name().and_then(|name| name.content()).unwrap_or(""),
        ""
    );
    assert_eq!(goal.descriptions().count(), 0);
}

#[test]
fn a_new_case_reads_back_strictly_is_valid_and_writes_the_same_again() {
    let made = new_case("New assurance case", "Main argument").expect("made");
    let written = xmi::write(&made.document, &WriteOptions::default()).expect("written");
    let read = strict(written.as_bytes());
    assert!(read.diagnostics().is_empty(), "{:?}", read.diagnostics());
    assert_eq!(read.document(), &made.document, "reads back as made");
    assert!(sacm::validation::validate(read.document()).is_empty());
    let again = xmi::write(read.document(), &WriteOptions::default()).expect("written again");
    assert_eq!(again, written, "the writer round-trips it without change");
}

#[test]
fn a_new_case_is_drawn_as_one_goal_g1_with_nothing_wrong() {
    let made = new_case("New assurance case", "Main argument").expect("made");
    let shown = view(&made.document, "en");
    assert_eq!(shown.nodes.len(), 1);
    let goal = &shown.nodes[0];
    assert_eq!(goal.id, made.goal);
    assert_eq!(goal.kind, NodeKind::Goal);
    assert_eq!(goal.identifier, "G1");
    assert!(!goal.undeveloped);
    assert!(shown.edges.is_empty());
    assert!(shown.findings.is_empty(), "{:?}", shown.findings);
    assert!(
        shown
            .unplaced
            .iter()
            .all(|item| item.code == Code::Placeholder),
        "{:?}",
        shown.unplaced
    );
    assert!(check(&made.document, &shown).is_empty());
}

#[test]
fn the_user_builds_under_the_new_goal() {
    let mut made = new_case("新しいケース", "主論証").expect("made");
    let shown = view(&made.document, "ja");
    let added = add(
        &mut made.document,
        &shown,
        Target::Node(&made.goal),
        ElementKind::Strategy,
    )
    .expect("a Strategy goes under G1");
    let shown = view(&made.document, "ja");
    let strategy = shown
        .nodes
        .iter()
        .find(|node| node.id == added.element)
        .expect("drawn");
    assert_eq!(strategy.kind, NodeKind::Strategy);
    assert_eq!(strategy.identifier, "S1");
    // The interface's words, kept as given.
    let case = made.document.roots().next().expect("a root");
    assert_eq!(
        case.name().and_then(|name| name.content()),
        Some("新しいケース")
    );
    let written = xmi::write(&made.document, &WriteOptions::default()).expect("written");
    assert_eq!(strict(written.as_bytes()).document(), &made.document);
}

/// The name is written as given (#1772): a character a file cannot hold is
/// refused where it stands beside the name too.
#[test]
fn issue_1772_a_new_cases_name_is_written_as_given() {
    let made = new_case(" Case ", "Main").unwrap_or_else(|error| panic!("{error}"));
    let root = made.document.roots().next();
    let name = root.and_then(|root| root.name());
    assert_eq!(
        name.map(|name| (name.content(), name.lang())),
        Some((Some(" Case "), Some("en")))
    );
    let vertical_tab = char::from(11);
    assert!(new_case(&format!("{vertical_tab}Case"), "Main").is_err());
}
