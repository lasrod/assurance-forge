//! A module holding modules (MX21 a of the modular plan, M10): an argument
//! package that holds argument packages is a module of modules, with no
//! argument view to open until it has an argument; a module is added inside
//! one; a node is not added to a package that holds modules (AF-EDIT-086),
//! nor a module to a package that holds an argument (AF-EDIT-087); a file
//! that mixes them is drawn as it is, with libSACM's SACM-PKG-001; and
//! everything that reads modules reads them nested. Each refusal leaves the
//! document as it was, and each change is written and read back strictly
//! with no diagnostic.

use af_gsn::ElementKind;
use af_gsn::commands::{
    AcpKind, AddError, Challenged, Line, Refusal, Target, TextSet, add, add_acp, add_away,
    add_away_linked, add_contract_module, add_in, add_module, add_module_inside,
    add_module_reference, away_choices, away_choices_linked, challenge, choices, connect_children,
    contract_participants, module_removal, move_challenge, public_plan, remove, remove_module,
    rename_module, set_public_in,
};
use af_gsn::view::{
    self, has_argument_view, holds_argument, holds_modules, module_identifier, of_package, view,
};
use af_gsn::wellformed;
use sacm::model::{Document, ElementKind as SacmKind};
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

const NESTED: &str = "nested-modules.sacm.xmi";
const MIXED: &str = "nested-modules-mixed.sacm.xmi";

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

/// libSACM's validation codes for `document`.
fn validated(document: &Document) -> Vec<String> {
    sacm::validation::validate(document)
        .iter()
        .map(|diagnostic| diagnostic.code().to_string())
        .collect()
}

fn refused<T: std::fmt::Debug>(result: Result<T, AddError>) -> Refusal {
    match result {
        Err(AddError::Refused(refusal)) => refusal,
        other => panic!("not refused: {other:?}"),
    }
}

fn package(document: &Document, id: &str) -> bool {
    document.get(id).is_some()
}

fn parent_of(document: &Document, id: &str) -> Option<String> {
    document
        .get(id)
        .and_then(|element| element.parent())
        .map(|parent| parent.id().as_str().to_owned())
}

fn node<'v>(shown: &'v view::View, id: &str) -> &'v view::Node {
    shown
        .nodes
        .iter()
        .find(|node| node.id == id)
        .unwrap_or_else(|| panic!("{id} is drawn"))
}

#[test]
fn the_fixture_reads_strictly_and_its_module_of_modules_has_no_argument_view() {
    let document = sample(NESTED);
    assert!(
        !validated(&document)
            .iter()
            .any(|code| code == "SACM-PKG-001")
    );
    let system = document.get("pkg_system").expect("the system module");
    assert!(holds_modules(system));
    assert!(!holds_argument(system), "an interface is no argument");
    assert!(!has_argument_view(system));
    for module in ["pkg_vehicle", "pkg_braking", "pkg_operations"] {
        let held = document.get(module).expect("a module");
        assert!(holds_argument(held) && !holds_modules(held), "{module}");
        assert!(has_argument_view(held), "{module}");
    }
    // Each module's diagram is its own nodes: the module of modules has none.
    let whole = view(&document, "en");
    let system_view = of_package(&document, &whole, "pkg_system").expect("a package");
    assert!(system_view.nodes.is_empty() && system_view.edges.is_empty());
    let vehicle = of_package(&document, &whole, "pkg_vehicle").expect("a package");
    let own: Vec<&str> = vehicle
        .nodes
        .iter()
        .filter(|node| node.elsewhere.is_none())
        .map(|node| node.id.as_str())
        .collect();
    assert_eq!(own, ["G1", "VG2"]);
    // No GSN problem, and it writes back as it was read.
    assert_eq!(wellformed::check(&document, &whole), Vec::new());
    reads_back(&document);
}

