//! Identifiers per module (MX22 b of the modular plan, M11): "each argument
//! module has its own namespace for identifiers" (GSN v3 §1:4.2.2), so a
//! file whose modules each number from G1 opens with no AF-GSN-009; W15
//! refuses an identifier another element of the same module has, and W38
//! renumbers only nodes of one module that share one; W10 still numbers a
//! new node above every identifier in the file; and where the whole case
//! shows two nodes of different modules with one identifier, each is shown
//! as `[Module]G1` (§2:9.6.4).

use af_gsn::ElementKind;
use af_gsn::commands::{
    AddError, Refusal, Target, TextField, TextSet, add, renumber, renumbering, set_text,
};
use af_gsn::view::{self, of_package, view};
use af_gsn::wellformed::{self, Rule};
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

const PER_MODULE: &str = "modules-numbered-per-module.sacm.xmi";

fn strict(bytes: &[u8]) -> sacm::xmi::ReadOutput {
    xmi::read(bytes, &ReadOptions::default().with_mode(Mode::Strict))
        .unwrap_or_else(|error| panic!("a strict read refused it: {error:?}"))
}

fn sample(name: &str) -> Document {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let read = strict(&bytes);
    assert!(read.diagnostics().is_empty(), "{:?}", read.diagnostics());
    read.document().clone()
}

fn node<'v>(shown: &'v view::View, id: &str) -> &'v view::Node {
    shown
        .nodes
        .iter()
        .find(|node| node.id == id)
        .unwrap_or_else(|| panic!("{id} is drawn"))
}

fn shared(document: &Document) -> Vec<Vec<String>> {
    let shown = view(document, "en");
    wellformed::check(document, &shown)
        .into_iter()
        .filter(|finding| finding.rule == Rule::DuplicateIdentifier)
        .map(|finding| finding.nodes)
        .collect()
}

fn refused<T: std::fmt::Debug>(result: Result<T, AddError>) -> Refusal {
    match result {
        Err(AddError::Refused(refusal)) => refusal,
        other => panic!("not refused: {other:?}"),
    }
}

fn identify(document: &mut Document, id: &str, identifier: &str) {
    let shown = view(document, "en");
    match set_text(
        document,
        &shown,
        id,
        TextField::Identifier,
        identifier,
        "en",
    ) {
        Ok(TextSet::Changed(_)) => {}
        other => panic!("{id} given {identifier}: {other:?}"),
    }
}

/// Writes `identifier` into the identifier tag of `id`, unchecked.
fn retag(document: &mut Document, id: &str, identifier: &str) {
    let tag = document
        .get(id)
        .and_then(|element| element.tagged_values().next())
        .map(|tag| tag.id().clone())
        .unwrap_or_else(|| panic!("setup: {id} is tagged"));
    sacm::edit::batch(document, |tx| -> Result<(), sacm::edit::BatchError> {
        tx.apply(sacm::edit::SetContent::new(
            tag,
            [sacm::model::LangString::new(identifier)]
                .into_iter()
                .collect::<sacm::model::MultiLangString>(),
        ))?;
        Ok(())
    })
    .expect("setup");
}

#[test]
fn a_file_numbered_per_module_opens_with_no_af_gsn_009() {
    let document = sample(PER_MODULE);
    let shown = view(&document, "en");
    // Both modules number from G1, and G1, S1, G2, G3, Sn1 and C1 are in
    // each.
    for identifier in ["G1", "S1", "G2", "G3", "Sn1", "C1"] {
        for module in ["pkg_vehicle", "pkg_braking"] {
            assert!(
                shown.nodes.iter().any(|node| node.identifier == identifier
                    && node.module.as_deref() == Some(module)
                    && node.away.is_none()),
                "{identifier} in {module}"
            );
        }
    }
    assert!(shown.findings.is_empty(), "{:?}", shown.findings);
    let rules: Vec<Rule> = wellformed::check(&document, &shown)
        .iter()
        .map(|finding| finding.rule)
        .collect();
    assert!(rules.is_empty(), "{rules:?}");
    // It writes back as it was read: nothing is renumbered on reading.
    let written = xmi::write(&document, &WriteOptions::default()).expect("written");
    assert_eq!(strict(written.as_bytes()).document(), &document);
}

