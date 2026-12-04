//! A module added, renamed and removed (W57 to W59; modular plan MX15 a):
//! an empty argument package beside another, its name changed, and one that
//! holds nothing and that nothing refers to or into removed. Each refusal
//! leaves the document as it was, and each change is written and read back
//! strictly with no diagnostic.

use af_gsn::ElementKind;
use af_gsn::commands::{
    AddError, Refusal, Target, TextSet, add_in, add_module, module_removal, remove_module,
    rename_module,
};
use af_gsn::view::{module_identifier, of_package, view};
use sacm::edit::{self, AddReference, CreateArtifactReference, CreateTaggedValue};
use sacm::model::{Document, ElementKind as SacmKind, LangString, ReferenceEnd};
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

fn strict(bytes: &[u8]) -> sacm::xmi::ReadOutput {
    xmi::read(bytes, &ReadOptions::default().with_mode(Mode::Strict))
        .unwrap_or_else(|error| panic!("a strict read refused it: {error:?}"))
}

fn sample(name: &str) -> Document {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    strict(&bytes).document().clone()
}

/// Written and read back strictly: no diagnostic, the same document, and
/// the same bytes written again.
fn reads_back(document: &Document) {
    let written = xmi::write(document, &WriteOptions::default()).expect("written");
    let read = strict(written.as_bytes());
    assert!(read.diagnostics().is_empty(), "{:?}", read.diagnostics());
    assert_eq!(read.document(), document, "reads back as written");
    let again = xmi::write(read.document(), &WriteOptions::default()).expect("written again");
    assert_eq!(again, written);
}

fn name_of(document: &Document, id: &str) -> Option<String> {
    document
        .get(id)
        .and_then(|element| element.name())
        .and_then(|name| name.content())
        .map(str::to_owned)
}

fn refused<T: std::fmt::Debug>(result: Result<T, AddError>) -> Refusal {
    match result {
        Err(AddError::Refused(refusal)) => refusal,
        other => panic!("not refused: {other:?}"),
    }
}

#[test]
fn a_module_is_added_beside_the_one_shown_empty_and_named_as_typed() {
    let mut document = sample("modular.sacm.xmi");
    let added = add_module(&mut document, Some("pkg_vehicle"), "  Steering ").expect("added");
    let package = document.get(added.element.as_str()).expect("made");
    assert_eq!(package.kind(), SacmKind::ArgumentPackage);
    // Beside the vehicle module: in the case package, after the braking one.
    let case = package.parent().expect("held");
    assert_eq!(case.id().as_str(), "case_vehicle");
    let packages: Vec<&str> = case
        .children()
        .filter(|child| child.kind() == SacmKind::ArgumentPackage)
        .map(|child| child.id().as_str())
        .collect();
    assert_eq!(
        packages,
        ["pkg_vehicle", "pkg_braking", added.element.as_str()]
    );
    // Its name without the space around it and without a language, as W34
    // and W51 write a package's.
    let name = package.name().expect("named");
    assert_eq!(name.content(), Some("Steering"));
    assert_eq!(name.lang(), None);
    assert_eq!(package.children().count(), 0, "empty");
    // Drawn as nothing; its module identifier is its name (MX5).
    let shown = view(&document, "en");
    let diagram = of_package(&document, &shown, &added.element).expect("a package");
    assert!(diagram.nodes.is_empty() && diagram.edges.is_empty());
    assert_eq!(
        module_identifier(&document, &added.element).as_deref(),
        Some("Steering")
    );
    // A Goal added from its empty canvas goes into it (W9).
    let goal = add_in(
        &mut document,
        &shown,
        Target::Canvas,
        ElementKind::Goal,
        Some(&added.element),
    )
    .expect("a top-level Goal");
    let holder = document
        .get(goal.element.as_str())
        .and_then(|goal| goal.parent())
        .map(|parent| parent.id().as_str().to_owned());
    assert_eq!(holder.as_deref(), Some(added.element.as_str()));
    reads_back(&document);
}