#[test]
fn away_elements_and_references_read_through_contained_modules() {
    let document = sample(NESTED);
    let whole = view(&document, "en");
    // An away goal citing the module beside it, inside the same module of
    // modules (R19): it names the braking module (MX5).
    let beside = node(&whole, "VG2").away.as_ref().expect("an away goal");
    assert_eq!(beside.cites, "BG1");
    assert_eq!(beside.module_name, "Braking");
    // An away goal citing through the system's interface, which promotes the
    // braking goal of a module it contains (§1:4.6.5): it repeats that goal
    // and names the interface it cites (MX9, §2:9.6.7).
    let promoted = node(&whole, "OG2").away.as_ref().expect("an away goal");
    assert_eq!(promoted.cites, "BG1");
    assert_eq!(promoted.module_name, "SystemInterface");
    assert!(node(&whole, "BG1").public, "published by both interfaces");
    // A module reference naming the module of modules (R27): drawn, its
    // identifier the module's, and it opens its architecture view (CA9,
    // K3).
    let reference = node(&whole, "ref_system")
        .reference
        .as_ref()
        .expect("a module reference");
    assert_eq!(reference.names, "pkg_system");
    assert_eq!(reference.identifier, "System");
    assert!(reference.opens);
    assert_eq!(
        module_identifier(&document, "pkg_system").as_deref(),
        Some("System")
    );
}

#[test]
fn v16_a_reference_to_a_module_of_modules_stands_for_what_its_own_interface_publishes() {
    // The system's interface promotes the braking goal alone (W107, GSN v3
    // §1:4.6.5). The vehicle goal is published by the interface of the
    // module inside, which is not the system's (V16: "the goals its
    // interface publishes").
    let document = sample(NESTED);
    let whole = view(&document, "en");
    assert!(node(&whole, "G1").public, "setup: published further in");
    let stands_for = |module: &str| view::referenced_goals(&document, &whole, module);
    assert_eq!(stands_for("pkg_system"), ["BG1"]);
    assert_eq!(stands_for("pkg_vehicle"), ["G1"]);
    assert_eq!(stands_for("pkg_braking"), ["BG1"]);
}

#[test]
fn a_module_is_added_inside_a_module_of_modules_and_reads_back() {
    let mut document = sample(NESTED);
    let added = add_module_inside(&mut document, "pkg_system", " Steering ").expect("added");
    assert_eq!(
        parent_of(&document, &added.element).as_deref(),
        Some("pkg_system")
    );
    let system = document.get("pkg_system").expect("the system module");
    let last = system
        .children()
        .filter(|child| child.kind() == SacmKind::ArgumentPackage)
        .last()
        .map(|child| child.id().as_str().to_owned());
    assert_eq!(last.as_deref(), Some(added.element.as_str()));
    assert_eq!(
        module_identifier(&document, &added.element).as_deref(),
        Some("Steering")
    );
    assert!(
        !validated(&document)
            .iter()
            .any(|code| code == "SACM-PKG-001")
    );
    reads_back(&document);
}

#[test]
fn an_empty_module_takes_a_module_inside_and_then_no_goal() {
    let mut document = sample(NESTED);
    let outer = add_module(&mut document, Some("pkg_operations"), "Platform")
        .expect("added")
        .element;
    assert!(has_argument_view(document.get(&outer).expect("made")));
    let inner = add_module_inside(&mut document, &outer, "Chassis")
        .expect("added inside")
        .element;
    let made = document.get(&outer).expect("made");
    assert!(holds_modules(made) && !has_argument_view(made));
    // Its canvas takes no goal (AF-EDIT-086), and the document is as it was.
    let before = document.clone();
    let shown = view(&document, "en");
    assert_eq!(
        refused(add_in(
            &mut document,
            &shown,
            Target::Canvas,
            ElementKind::Goal,
            Some(&outer),
        )),
        Refusal::HoldsModules
    );
    assert_eq!(document, before);
    // The module inside takes one (W9).
    let goal = add_in(
        &mut document,
        &shown,
        Target::Canvas,
        ElementKind::Goal,
        Some(&inner),
    )
    .expect("a goal inside");
    assert_eq!(
        parent_of(&document, &goal.element).as_deref(),
        Some(inner.as_str())
    );
    reads_back(&document);
}

#[test]
fn with_no_module_shown_a_goal_goes_into_the_first_module_that_holds_none() {
    // W9's first argument package in document order is the system module,
    // which holds modules: the vehicle module, the first that holds none,
    // takes the goal.
    let mut document = sample(NESTED);
    let shown = view(&document, "en");
    let goal = add(&mut document, &shown, Target::Canvas, ElementKind::Goal).expect("a goal");
    assert_eq!(
        parent_of(&document, &goal.element).as_deref(),
        Some("pkg_vehicle")
    );
    reads_back(&document);
}