#[test]
fn nodes_of_one_module_that_share_an_identifier_are_still_reported() {
    // Of one module, as before (GSN3-CORE-010): the vehicle's G3 given G2.
    let mut document = sample(PER_MODULE);
    // Tagged in the file, so the tag is changed as a file would have it:
    // W15 itself refuses it.
    retag(&mut document, "v_G3", "G2");
    assert_eq!(
        shared(&document),
        [vec!["v_G2".to_owned(), "v_G3".to_owned()]],
        "the vehicle's two, not the braking module's G2"
    );
    // Its repair renumbers the second of them only, above every G of the
    // file (W10): G4, since both modules have a G3.
    let shown = view(&document, "en");
    let nodes = shared(&document).remove(0);
    let given = renumbering(&document, &shown, &nodes).expect("offered");
    assert_eq!(given, [("v_G3".to_owned(), "G4".to_owned())]);
    renumber(&mut document, &shown, &nodes).expect("renumbered");
    assert!(shared(&document).is_empty());
    assert_eq!(node(&view(&document, "en"), "b_G2").identifier, "G2");
}

#[test]
fn w38_refuses_nodes_of_two_modules() {
    // Two modules' G1 are not one shared identifier (MX22): renumbering
    // them would change an identifier the standard allows.
    let mut document = sample(PER_MODULE);
    let shown = view(&document, "en");
    let nodes = ["v_G1".to_owned(), "b_G1".to_owned()];
    assert_eq!(
        renumbering(&document, &shown, &nodes),
        Err(Refusal::NothingToRenumber)
    );
    assert_eq!(
        refused(renumber(&mut document, &shown, &nodes)),
        Refusal::NothingToRenumber
    );
    assert_eq!(document, sample(PER_MODULE), "nothing changed");
}

#[test]
fn w15_refuses_only_an_identifier_of_the_same_module() {
    let mut document = sample(PER_MODULE);
    let shown = view(&document, "en");
    // Another vehicle node's: refused.
    assert_eq!(
        refused(set_text(
            &mut document,
            &shown,
            "v_G2",
            TextField::Identifier,
            "G3",
            "en"
        )),
        Refusal::IdentifierTaken
    );
    // The SACM id of an element of the same module, as before.
    assert_eq!(
        refused(set_text(
            &mut document,
            &shown,
            "v_G2",
            TextField::Identifier,
            "v_inf_braking",
            "en"
        )),
        Refusal::IdentifierTaken
    );
    assert_eq!(document, sample(PER_MODULE), "nothing changed");
    // The braking module's Sn2, which the vehicle module does not have, and
    // the SACM id of a braking element: each module has its own namespace.
    identify(&mut document, "v_Sn1", "Sn2");
    identify(&mut document, "v_C1", "b_ev_front");
    assert!(shared(&document).is_empty());
}

#[test]
fn w15_counts_no_away_element_in_the_module_that_cites() {
    // The vehicle's away goal shows the braking module's G1, of the braking
    // module's namespace (MX4): the vehicle's own G1 is given another
    // identifier and then G1 again.
    let mut document = sample(PER_MODULE);
    identify(&mut document, "v_G1", "Top");
    identify(&mut document, "v_G1", "G1");
    assert!(shared(&document).is_empty());
    assert_eq!(node(&view(&document, "en"), "v_away_G1").identifier, "G1");
}

#[test]
fn w10_still_numbers_above_every_identifier_in_the_file() {
    // The vehicle module has Sn1 alone; the braking module has Sn2. A new
    // vehicle Solution is Sn3, so the editor makes no duplicate itself
    // (MX22 b), and none across modules either.
    let mut document = sample(PER_MODULE);
    let shown = view(&document, "en");
    let added = add(
        &mut document,
        &shown,
        Target::Node("v_G2"),
        ElementKind::Solution,
    )
    .expect("added");
    let shown = view(&document, "en");
    assert_eq!(node(&shown, &added.element).identifier, "Sn3");
    assert!(node(&shown, &added.element).module_shown.is_none());
}