#[test]
fn with_none_shown_a_module_goes_beside_the_first_or_into_the_case() {
    // Beside the first argument package in document order.
    let mut document = sample("modular.sacm.xmi");
    let added = add_module(&mut document, None, "Steering").expect("added");
    let parent = document
        .get(added.element.as_str())
        .and_then(|package| package.parent())
        .map(|parent| parent.id().as_str().to_owned());
    assert_eq!(parent.as_deref(), Some("case_vehicle"));
    reads_back(&document);

    // With no argument package, into the case package at the top.
    let mut empty_case = sample("modular.sacm.xmi");
    for package in ["pkg_vehicle", "pkg_braking"] {
        edit::apply(
            &mut empty_case,
            edit::DeleteElement::new(package)
                .with_package_policy(edit::PackageDeletePolicy::DeleteRecursively),
        )
        .expect("setup");
    }
    let added = add_module(&mut empty_case, None, "Main").expect("added");
    let parent = empty_case
        .get(added.element.as_str())
        .and_then(|package| package.parent())
        .map(|parent| parent.id().as_str().to_owned());
    assert_eq!(parent.as_deref(), Some("case_vehicle"));
    reads_back(&empty_case);

    // In a document of nothing, at the top.
    let mut nothing = Document::new();
    let added = add_module(&mut nothing, None, "Main").expect("added");
    let package = nothing.get(added.element.as_str()).expect("made");
    assert!(package.parent().is_none());
    reads_back(&nothing);
}

#[test]
fn a_module_name_that_is_empty_or_another_modules_is_refused_and_changes_nothing() {
    let original = sample("modular.sacm.xmi");
    let mut document = original.clone();
    // Empty, or only space.
    for name in ["", "   "] {
        assert_eq!(
            refused(add_module(&mut document, Some("pkg_vehicle"), name)),
            Refusal::ModuleNameEmpty
        );
        assert_eq!(
            refused(rename_module(&mut document, "pkg_vehicle", name)),
            Refusal::ModuleNameEmpty
        );
    }
    // Another argument package's name, with space around it; another's id;
    // an interface's name (MX5 counts it as a module).
    for name in [
        " Braking ",
        "pkg_braking",
        "BrakingInterface",
        "api_braking",
    ] {
        assert_eq!(
            refused(add_module(&mut document, Some("pkg_vehicle"), name)),
            Refusal::ModuleNameTaken,
            "{name}"
        );
        assert_eq!(
            refused(rename_module(&mut document, "pkg_vehicle", name)),
            Refusal::ModuleNameTaken,
            "{name}"
        );
    }
    // Beside, or renaming, what is not an argument package.
    for not in ["case_vehicle", "G1", "api_braking", "nothing"] {
        assert_eq!(
            refused(add_module(&mut document, Some(not), "Steering")),
            Refusal::NotAModule,
            "{not}"
        );
        assert_eq!(
            refused(rename_module(&mut document, not, "Steering")),
            Refusal::NotAModule,
            "{not}"
        );
    }
    assert!(document == original, "a refusal changes nothing");
    // The codes, as the interface and an agent read them.
    assert_eq!(Refusal::ModuleNameEmpty.code(), "AF-EDIT-058");
    assert_eq!(Refusal::ModuleNameTaken.code(), "AF-EDIT-059");
    assert_eq!(Refusal::NotAModule.code(), "AF-EDIT-060");
}