#[test]
fn a_module_is_not_added_to_a_package_that_holds_an_argument() {
    // Inside a module with an argument (AF-EDIT-087).
    let mut document = sample(NESTED);
    let before = document.clone();
    assert_eq!(
        refused(add_module_inside(&mut document, "pkg_vehicle", "Front")),
        Refusal::HoldsArgument
    );
    // Inside what is no argument package: a node, an interface (AF-EDIT-060).
    for not in ["G1", "api_system", "case_nested_modules", "nothing"] {
        assert_eq!(
            refused(add_module_inside(&mut document, not, "Front")),
            Refusal::NotAModule,
            "{not}"
        );
    }
    // The name is checked as W57 checks it.
    assert_eq!(
        refused(add_module_inside(&mut document, "pkg_system", " ")),
        Refusal::ModuleNameEmpty
    );
    assert_eq!(
        refused(add_module_inside(&mut document, "pkg_system", "Braking")),
        Refusal::ModuleNameTaken
    );
    assert_eq!(document, before);
    // In a file that mixes them: inside the mixed package, and beside the
    // module it holds, which would go into it.
    let mut mixed = sample(MIXED);
    let before = mixed.clone();
    assert_eq!(
        refused(add_module_inside(&mut mixed, "pkg_system", "Steering")),
        Refusal::HoldsArgument
    );
    assert_eq!(
        refused(add_module(&mut mixed, Some("pkg_braking"), "Steering")),
        Refusal::HoldsArgument
    );
    assert_eq!(mixed, before);
}

#[test]
fn a_file_that_mixes_them_is_drawn_as_it_is_with_sacm_pkg_001() {
    let document = sample(MIXED);
    assert!(
        validated(&document)
            .iter()
            .any(|code| code == "SACM-PKG-001")
    );
    let system = document.get("pkg_system").expect("the system module");
    assert!(holds_modules(system) && holds_argument(system));
    assert!(has_argument_view(system), "its argument view opens");
    let whole = view(&document, "en");
    let own = |package: &str| -> Vec<String> {
        of_package(&document, &whole, package)
            .expect("a package")
            .nodes
            .iter()
            .filter(|node| node.elsewhere.is_none())
            .map(|node| node.id.clone())
            .collect()
    };
    assert_eq!(own("pkg_system"), ["SG1", "SG2"]);
    assert_eq!(own("pkg_braking"), ["BG1"]);
    reads_back(&document);
}

#[test]
fn no_node_is_added_to_a_package_that_holds_modules() {
    let mut document = sample(MIXED);
    let before = document.clone();
    let shown = view(&document, "en");
    // Every kind the add menu offers under its goal.
    for choice in choices(&document, &shown, Target::Node("SG1")) {
        assert_eq!(choice.refusal, Some(Refusal::HoldsModules), "{choice:?}");
    }
    assert_eq!(
        refused(add(
            &mut document,
            &shown,
            Target::Node("SG1"),
            ElementKind::Goal
        )),
        Refusal::HoldsModules
    );
    // Its canvas.
    assert_eq!(
        refused(add_in(
            &mut document,
            &shown,
            Target::Canvas,
            ElementKind::Goal,
            Some("pkg_system"),
        )),
        Refusal::HoldsModules
    );
    // An away goal, a module reference, a counter goal and an ACP's
    // description: each a node of the package.
    assert_eq!(
        refused(add_away(
            &mut document,
            &shown,
            "SG1",
            ElementKind::Goal,
            "BG1",
            false
        )),
        Refusal::HoldsModules
    );
    assert_eq!(
        refused(add_module_reference(
            &mut document,
            &shown,
            "SG1",
            "pkg_braking",
            false
        )),
        Refusal::HoldsModules
    );
    assert_eq!(
        refused(challenge(
            &mut document,
            &shown,
            Challenged::Node("SG2"),
            ElementKind::Goal
        )),
        Refusal::HoldsModules
    );
    let line = Line {
        relationship: "inf_system",
        from: "SG1",
        to: "SG2",
    };
    // A description, or a goal in this module (A9), is a node of it.
    for kind in [AcpKind::Description, AcpKind::LocalGoal] {
        assert_eq!(
            refused(add_acp(&mut document, &shown, line, kind, "Confidence")),
            Refusal::HoldsModules,
            "{kind:?}"
        );
    }
    assert_eq!(document, before);
    // Its own nodes are still changed and removed: the author moves the
    // argument out of the mix.
    let renamed = af_gsn::commands::set_text(
        &mut document,
        &shown,
        "SG2",
        af_gsn::commands::TextField::Name,
        "HazardsControlled",
        "en",
    )
    .expect("renamed");
    assert!(matches!(renamed, TextSet::Changed(_)));
    // A confidence argument goes beside the package, into the case: it is a
    // module beside a module.
    let mut document = before.clone();
    let acp = add_acp(&mut document, &shown, line, AcpKind::Argument, "Confidence")
        .expect("a confidence argument");
    let holder = parent_of(&document, &acp.element).expect("held");
    assert_eq!(
        parent_of(&document, &holder).as_deref(),
        Some("case_nested_mixed")
    );
}