#[test]
fn the_whole_case_tells_apart_nodes_of_two_modules_that_share_an_identifier() {
    let document = sample(PER_MODULE);
    let whole = view(&document, "en");
    for (id, shown) in [
        ("v_G1", "[Vehicle]G1"),
        ("b_G1", "[Braking]G1"),
        ("v_S1", "[Vehicle]S1"),
        ("b_Sn1", "[Braking]Sn1"),
        ("b_C1", "[Braking]C1"),
    ] {
        assert_eq!(node(&whole, id).shown_identifier(), shown);
    }
    // One only the braking module has is shown as it is.
    assert_eq!(node(&whole, "b_Sn2").shown_identifier(), "Sn2");
    // An away element shows the identifier of what it cites, with its module
    // in its compartment (MX14): no `[Module]`.
    let away = node(&whole, "v_away_G1");
    assert!(away.away.is_some());
    assert_eq!(away.shown_identifier(), "G1");
    // In a package's diagram the nodes are of one module, and one of another
    // carries its package's name (A6): none is told apart by `[Module]`.
    for package in ["pkg_vehicle", "pkg_braking"] {
        let shown = of_package(&document, &whole, package).expect("a package");
        assert!(
            shown.nodes.iter().all(|node| node.module_shown.is_none()),
            "{package}"
        );
    }
}

#[test]
fn the_module_shown_is_the_module_identifier_of_mx5() {
    // Two modules with one name are told apart by their ids (MX5), so their
    // nodes are too.
    let mut document = sample(PER_MODULE);
    af_gsn::commands::rename_module(&mut document, "pkg_braking", "Vehicle")
        .expect_err("MX5: another package's name is refused");
    // A file may still have two modules of one name.
    sacm::edit::batch(&mut document, |tx| -> Result<(), sacm::edit::BatchError> {
        tx.apply(sacm::edit::SetName::new(
            sacm::model::ElementId::from("pkg_braking"),
            sacm::model::LangString::new("Vehicle"),
        ))?;
        Ok(())
    })
    .expect("setup");
    let whole = view(&document, "en");
    assert_eq!(node(&whole, "v_G1").shown_identifier(), "[pkg_vehicle]G1");
    assert_eq!(node(&whole, "b_G1").shown_identifier(), "[pkg_braking]G1");
}

/// An identifier that ends in the largest number has none above it: the
/// next element of its kind is given the lowest number free, where the
/// addition overflowed and the core stopped answering.
#[test]
fn w10_after_the_largest_number_the_lowest_free_is_given() {
    let mut document = sample(PER_MODULE);
    let largest = format!("G{}", u64::MAX);
    identify(&mut document, "v_G3", &largest);
    let mut given = Vec::new();
    for _ in 0..2 {
        let shown = view(&document, "en");
        let added = add(
            &mut document,
            &shown,
            Target::Node("v_G2"),
            ElementKind::Goal,
        )
        .unwrap_or_else(|error| panic!("added: {error:?}"));
        let shown = view(&document, "en");
        given.push(node(&shown, &added.element).identifier.clone());
    }
    // G1 to G3 are the file's; a number is not given twice.
    assert_eq!(given, ["G4", "G5"]);
}

/// The same where a shared identifier is given a new one (W38).
#[test]
fn w38_after_the_largest_number_the_lowest_free_is_given() {
    // The vehicle's G2 and G3 both given the largest.
    let mut document = sample(PER_MODULE);
    let largest = format!("G{}", u64::MAX);
    for id in ["v_G2", "v_G3"] {
        retag(&mut document, id, &largest);
    }
    let shown = view(&document, "en");
    let nodes = ["v_G2".to_owned(), "v_G3".to_owned()];
    assert_eq!(
        renumbering(&document, &shown, &nodes),
        Ok(vec![("v_G3".to_owned(), "G4".to_owned())])
    );
}