#[test]
fn a_module_is_renamed_keeping_the_language_of_its_name() {
    let mut document = sample("modular.sacm.xmi");
    let set = rename_module(&mut document, "pkg_braking", " Brakes ").expect("renamed");
    assert!(matches!(set, TextSet::Changed(_)));
    assert_eq!(name_of(&document, "pkg_braking").as_deref(), Some("Brakes"));
    assert_eq!(
        module_identifier(&document, "pkg_braking").as_deref(),
        Some("Brakes")
    );
    // Named that already: nothing changes.
    let before = document.clone();
    assert!(matches!(
        rename_module(&mut document, "pkg_braking", "Brakes"),
        Ok(TextSet::Unchanged)
    ));
    assert!(document == before);
    // Its own name, or its own id, is not another module's.
    assert!(matches!(
        rename_module(&mut document, "pkg_braking", "pkg_braking"),
        Ok(TextSet::Changed(_))
    ));
    reads_back(&document);

    // A name with a language keeps it, as W16 keeps a node's.
    let mut document = sample("modular.sacm.xmi");
    let mut named = LangString::new("Vehicle");
    named = named.with_lang("en");
    edit::apply(
        &mut document,
        edit::SetName::new(sacm::model::ElementId::from("pkg_vehicle"), named),
    )
    .expect("setup");
    rename_module(&mut document, "pkg_vehicle", "Car").expect("renamed");
    let name = document
        .get("pkg_vehicle")
        .and_then(|package| package.name().cloned())
        .expect("named");
    assert_eq!(name.content(), Some("Car"));
    assert_eq!(name.lang(), Some("en"));
    reads_back(&document);
}

#[test]
fn an_empty_module_is_removed_and_the_file_is_as_before_it_was_added() {
    let original = sample("modular.sacm.xmi");
    let mut document = original.clone();
    let added = add_module(&mut document, Some("pkg_braking"), "Steering").expect("added");
    assert!(module_removal(&document, &added.element).is_ok());
    let removed = remove_module(&mut document, &added.element).expect("removed");
    assert!(
        removed
            .deleted_ids()
            .iter()
            .any(|id| id.as_str() == added.element)
    );
    assert!(document.get(added.element.as_str()).is_none());
    assert!(document == original, "as it was");
    reads_back(&document);

    // A module with only its own tagged value and description is empty:
    // they go with it.
    let mut document = original.clone();
    let added = add_module(&mut document, None, "Steering").expect("added");
    edit::apply(
        &mut document,
        CreateTaggedValue::new(
            sacm::model::ElementId::from(added.element.as_str()),
            LangString::new("owner"),
            LangString::new("chassis team"),
        ),
    )
    .expect("setup");
    remove_module(&mut document, &added.element).expect("removed with its tag");
    assert!(document == original);
}

#[test]
fn a_module_that_holds_anything_or_that_anything_refers_into_is_not_removed() {
    let mut document = sample("modular.sacm.xmi");
    // It holds elements.
    for full in ["pkg_vehicle", "pkg_braking"] {
        assert_eq!(
            module_removal(&document, full),
            Err(Refusal::ModuleNotEmpty)
        );
        let before = document.clone();
        assert_eq!(
            refused(remove_module(&mut document, full)),
            Refusal::ModuleNotEmpty
        );
        assert!(document == before);
    }
    // Something outside refers to it: an artifact reference of the vehicle
    // module, to the empty module (§11.3, §11.9).
    let added = add_module(&mut document, None, "Steering").expect("added");
    edit::batch(&mut document, |tx| -> Result<(), edit::BatchError> {
        let created = tx.apply(CreateArtifactReference::new(
            "pkg_vehicle",
            LangString::new("ModuleRef"),
        ))?;
        let reference = created.created_ids()[0].clone();
        tx.apply(AddReference::new(
            reference,
            ReferenceEnd::ReferencedArtifactElement,
            added.element.as_str(),
        ))?;
        Ok(())
    })
    .expect("setup");
    assert_eq!(
        module_removal(&document, &added.element),
        Err(Refusal::ModuleReferredTo)
    );
    let before = document.clone();
    assert_eq!(
        refused(remove_module(&mut document, &added.element)),
        Refusal::ModuleReferredTo
    );
    assert!(document == before);
    // Not an argument package: the case package, an interface, a node.
    for not in ["case_vehicle", "api_braking", "G1", "nothing"] {
        assert_eq!(
            module_removal(&document, not),
            Err(Refusal::NotAModule),
            "{not}"
        );
        assert_eq!(
            refused(remove_module(&mut document, not)),
            Refusal::NotAModule
        );
    }
    assert!(document == before);
    assert_eq!(Refusal::ModuleNotEmpty.code(), "AF-EDIT-061");
    assert_eq!(Refusal::ModuleReferredTo.code(), "AF-EDIT-062");
}