#[test]
fn a_confidence_argument_beside_a_contained_module_goes_into_the_module_of_modules() {
    let mut document = sample(NESTED);
    let shown = view(&document, "en");
    let line = Line {
        relationship: "inf_vehicle",
        from: "G1",
        to: "VG2",
    };
    let acp = add_acp(&mut document, &shown, line, AcpKind::Argument, "Confidence")
        .expect("a confidence argument");
    let holder = parent_of(&document, &acp.element).expect("held");
    assert_eq!(parent_of(&document, &holder).as_deref(), Some("pkg_system"));
    assert!(
        !validated(&document)
            .iter()
            .any(|code| code == "SACM-PKG-001")
    );
    reads_back(&document);
}

#[test]
fn a_module_of_modules_is_renamed_and_removed_only_when_it_holds_nothing() {
    let mut document = sample(NESTED);
    let renamed = rename_module(&mut document, "pkg_system", "Platform").expect("renamed");
    assert!(matches!(renamed, TextSet::Changed(_)));
    assert_eq!(
        module_identifier(&document, "pkg_system").as_deref(),
        Some("Platform")
    );
    reads_back(&document);
    // While it holds anything, it stays (AF-EDIT-061).
    assert_eq!(
        module_removal(&document, "pkg_system"),
        Err(Refusal::ModuleNotEmpty)
    );
    // An empty module holding an empty module: the inner one goes first.
    let outer = add_module(&mut document, Some("pkg_operations"), "Outer")
        .expect("added")
        .element;
    let inner = add_module_inside(&mut document, &outer, "Inner")
        .expect("added")
        .element;
    let before = document.clone();
    assert_eq!(
        refused(remove_module(&mut document, &outer)),
        Refusal::ModuleNotEmpty
    );
    assert_eq!(document, before);
    remove_module(&mut document, &inner).expect("the inner one");
    assert!(!holds_modules(document.get(&outer).expect("kept")));
    remove_module(&mut document, &outer).expect("then the outer one");
    assert!(!package(&document, &outer));
    reads_back(&document);
}

