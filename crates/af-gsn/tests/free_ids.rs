//! The ids Assurance Forge chooses itself are free (#778): an interface made
//! for a public mark (W67), and the id a new module or contract module gets
//! when libSACM's generated one is another module's name (W57, W71). libSACM
//! checks an id the caller gives only against the ids in use, so each is
//! checked here against a file whose XMI metadata (an `xmi:Difference`'s
//! `container`, an `xmi:Add`'s `addition`, an `xmi:Replace`'s
//! `replacement`, at the top of the file or in an element), a dangling
//! reference or a part names the id that would be chosen. Another id is
//! chosen, what named that id still names nothing, and the file writes and
//! reads back with its meaning kept.

use af_gsn::commands::{AddError, add_contract_module, add_module, set_public};
use af_gsn::view::view;
use sacm::edit::EditError;
use sacm::model::{Document, ElementKind as SacmKind};
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

fn read(text: &str) -> Document {
    xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Tolerant),
    )
    .unwrap_or_else(|error| panic!("setup: the read refused it: {error:?}"))
    .document()
    .clone()
}

/// Written as held, preserved content and metadata that names nothing
/// included: the strict save refuses such a file, before the edit as after.
fn bytes(document: &Document) -> String {
    xmi::write(document, &WriteOptions::default().with_mode(Mode::Tolerant)).expect("written")
}

/// Why the strict save refuses `document`, if it does: the same after the
/// edit as before it, so metadata that named nothing still does, and a
/// file it refused is not made one it accepts.
fn strict_refusal(document: &Document) -> Option<xmi::WriteError> {
    xmi::write(document, &WriteOptions::default()).err()
}

/// Written and read back: the same document, the same bytes written again,
/// and `named` still naming no element.
fn reads_back(document: &Document, named: &str, why: &str) {
    let written = bytes(document);
    let read = read(&written);
    assert_eq!(&read, document, "{why}: reads back as written");
    assert_eq!(bytes(&read), written, "{why}: writes the same again");
    assert!(!read.contains(named), "{why}: {named} names no element");
}

/// What names `id`, and where it stands: at the top of the file (`xmi`),
/// in the body of an element (`body`), or as the `xmi:id` of a part
/// (`part`). The text written that must stay, and whether `id` stays out of
/// libSACM's ids in use (all but a part's).
struct Naming {
    why: &'static str,
    top: String,
    body: String,
    part: Option<String>,
    kept: String,
    in_use: bool,
}