#[test]
fn a_module_name_with_a_character_a_file_cannot_hold_is_not_written() {
    let original = sample("modular.sacm.xmi");
    let mut document = original.clone();
    let bad = "Steer\u{0}ing";
    assert!(matches!(
        add_module(&mut document, None, bad),
        Err(AddError::Edit(_))
    ));
    assert!(matches!(
        rename_module(&mut document, "pkg_vehicle", bad),
        Err(AddError::Edit(_))
    ));
    assert!(document == original);
}

/// A case package holding the module `pkg_a` and the module `held`.
fn case_with(held: &str) -> Document {
    let input = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmlns:v="urn:vendor" xmi:id="case">
  <name content="Case" />
  <argumentPackage xmi:id="pkg_a"><name content="A" /></argumentPackage>
  {held}
</sacm:AssuranceCasePackage>
"#
    );
    xmi::read(input.as_bytes(), &ReadOptions::default())
        .unwrap_or_else(|error| panic!("setup: {error:?}"))
        .into_document()
}

#[test]
fn a_module_holding_a_link_to_another_file_or_content_not_read_is_not_empty() {
    // An element of another file is a proxy, not a child.
    let mut linked = case_with(
        r#"<argumentPackage xmi:id="pkg_p"><name content="P" /><argumentElement href="other.sacm.xmi#g" /></argumentPackage>"#,
    );
    assert_eq!(
        linked.get("pkg_p").map(|package| package.proxies().len()),
        Some(1),
        "setup: the link is read as a proxy"
    );
    assert_eq!(
        module_removal(&linked, "pkg_p"),
        Err(Refusal::ModuleNotEmpty)
    );
    let before = linked.clone();
    assert_eq!(
        refused(remove_module(&mut linked, "pkg_p")),
        Refusal::ModuleNotEmpty
    );
    assert_eq!(linked, before);
    // Content libSACM keeps without reading it would go unseen.
    let preserved = case_with(
        r#"<argumentPackage xmi:id="pkg_v" v:colour="red"><name content="V" /></argumentPackage>"#,
    );
    assert_eq!(
        module_removal(&preserved, "pkg_v"),
        Err(Refusal::ModuleNotEmpty)
    );
    // Beside them, an empty module is removed.
    assert_eq!(module_removal(&preserved, "pkg_a"), Ok(()));
}

#[test]
fn the_only_element_at_the_top_of_the_file_is_not_removed_and_the_file_still_writes() {
    let mut document = Document::new();
    let only = add_module(&mut document, None, "Only").expect("added");
    assert_eq!(
        module_removal(&document, &only.element),
        Err(Refusal::ModuleIsTheFile)
    );
    let before = document.clone();
    assert_eq!(
        refused(remove_module(&mut document, &only.element)),
        Refusal::ModuleIsTheFile
    );
    assert_eq!(document, before);
    assert_eq!(Refusal::ModuleIsTheFile.code(), "AF-EDIT-063");
    reads_back(&document);
    // With another at the top, either is removed, and the file still writes.
    let other = add_module(&mut document, None, "Other").expect("added");
    assert_eq!(module_removal(&document, &only.element), Ok(()));
    remove_module(&mut document, &other.element).expect("removed");
    reads_back(&document);
}

#[test]
fn a_new_module_is_given_no_id_another_module_has_as_its_name() {
    let mut document = Document::new();
    // Named as the id libSACM would give the next package.
    let first = add_module(&mut document, None, "argument_package_2").expect("added");
    assert_eq!(first.element, "argument_package_1");
    let second = add_module(&mut document, None, "Steering").expect("added");
    assert_ne!(second.element, "argument_package_2");
    assert_eq!(second.element, "argument_package_3");
    // MX5 still draws each by its name.
    assert_eq!(
        module_identifier(&document, &first.element).as_deref(),
        Some("argument_package_2")
    );
    assert_eq!(
        module_identifier(&document, &second.element).as_deref(),
        Some("Steering")
    );
    reads_back(&document);
    // The id generated is kept when no module has it as its name.
    let third = add_module(&mut document, None, "Brakes").expect("added");
    assert_eq!(third.element, "argument_package_4");
}