#[test]
fn the_away_dialog_lists_contained_modules_each_by_itself() {
    let document = sample(NESTED);
    let shown = view(&document, "en");
    let offered = away_choices(&document, &shown, "OG1");
    let listed = |id: &str| {
        offered
            .modules
            .iter()
            .find(|module| module.package == id)
            .unwrap_or_else(|| panic!("{id} listed"))
    };
    // A contained module lists what its interface publishes, as M7 reads it.
    let braking = listed("pkg_braking");
    assert_eq!(braking.elements, ["BG1"]);
    assert!(braking.interface);
    // G1 is published by Vehicle's interface alone: the system's, which is
    // what Operations sees, does not promote it (#1755).
    let vehicle = listed("pkg_vehicle");
    assert!(vehicle.elements.is_empty() && vehicle.interface);
    // Promoted in the system (W107), it is offered, and Add Away takes it.
    let mut promoted = document.clone();
    set_public_in(&mut promoted, &shown, "G1", true, Some("pkg_system")).expect("promoted");
    let after = view(&promoted, "en");
    let choices = away_choices(&promoted, &after, "OG1");
    let vehicle = choices
        .modules
        .iter()
        .find(|module| module.package == "pkg_vehicle")
        .expect("listed");
    assert_eq!(vehicle.elements, ["G1"]);
    add_away(&mut promoted, &after, "OG1", ElementKind::Goal, "G1", false).expect("cited");
    assert!(withheld(&promoted).is_empty());
    reads_back(&promoted);
    // The module of modules holds no element of its own; it is listed, for a
    // module reference may name it (R27).
    let system = listed("pkg_system");
    assert!(system.elements.is_empty());
    assert!(system.holds_modules);
    assert!(system.reference.refusal.is_none());
    // From inside one of its modules it is one that holds the parent's, so
    // a module reference does not name it (AF-EDIT-076, §1:4.3.7).
    let inside = away_choices(&document, &shown, "G1");
    let system = inside
        .modules
        .iter()
        .find(|module| module.package == "pkg_system")
        .expect("listed");
    assert!(!system.reference.refusal.is_none());
    let mut document = document.clone();
    let before = document.clone();
    assert_eq!(
        refused(add_module_reference(
            &mut document,
            &shown,
            "G1",
            "pkg_system",
            false
        )),
        Refusal::ReferenceNotElsewhere
    );
    assert_eq!(document, before);
    // From outside, it is named, and the reference opens its architecture
    // view (K3).
    let added =
        add_module_reference(&mut document, &shown, "OG1", "pkg_system", true).expect("named");
    let after = view(&document, "en");
    let reference = node(&after, &added.element)
        .reference
        .as_ref()
        .expect("a reference");
    assert!(reference.opens);
    reads_back(&document);
}

#[test]
fn a_contract_module_between_contained_modules_is_held_by_the_module_of_modules() {
    let mut document = sample(NESTED);
    let participants = contract_participants(&document);
    for module in ["pkg_vehicle", "pkg_braking", "pkg_system"] {
        let participant = participants
            .iter()
            .find(|participant| participant.package == module)
            .unwrap_or_else(|| panic!("{module} listed"));
        assert_eq!(participant.refusal, None, "{module}");
    }
    let contract = add_contract_module(&mut document, "Brakes", &["pkg_vehicle", "pkg_braking"])
        .expect("made");
    assert_eq!(
        parent_of(&document, &contract.element).as_deref(),
        Some("pkg_system")
    );
    // A binding is no argument (D-PKG-HOMOG): the module of modules holds
    // none, and SACM 2.3 is kept.
    assert!(!holds_argument(document.get("pkg_system").expect("kept")));
    assert!(
        !validated(&document)
            .iter()
            .any(|code| code == "SACM-PKG-001")
    );
    reads_back(&document);
}