fn namings(id: &str) -> Vec<Naming> {
    let top = |why: &'static str, element: &str, attribute: &str| Naming {
        why,
        top: format!(r#"<{element} {attribute}="{id}"/>"#),
        kept: format!(r#"<{element} {attribute}="{id}""#),
        body: String::new(),
        part: None,
        in_use: false,
    };
    vec![
        top(
            "an xmi:Difference's container",
            "xmi:Difference",
            "container",
        ),
        top("an xmi:Add's addition", "xmi:Add", "addition"),
        top("an xmi:Replace's replacement", "xmi:Replace", "replacement"),
        Naming {
            why: "metadata in an element",
            top: String::new(),
            body: format!(r#"<xmi:Extension><xmi:Add addition="{id}"/></xmi:Extension>"#),
            part: None,
            kept: format!(r#"addition="{id}""#),
            in_use: false,
        },
        Naming {
            why: "a dangling reference",
            top: String::new(),
            body: String::new(),
            part: Some(format!(
                r#"<argumentElement xmi:type="sacm:Claim" xmi:id="meta" metaClaim="{id}"><name content="meta"/></argumentElement>"#
            )),
            kept: format!(r#"metaClaim="{id}""#),
            in_use: false,
        },
        Naming {
            why: "a part's xmi:id",
            top: String::new(),
            body: String::new(),
            part: Some(format!(
                r#"<argumentElement xmi:type="sacm:Claim" xmi:id="named"><name xmi:id="{id}" content="named"/></argumentElement>"#
            )),
            kept: format!(r#"xmi:id="{id}""#),
            in_use: true,
        },
    ]
}

fn file(top: &str, packages: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<xmi:XMI xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmlns:sacm="http://www.omg.org/spec/SACM/20220301">{top}
<sacm:AssuranceCasePackage xmi:id="case"><name content="Case"/>{packages}
</sacm:AssuranceCasePackage></xmi:XMI>"#
    )
}

/// The checks after the edit: `chosen` was made, `reserved` still names no
/// element, what named it is written as before, and the file reads back.
fn kept(
    document: &Document,
    naming: &Naming,
    refused: Option<&xmi::WriteError>,
    reserved: &str,
    chosen: &str,
    kind: SacmKind,
) {
    let why = naming.why;
    assert_eq!(
        strict_refusal(document).as_ref(),
        refused,
        "{why}: the strict save as before"
    );
    assert_eq!(
        document.get(chosen).map(|element| element.kind()),
        Some(kind),
        "{why}: {chosen} made"
    );
    assert!(
        !document.contains(reserved),
        "{why}: {reserved} is no element"
    );
    assert_eq!(
        document.is_id_in_use(reserved),
        naming.in_use,
        "{why}: {reserved} in use as before"
    );
    let written = bytes(document);
    assert!(written.contains(&naming.kept), "{why}: {written}");
    reads_back(document, reserved, why);
}

#[test]
fn w67_the_interface_made_takes_no_id_metadata_or_a_reference_names() {
    for naming in namings("braking_interface") {
        let packages = format!(
            r#"
<argumentPackage xmi:id="vehicle"><name content="Vehicle"/><argumentElement xmi:type="sacm:Claim" xmi:id="g"><name content="g"/></argumentElement></argumentPackage>
<argumentPackage xmi:id="braking"><name content="Braking"/><argumentElement xmi:type="sacm:Claim" xmi:id="bg"><name content="bg"/>{}</argumentElement>{}</argumentPackage>"#,
            naming.body,
            naming.part.as_deref().unwrap_or_default(),
        );
        let mut document = read(&file(&naming.top, &packages));
        let refused = strict_refusal(&document);
        assert!(!document.contains("braking_interface"), "setup");
        let shown = view(&document, "en");
        set_public(&mut document, &shown, "bg", true)
            .unwrap_or_else(|error| panic!("{}: set: {error:?}", naming.why));
        kept(
            &document,
            &naming,
            refused.as_ref(),
            "braking_interface",
            "braking_interface_2",
            SacmKind::ArgumentPackageInterface,
        );
        assert!(
            view(&document, "en")
                .nodes
                .iter()
                .any(|node| node.id == "bg" && node.public),
            "{}: public",
            naming.why
        );
    }
}

#[test]
fn w67_each_reserved_id_is_passed_over_in_turn() {
    let packages = r#"
<argumentPackage xmi:id="braking"><name content="Braking"/><argumentElement xmi:type="sacm:Claim" xmi:id="bg"><name content="bg"/></argumentElement></argumentPackage>"#;
    let top = r#"<xmi:Add addition="braking_interface"/><xmi:Replace replacement="braking_interface_2"/>"#;
    let mut document = read(&file(top, packages));
    let refused = strict_refusal(&document);
    assert!(refused.is_some(), "setup: the metadata names nothing");
    let shown = view(&document, "en");
    set_public(&mut document, &shown, "bg", true).expect("set");
    assert!(document.contains("braking_interface_3"));
    assert!(!document.contains("braking_interface"));
    assert!(!document.contains("braking_interface_2"));
    assert_eq!(strict_refusal(&document), refused);
    reads_back(&document, "braking_interface_2", "two reserved");
}

#[test]
fn w57_a_new_module_takes_no_id_metadata_or_a_reference_names() {
    // A module named as libSACM's generated id, so that the next is chosen.
    for naming in namings("argument_package_2") {
        let packages = format!(
            r#"
<argumentPackage xmi:id="m"><name content="argument_package_1"/><argumentElement xmi:type="sacm:Claim" xmi:id="g"><name content="g"/>{}</argumentElement>{}</argumentPackage>"#,
            naming.body,
            naming.part.as_deref().unwrap_or_default(),
        );
        let mut document = read(&file(&naming.top, &packages));
        let refused = strict_refusal(&document);
        let added = add_module(&mut document, Some("m"), "Steering")
            .unwrap_or_else(|error| panic!("{}: add: {error:?}", naming.why));
        assert_eq!(added.element, "argument_package_3", "{}", naming.why);
        kept(
            &document,
            &naming,
            refused.as_ref(),
            "argument_package_2",
            "argument_package_3",
            SacmKind::ArgumentPackage,
        );
    }
}

#[test]
fn w71_a_new_contract_module_takes_no_id_metadata_or_a_reference_names() {
    // A module named as libSACM's generated id, so that the next is chosen.
    for naming in namings("argument_package_binding_2") {
        let packages = format!(
            r#"
<argumentPackage xmi:id="a"><name content="argument_package_binding_1"/><argumentElement xmi:type="sacm:Claim" xmi:id="ag"><name content="ag"/>{}</argumentElement>{}<argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="a_api" implements="a"><name content=""/></argumentElement></argumentPackage>
<argumentPackage xmi:id="b"><name content="B"/><argumentElement xmi:type="sacm:Claim" xmi:id="bg"><name content="bg"/></argumentElement><argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="b_api" implements="b"><name content=""/></argumentElement></argumentPackage>"#,
            naming.body,
            naming.part.as_deref().unwrap_or_default(),
        );
        let mut document = read(&file(&naming.top, &packages));
        let refused = strict_refusal(&document);
        let added = add_contract_module(&mut document, "Contract", &["a", "b"])
            .unwrap_or_else(|error| panic!("{}: add: {error:?}", naming.why));
        assert_eq!(
            added.element, "argument_package_binding_3",
            "{}",
            naming.why
        );
        kept(
            &document,
            &naming,
            refused.as_ref(),
            "argument_package_binding_2",
            "argument_package_binding_3",
            SacmKind::ArgumentPackageBinding,
        );
    }
}

#[test]
fn w67_the_interface_made_takes_no_id_a_contract_module_has_as_its_name() {
    // R28: a contract module named by another's id is drawn by its own id.
    let packages = r#"
<argumentPackage xmi:id="a"><name content="A"/><argumentElement xmi:type="sacm:Claim" xmi:id="ag"><name content="ag"/></argumentElement><argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="a_api" implements="a"><name content=""/></argumentElement></argumentPackage>
<argumentPackage xmi:id="b"><name content="B"/><argumentElement xmi:type="sacm:Claim" xmi:id="bg"><name content="bg"/></argumentElement><argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="b_api" implements="b"><name content=""/></argumentElement></argumentPackage>
<argumentPackage xmi:id="braking"><name content="Braking"/><argumentElement xmi:type="sacm:Claim" xmi:id="kg"><name content="kg"/></argumentElement></argumentPackage>
<argumentPackage xmi:type="sacm:ArgumentPackageBinding" xmi:id="contract" participantPackage="a_api b_api"><name content="braking_interface"/></argumentPackage>"#;
    let mut document = read(&file("", packages));
    let shown = view(&document, "en");
    set_public(&mut document, &shown, "kg", true).expect("set");
    assert!(!document.contains("braking_interface"));
    assert_eq!(
        document
            .get("braking_interface_2")
            .map(|element| element.kind()),
        Some(SacmKind::ArgumentPackageInterface)
    );
    reads_back(&document, "braking_interface", "a contract module's name");
}

#[test]
fn w57_more_ids_named_than_elements_are_all_passed_over() {
    // Twenty ids one xmi:Add names, in a file of three elements.
    let named: Vec<String> = (2..=21).map(|n| format!("argument_package_{n}")).collect();
    let top = format!(r#"<xmi:Add addition="{}"/>"#, named.join(" "));
    let packages = r#"
<argumentPackage xmi:id="m"><name content="argument_package_1"/><argumentElement xmi:type="sacm:Claim" xmi:id="g"><name content="g"/></argumentElement></argumentPackage>"#;
    let mut document = read(&file(&top, packages));
    let refused = strict_refusal(&document);
    let added = add_module(&mut document, Some("m"), "Steering").expect("added");
    assert_eq!(added.element, "argument_package_22");
    for id in &named {
        assert!(!document.contains(id.as_str()), "{id}");
    }
    assert_eq!(strict_refusal(&document), refused);
    reads_back(&document, "argument_package_21", "twenty named");
}

#[test]
fn mx16_clearing_the_last_mark_keeps_an_interface_metadata_names() {
    // The editor's interface, unnamed and holding only the citation, that
    // XMI metadata names: deleting it would leave the metadata naming
    // nothing, which libSACM refuses, so it stays and the mark is cleared.
    let packages = r#"
<argumentPackage xmi:id="vehicle"><name content="Vehicle"/><argumentElement xmi:type="sacm:Claim" xmi:id="g"><name content="g"/></argumentElement></argumentPackage>
<argumentPackage xmi:id="braking"><name content="Braking"/><argumentElement xmi:type="sacm:Claim" xmi:id="bg"><name content="bg"/></argumentElement><argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="braking_interface" implements="braking"><name content=""/><argumentElement xmi:type="sacm:Claim" xmi:id="api_bg" isCitation="true" citedElement="bg" assertionDeclaration="asCited"><name content=""/></argumentElement></argumentElement></argumentPackage>"#;
    let mut document = read(&file(
        r#"<xmi:Add addition="braking_interface"/>"#,
        packages,
    ));
    let shown = view(&document, "en");
    assert!(af_gsn::commands::public_widening(&document, &shown, "bg").is_empty());
    set_public(&mut document, &shown, "bg", false).expect("cleared");
    assert!(!document.contains("api_bg"));
    assert!(document.contains("braking_interface"), "kept");
    assert!(bytes(&document).contains(r#"<xmi:Add addition="braking_interface""#));
    reads_back(&document, "api_bg", "metadata names the interface");
}

#[test]
fn w67_no_interface_is_made_for_a_package_whose_id_is_no_ncname() {
    // libSACM refuses `<package>_interface` as no NCName: the mark is not
    // set and the document is unchanged, as before #778.
    let packages = r#"
<argumentPackage xmi:id="vehicle"><name content="Vehicle"/><argumentElement xmi:type="sacm:Claim" xmi:id="g"><name content="g"/></argumentElement></argumentPackage>
<argumentPackage xmi:id="3fa85f64"><name content="Braking"/><argumentElement xmi:type="sacm:Claim" xmi:id="bg"><name content="bg"/></argumentElement></argumentPackage>"#;
    let mut document = read(&file("", packages));
    let before = bytes(&document);
    let shown = view(&document, "en");
    let result = set_public(&mut document, &shown, "bg", true);
    assert!(
        matches!(&result, Err(AddError::Edit(error)) if matches!(error.error(), EditError::InvalidId { .. })),
        "{result:?}"
    );
    assert_eq!(bytes(&document), before, "unchanged");
}