/// A file whose mixed package holds a counter goal of SG2 already: moving
/// that challenge onto SG1 changes only what it challenges, so W76 does not
/// refuse it, while a new one there is refused (AF-EDIT-086).
#[test]
fn a_challenge_in_a_mixed_package_is_moved_but_none_is_added() {
    let path = format!("{}/../../testdata/sacm/{MIXED}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).expect("setup: the mixed fixture");
    let counter = r#"<argumentElement xmi:type="sacm:Claim" xmi:id="CG1">
      <name content="HazardMissed" />
    </argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="CH1" source="CG1" target="SG2" isCounter="true">
      <name content="CH1" />
    </argumentElement>
    "#;
    let text = text.replacen(
        r#"<argumentElement xmi:type="sacm:ArgumentPackage" xmi:id="pkg_braking">"#,
        &format!(
            r#"{counter}<argumentElement xmi:type="sacm:ArgumentPackage" xmi:id="pkg_braking">"#
        ),
        1,
    );
    let read = strict(text.as_bytes());
    assert!(read.diagnostics().is_empty(), "{:?}", read.diagnostics());
    let original = read.document().clone();
    let shown = view(&original, "en");
    // A new challenge of SG1 is refused, and the document is as it was.
    let mut document = original.clone();
    assert_eq!(
        refused(challenge(
            &mut document,
            &shown,
            Challenged::Node("SG1"),
            ElementKind::Goal
        )),
        Refusal::HoldsModules
    );
    assert_eq!(document, original);
    // The one there is moved onto SG1.
    move_challenge(&mut document, &shown, "CG1", Challenged::Node("SG1"))
        .unwrap_or_else(|error| panic!("{error}"));
    let targets: Vec<String> = document
        .elements()
        .filter(|element| {
            element.is_counter()
                && element
                    .sources()
                    .iter()
                    .any(|source| source.as_str() == "CG1")
        })
        .filter_map(|element| element.target().map(|id| id.as_str().to_owned()))
        .collect();
    assert_eq!(targets, vec!["SG1".to_owned()]);
    reads_back(&document);
}

// ===== #1755: what only a module inside publishes =====

/// The fixture with `more` in the operations module, and the system's
/// module `Middle`, with no interface, around Vehicle when `middle`.
fn nested_with(more: &str, middle: bool) -> Document {
    let path = format!(
        "{}/../../testdata/sacm/{NESTED}",
        env!("CARGO_MANIFEST_DIR")
    );
    let mut text = std::fs::read_to_string(path).expect("setup: the sample");
    let mut replace = |from: &str, to: &str| {
        assert_eq!(text.matches(from).count(), 1, "setup: {from}");
        text = text.replace(from, to);
    };
    let operations = r#"<argumentPackage xmi:id="pkg_operations">
    <name content="Operations" />"#;
    replace(operations, &format!("{operations}{more}"));
    if middle {
        let vehicle = r#"<argumentElement xmi:type="sacm:ArgumentPackage" xmi:id="pkg_vehicle">"#;
        replace(
            vehicle,
            &format!(
                r#"<argumentElement xmi:type="sacm:ArgumentPackage" xmi:id="pkg_middle"><name content="Middle"/>{vehicle}"#
            ),
        );
        let braking = r#"<argumentElement xmi:type="sacm:ArgumentPackage" xmi:id="pkg_braking">"#;
        replace(braking, &format!("</argumentElement>{braking}"));
    }
    strict(text.as_bytes()).into_document()
}

fn citing(id: &str, cited: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="{id}" isCitation="true" citedElement="{cited}" assertionDeclaration="asCited"><name content=""/></argumentElement><argumentElement xmi:type="sacm:AssertedInference" xmi:id="i_{id}" source="{id}" target="OG1"><name content="i_{id}"/></argumentElement>"#
    )
}

/// The away elements AF-GSN-016 reports, each with the module it names.
fn withheld(document: &Document) -> Vec<(String, Option<String>)> {
    let whole = view(document, "en");
    wellformed::check(document, &whole)
        .into_iter()
        .filter(|finding| finding.rule == wellformed::Rule::AwayNotPublished)
        .map(|finding| {
            (
                finding.nodes[0].clone(),
                wellformed::unpublished_module(document, &whole, &finding),
            )
        })
        .collect()
}

#[test]
fn v16_a_module_with_no_interface_stands_for_nothing_only_a_module_in_it_publishes() {
    // Middle has no interface, and the system around it has one: what
    // Middle's reference stands for is what the system's publishes of it.
    // Vehicle's interface, inside it, is not Middle's.
    let mut document = nested_with("", true);
    let stands_for = |document: &Document, module: &str| -> Vec<String> {
        view::referenced_goals(document, &view(document, "en"), module)
            .into_iter()
            .map(str::to_owned)
            .collect()
    };
    assert_eq!(stands_for(&document, "pkg_vehicle"), ["G1"]);
    assert!(stands_for(&document, "pkg_middle").is_empty());
    // Promoted as far as the system, it is one of its goals.
    let whole = view(&document, "en");
    set_public_in(&mut document, &whole, "G1", true, Some("pkg_system")).expect("promoted");
    assert_eq!(stands_for(&document, "pkg_middle"), ["G1"]);
    assert_eq!(stands_for(&document, "pkg_system"), ["G1", "BG1"]);
}

#[test]
fn af_gsn_016_what_only_a_module_inside_publishes_is_not_cited_from_outside_the_outer_one() {
    // Vehicle's interface publishes G1 and the system's, around it, does
    // not promote it: from Operations only the system's is directly visible
    // (GSN v3 §2:9.6.7). BG1 is promoted. In Braking, inside the system,
    // Vehicle's own interface is what is seen.
    let mut document = nested_with(
        &[
            citing("out_G1", "G1"),
            citing("out_BG1", "BG1"),
            citing("through", "api_G1"),
        ]
        .concat(),
        false,
    );
    let whole = view(&document, "en");
    assert_eq!(
        withheld(&document),
        [("out_G1".to_owned(), Some("System".to_owned()))]
    );
    assert_eq!(wellformed::unpublished(&document, &whole), ["out_G1"]);
    // A file that cites it opens, is drawn and is written as it was: the
    // warning is all there is.
    reads_back(&document);
    let away = node(&whole, "out_G1");
    assert_eq!(away.kind, view::NodeKind::Goal);
    assert_eq!(away.away.as_ref().expect("away").cites, "G1");
    assert!(
        !whole
            .findings
            .iter()
            .any(|finding| finding.element == "out_G1" || finding.element == "i_out_G1")
            && !whole.unplaced.iter().any(|item| item.id == "out_G1")
    );
    // W60: nor is one offered or added there.
    let offered = |document: &Document, parent: &str| -> Vec<String> {
        away_choices(document, &view(document, "en"), parent)
            .modules
            .into_iter()
            .find(|module| module.package == "pkg_vehicle")
            .map(|module| module.elements)
            .unwrap_or_default()
    };
    assert!(offered(&document, "OG1").is_empty());
    assert_eq!(
        refused(add_away(
            &mut document,
            &whole,
            "OG1",
            ElementKind::Goal,
            "G1",
            false
        )),
        Refusal::AwayNotPublished
    );
    let children = connect_children(&document, &whole, "OG1").expect("takes children");
    let connected = children
        .nodes
        .iter()
        .find(|target| target.node == "G1")
        .expect("listed");
    assert_eq!(connected.refusal, Some(Refusal::AwayNotPublished));
    // Promoted, it is cited there.
    set_public_in(&mut document, &whole, "G1", true, Some("pkg_system")).expect("promoted");
    assert!(withheld(&document).is_empty());
    assert_eq!(offered(&document, "OG1"), ["G1"]);
}

#[test]
fn mx16_a_promotion_names_what_the_outer_modules_first_interface_narrows() {
    // Without the system's interface, Operations cites what Vehicle's
    // publishes. Promoting BG1 gives the system one, which does not publish
    // G1: the away goal citing it is named, as AF-GSN-016 then reports it.
    let mut document = nested_with(&citing("out_G1", "G1"), false);
    let whole = view(&document, "en");
    remove(&mut document, &whole, "OG2").expect("removed");
    let whole = view(&document, "en");
    set_public_in(&mut document, &whole, "BG1", false, Some("pkg_system")).expect("cleared");
    sacm::edit::apply(&mut document, sacm::edit::DeleteElement::new("api_system"))
        .expect("setup: the interface taken out");
    assert!(withheld(&document).is_empty(), "setup");
    let whole = view(&document, "en");
    let plan = public_plan(&document, &whole, "BG1", true, Some("pkg_system"))
        .expect("allowed")
        .expect("a change");
    let narrowings = plan.narrowings(&document, &whole);
    assert_eq!(narrowings.len(), 1);
    assert_eq!(narrowings[0].package, "pkg_system");
    assert_eq!(narrowings[0].affected, ["out_G1"]);
    set_public_in(&mut document, &whole, "BG1", true, Some("pkg_system")).expect("promoted");
    assert_eq!(withheld(&document).len(), 1);
}

#[test]
fn w107_ending_a_promotion_names_what_then_cites_what_is_not_public() {
    // R4: `out_BG1`, in a module outside the system, cites BG1 itself,
    // which the system's interface promotes. Once it no longer does, or
    // Braking publishes it no longer, AF-GSN-016 reports it.
    for module in ["pkg_system", "pkg_braking"] {
        // OG2, which cites through the system's interface, would refuse it.
        let mut document = nested_with(&citing("out_BG1", "BG1"), false);
        let whole = view(&document, "en");
        remove(&mut document, &whole, "OG2").expect("removed");
        let whole = view(&document, "en");
        let mut said = public_plan(&document, &whole, "BG1", false, Some(module))
            .expect("allowed")
            .expect("a change")
            .unpublishes(&document, &whole);
        assert!(said.contains(&"out_BG1".to_owned()), "{module}: {said:?}");
        let before = withheld(&document);
        set_public_in(&mut document, &whole, "BG1", false, Some(module)).expect("cleared");
        let mut new: Vec<String> = withheld(&document)
            .into_iter()
            .filter(|each| !before.contains(each))
            .map(|(node, _)| node)
            .collect();
        new.sort();
        said.sort();
        assert_eq!(said, new, "{module}");
    }
}

#[test]
fn af_gsn_016_a_linked_files_outer_module_says_what_is_cited_of_it() {
    // SF4: another file is outside every module of the linked one, so the
    // system's interface says what is cited, not Vehicle's inside it.
    let linked_file = sample(NESTED);
    let linked_view = view(&linked_file, "en");
    let mut linked = view::Linked::default();
    linked.read(NESTED, &linked_file, &linked_view);
    let away = |id: &str| {
        format!(
            r#"<argumentElement xmi:type="sacm:Claim" xmi:id="away_{id}" isCitation="true" assertionDeclaration="asCited"><name content=""/><citedElement href="{NESTED}#{id}"/></argumentElement>"#
        )
    };
    let document = strict(
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case"><argumentPackage xmi:id="p"><name content="P"/><argumentElement xmi:type="sacm:Claim" xmi:id="g"/>{}{}{}</argumentPackage></sacm:AssuranceCasePackage>"#,
            away("G1"),
            away("BG1"),
            away("api_G1"),
        )
        .as_bytes(),
    )
    .into_document();
    let drawn = view::view_linked(&document, "en", &linked);
    let found: Vec<_> = wellformed::check(&document, &drawn)
        .into_iter()
        .filter(|finding| finding.rule == wellformed::Rule::AwayNotPublished)
        .collect();
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].nodes, ["away_G1"]);
    assert_eq!(
        wellformed::unpublished_module(&document, &drawn, &found[0]).as_deref(),
        Some("System")
    );
    // Nor is it offered to cite (AF-EDIT-073).
    let offered = away_choices_linked(&document, &drawn, &linked, "g");
    let vehicle = offered
        .modules
        .iter()
        .find(|module| module.package == format!("{NESTED}#pkg_vehicle"))
        .expect("listed");
    assert!(vehicle.elements.is_empty());
}

#[test]
fn w72_a_contract_cites_the_participant_chosen_when_two_publish_the_same_goal() {
    // BG1 is published by Braking's interface and, promoted, by the
    // system's (W107). A contract of the two cites the one chosen (#1771).
    let mut document = sample(NESTED);
    let contract = add_contract_module(&mut document, "Brakes", &["pkg_system", "pkg_braking"])
        .expect("made")
        .element;
    let shown = view(&document, "en");
    let offered = away_choices(&document, &shown, &contract).modules;
    for module in ["pkg_system", "pkg_braking"] {
        assert!(
            offered
                .iter()
                .any(|each| each.package == module && each.elements.contains(&"BG1".to_owned())),
            "{module}: {offered:?}"
        );
    }
    let cited = |module: Option<&str>| {
        let mut made = document.clone();
        let added = add_away_linked(
            &mut made,
            &shown,
            &view::Linked::default(),
            &contract,
            ElementKind::Goal,
            "BG1",
            false,
            module,
        )?;
        reads_back(&made);
        let citation = made
            .get(&added.element)
            .and_then(|away| away.cited_element());
        Ok::<_, AddError>(citation.expect("cites").as_str().to_owned())
    };
    assert_eq!(cited(Some("pkg_system")).expect("added"), "api_system_BG1");
    assert_eq!(cited(Some("pkg_braking")).expect("added"), "api_BG1");
    // None named: the first that publishes it, as before.
    assert_eq!(cited(None).expect("added"), "api_system_BG1");
    // One that takes no part does not publish it there.
    assert_eq!(
        refused(cited(Some("pkg_vehicle"))),
        Refusal::NotAParticipant
    );
    // Outside a contract module the element itself is cited, whatever is named.
    let mut made = document.clone();
    let added = add_away_linked(
        &mut made,
        &shown,
        &view::Linked::default(),
        "OG1",
        ElementKind::Goal,
        "BG1",
        false,
        Some("pkg_vehicle"),
    )
    .expect("promoted");
    let away = made.get(&added.element).expect("held");
    assert_eq!(away.cited_element().expect("cites").as_str(), "BG1");
}
