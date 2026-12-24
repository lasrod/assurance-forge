//! Contract modules made (K2 of `docs/roadmap/modular-contracts.md`, CA2 to
//! CA4 and CA8; W71 to W74 of `docs/standards/sacm-gsn-mapping.md`): a
//! contract module made from the Case Explorer's command, relating two or
//! more modules through their interfaces; its away elements added in its
//! diagram, citing what the participants publish and joined as GSN v3
//! Table 1:4-2 allows in a contract module; renamed and removed as a module
//! is; and what it may not hold refused. Every refusal leaves the document
//! as it was, and every write reads back strictly with no diagnostic.

use af_gsn::ElementKind;
use af_gsn::commands::{
    self, AcpKind, AddError, Challenged, Line, Refusal, Target, TextSet, add_away,
    add_contract_module, away_choices, contract_participants, module_removal, remove,
    remove_module, rename_module,
};
use af_gsn::view::{self, NodeKind, View, of_package, view};
use af_gsn::wellformed;
use sacm::model::{AssertionDeclaration, Document, ElementKind as SacmKind};
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

/// Two modules, Vehicle and Braking, each with an interface publishing a
/// goal and its context; a module with no interface, Steering; and one with
/// two, Lights.
const CASE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="pkg_vehicle"><name content="Vehicle"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="VehicleSafe"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G2" assertionDeclaration="needsSupport"><name content="BrakingSafe"/>
      <taggedValue xmi:id="tv_G2"><key><value content="assuranceForge.gsn.supportedByContract"/></key><content><value content="true"/></content></taggedValue>
    </argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="VA1" assertionDeclaration="assumed"><name content="DriverAttentive"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G9"><name content="Private"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="inf_G1" source="G2 G9" target="G1"><name content=""/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="ctx_G2" source="VA1" target="G2"><name content=""/></argumentElement>
    <argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="api_vehicle" implements="pkg_vehicle"><name content="VehicleInterface"/>
      <argumentElement xmi:type="sacm:Claim" xmi:id="api_G1" isCitation="true" citedElement="G1" assertionDeclaration="asCited"><name content=""/></argumentElement>
      <argumentElement xmi:type="sacm:Claim" xmi:id="api_G2" isCitation="true" citedElement="G2" assertionDeclaration="asCited"><name content=""/></argumentElement>
      <argumentElement xmi:type="sacm:Claim" xmi:id="api_VA1" isCitation="true" citedElement="VA1" assertionDeclaration="asCited"><name content=""/></argumentElement>
    </argumentElement>
  </argumentPackage>
  <argumentPackage xmi:id="pkg_braking"><name content="Braking"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="BG1"><name content="BrakingSystemSafe"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="BSn1"><name content="BrakeTestReport"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="BC1"><name content="OperatingConditions"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="BJ1" assertionDeclaration="axiomatic"><name content="Margin"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="ev_BG1" source="BSn1" target="BG1"><name content=""/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="ctx_BG1" source="BC1 BJ1" target="BG1"><name content=""/></argumentElement>
    <argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="api_braking" implements="pkg_braking"><name content="BrakingInterface"/>
      <argumentElement xmi:type="sacm:Claim" xmi:id="api_BG1" isCitation="true" citedElement="BG1" assertionDeclaration="asCited"><name content=""/></argumentElement>
      <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="api_BSn1" isCitation="true" citedElement="BSn1"><name content=""/></argumentElement>
      <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="api_BC1" isCitation="true" citedElement="BC1"><name content=""/></argumentElement>
      <argumentElement xmi:type="sacm:Claim" xmi:id="api_BJ1" isCitation="true" citedElement="BJ1" assertionDeclaration="asCited"><name content=""/></argumentElement>
    </argumentElement>
  </argumentPackage>
  <argumentPackage xmi:id="pkg_steering"><name content="Steering"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="SG1"><name content="SteeringSafe"/></argumentElement>
  </argumentPackage>
  <argumentPackage xmi:id="pkg_lights"><name content="Lights"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="LG1"><name content="LightsSafe"/></argumentElement>
    <argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="api_lights_1" implements="pkg_lights"><name content="LightsA"/></argumentElement>
    <argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="api_lights_2" implements="pkg_lights"><name content="LightsB"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;

fn read_strictly(text: &str) -> Document {
    let output = xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    )
    .unwrap_or_else(|error| panic!("a strict read refused it: {error:?}"));
    assert!(
        output.diagnostics().is_empty(),
        "the strict read reported {:?}",
        output.diagnostics()
    );
    output.document().clone()
}

fn case() -> Document {
    read_strictly(CASE)
}

fn written(document: &Document) -> String {
    xmi::write(document, &WriteOptions::default()).expect("written")
}

/// Written, read back strictly with no diagnostic, and validated by
/// libSACM with no error: a binding of citations and relationships only
/// (§11.5's OCL, D-IFACE-CITE), whose participants are interfaces.
fn round_trip(document: &Document) -> Document {
    let read = read_strictly(&written(document));
    let errors: Vec<String> = sacm::validation::validate(&read)
        .iter()
        .filter(|diagnostic| diagnostic.severity() == sacm::diagnostic::Severity::Error)
        .map(|diagnostic| format!("{} {:?}", diagnostic.code(), diagnostic))
        .collect();
    assert!(errors.is_empty(), "libSACM reported {errors:?}");
    assert_eq!(written(&read), written(document), "read back as written");
    read
}

fn refused<T: std::fmt::Debug>(result: Result<T, AddError>) -> Refusal {
    match result {
        Err(AddError::Refused(refusal)) => refusal,
        other => panic!("not refused: {other:?}"),
    }
}

fn node<'v>(view: &'v View, id: &str) -> &'v view::Node {
    view.nodes
        .iter()
        .find(|node| node.id == id)
        .unwrap_or_else(|| panic!("{id} is drawn"))
}

/// The case with the contract module `k` made between Vehicle and Braking.
fn with_contract() -> (Document, String) {
    let mut document = case();
    let added = add_contract_module(
        &mut document,
        "BrakingContract",
        &["pkg_vehicle", "pkg_braking"],
    )
    .expect("made");
    (document, added.element)
}

/// Adds an away element and answers its id.
fn away(
    document: &mut Document,
    parent: &str,
    kind: ElementKind,
    cites: &str,
    as_context: bool,
) -> String {
    let whole = view(document, "en");
    add_away(document, &whole, parent, kind, cites, as_context)
        .unwrap_or_else(|error| panic!("{kind:?} citing {cites} under {parent}: {error:?}"))
        .element
}

/// The contract module of Figure 2:9-1's shape: the goal needing support
/// at the top, supported by the goal that gives it, each with its context.
fn built() -> (Document, String, [String; 4]) {
    let (mut document, k) = with_contract();
    let top = away(&mut document, &k, ElementKind::Goal, "G2", false);
    let below = away(&mut document, &top, ElementKind::Goal, "BG1", false);
    let assumption = away(&mut document, &top, ElementKind::Assumption, "VA1", true);
    let context = away(&mut document, &below, ElementKind::Context, "BC1", true);
    (document, k, [top, below, assumption, context])
}

/// Two modules, A and B, inside Outer, each with an interface publishing
/// its goal; and C, beside Outer, with an interface publishing nothing.
const NESTED: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="outer"><name content="Outer"/>
    <argumentElement xmi:type="sacm:ArgumentPackage" xmi:id="a"><name content="A"/>
      <argumentElement xmi:type="sacm:Claim" xmi:id="ga"><name content="ga"/></argumentElement>
      <argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="ia" implements="a"><name content="IA"/>
        <argumentElement xmi:type="sacm:Claim" xmi:id="ia_ga" isCitation="true" citedElement="ga" assertionDeclaration="asCited"><name content=""/></argumentElement>
      </argumentElement>
    </argumentElement>
    <argumentElement xmi:type="sacm:ArgumentPackage" xmi:id="b"><name content="B"/>
      <argumentElement xmi:type="sacm:Claim" xmi:id="gb"><name content="gb"/></argumentElement>
      <argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="ib" implements="b"><name content="IB"/>
        <argumentElement xmi:type="sacm:Claim" xmi:id="ib_gb" isCitation="true" citedElement="gb" assertionDeclaration="asCited"><name content=""/></argumentElement>
      </argumentElement>
    </argumentElement>
  </argumentPackage>
  <argumentPackage xmi:id="c"><name content="C"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="gc"><name content="gc"/></argumentElement>
    <argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="ic" implements="c"><name content="IC"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;

// ===== W71: made =====

#[test]
fn w71_a_contract_module_relates_the_interfaces_of_the_modules_named() {
    let (document, k) = with_contract();
    let binding = document.get(&k).expect("made");
    assert_eq!(binding.kind(), SacmKind::ArgumentPackageBinding);
    assert_eq!(
        binding.name().and_then(|name| name.content()),
        Some("BrakingContract")
    );
    // CA2: its participants are the two interfaces, in the order named.
    let participants: Vec<&str> = binding
        .participant_packages()
        .iter()
        .map(|id| id.as_str())
        .collect();
    assert_eq!(participants, ["api_vehicle", "api_braking"]);
    // CA3: beside them, in the case's package, after them; it holds
    // nothing.
    assert_eq!(
        binding.parent().map(|parent| parent.id().as_str()),
        Some("case")
    );
    assert_eq!(binding.children().count(), 0);
    // R30: a contract module the view draws, a diagram of its own, named
    // by its name (R28).
    assert!(view::is_contract_module(binding));
    let whole = view(&document, "en");
    assert!(of_package(&document, &whole, &k).is_some());
    assert_eq!(
        view::module_identifier(&document, &k).as_deref(),
        Some("BrakingContract")
    );
    // Written, it reads back strictly with no diagnostic.
    let read = round_trip(&document);
    assert!(read.get(&k).is_some_and(view::is_contract_module));
}

#[test]
fn w71_a_module_named_twice_takes_part_once_and_the_name_is_trimmed() {
    let mut document = case();
    let added = add_contract_module(
        &mut document,
        "  Contract  ",
        &["pkg_braking", "pkg_vehicle", "pkg_braking"],
    )
    .expect("made");
    let binding = document.get(&added.element).expect("made");
    let participants: Vec<&str> = binding
        .participant_packages()
        .iter()
        .map(|id| id.as_str())
        .collect();
    assert_eq!(participants, ["api_braking", "api_vehicle"]);
    assert_eq!(
        binding.name().and_then(|name| name.content()),
        Some("Contract")
    );
    round_trip(&document);
}

#[test]
fn w71_ca3_it_is_held_by_the_nearest_package_holding_every_participant() {
    // Two modules inside Outer: the contract module goes into Outer.
    let nested = NESTED;
    let mut document = read_strictly(nested);
    let inner = add_contract_module(&mut document, "Inner", &["a", "b"]).expect("made");
    assert_eq!(
        document
            .get(&inner.element)
            .and_then(|binding| binding.parent())
            .map(|parent| parent.id().as_str()),
        Some("outer")
    );
    // One inside Outer and one at the top: the case's package.
    let across = add_contract_module(&mut document, "Across", &["a", "c"]).expect("made");
    assert_eq!(
        document
            .get(&across.element)
            .and_then(|binding| binding.parent())
            .map(|parent| parent.id().as_str()),
        Some("case")
    );
    round_trip(&document);
    // Argument packages at the top of a file with no case package: at the
    // top of the file.
    let roots = r#"<?xml version="1.0" encoding="UTF-8"?>
<xmi:XMI xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001">
  <sacm:ArgumentPackage xmi:id="a"><name content="A"/>
    <argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="ia" implements="a"><name content="IA"/></argumentElement>
  </sacm:ArgumentPackage>
  <sacm:ArgumentPackage xmi:id="b"><name content="B"/>
    <argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="ib" implements="b"><name content="IB"/></argumentElement>
  </sacm:ArgumentPackage>
</xmi:XMI>"#;
    let mut document = read_strictly(roots);
    let top = add_contract_module(&mut document, "Top", &["a", "b"]).expect("made");
    assert!(
        document
            .get(&top.element)
            .is_some_and(|binding| binding.parent().is_none())
    );
    round_trip(&document);
}

#[test]
fn w71_a_module_reference_to_the_package_holding_a_contract_module_does_not_stand_for_its_goals() {
    // Inner is held in Outer (CA3). A module reference to Outer stands for
    // Outer's top goals, not for the top away goal of the contract module
    // inside it, which is a module of its own (R30): only a contract
    // reference naming Inner stands for that (V16, V27).
    let mut document = read_strictly(NESTED);
    let inner = add_contract_module(&mut document, "Inner", &["a", "b"])
        .expect("made")
        .element;
    let top = away(&mut document, &inner, ElementKind::Goal, "ga", false);
    away(&mut document, &top, ElementKind::Goal, "gb", false);
    let whole = view(&document, "en");
    assert_eq!(
        view::referenced_goals(&document, &whole, "outer"),
        ["ga", "gb"]
    );
    assert_eq!(
        view::referenced_goals(&document, &whole, &inner),
        [top.as_str()]
    );
}

#[test]
fn w71_refusals_leave_the_document_as_it_was() {
    let mut document = case();
    let original = written(&document);
    let mut check = |name: &str, modules: &[&str], expected: Refusal| {
        assert_eq!(
            refused(add_contract_module(&mut document, name, modules)),
            expected,
            "{name} {modules:?}"
        );
        assert_eq!(written(&document), original, "{name} {modules:?}");
    };
    // The name, as W57 refuses a module's (AF-EDIT-058, AF-EDIT-059).
    check(
        "  ",
        &["pkg_vehicle", "pkg_braking"],
        Refusal::ModuleNameEmpty,
    );
    check(
        "Vehicle",
        &["pkg_vehicle", "pkg_braking"],
        Refusal::ModuleNameTaken,
    );
    check(
        "api_braking",
        &["pkg_vehicle", "pkg_braking"],
        Refusal::ModuleNameTaken,
    );
    // CA8: a module with no interface (AF-EDIT-083), and one whose
    // interface cannot be told (AF-EDIT-071).
    check(
        "K",
        &["pkg_vehicle", "pkg_steering"],
        Refusal::ParticipantWithoutInterface,
    );
    check(
        "K",
        &["pkg_vehicle", "pkg_lights"],
        Refusal::SeveralInterfaces,
    );
    // What is no argument package (AF-EDIT-060): an interface, a node, the
    // case, nothing.
    for not in ["api_vehicle", "G1", "case", "nothing"] {
        check("K", &["pkg_vehicle", not], Refusal::NotAModule);
    }
    // CA2: two or more (AF-EDIT-084), a module named twice counting once.
    check("K", &["pkg_vehicle"], Refusal::TooFewParticipants);
    check(
        "K",
        &["pkg_vehicle", "pkg_vehicle"],
        Refusal::TooFewParticipants,
    );
    check("K", &[], Refusal::TooFewParticipants);
    // A contract module's name is not another's, nor a module's after it.
    let made =
        add_contract_module(&mut document, "K", &["pkg_vehicle", "pkg_braking"]).expect("made");
    let after = written(&document);
    assert_eq!(
        refused(add_contract_module(
            &mut document,
            "K",
            &["pkg_vehicle", "pkg_braking"]
        )),
        Refusal::ModuleNameTaken
    );
    assert_eq!(
        refused(commands::add_module(&mut document, None, "K")),
        Refusal::ModuleNameTaken
    );
    assert_eq!(
        refused(commands::add_module(&mut document, None, &made.element)),
        Refusal::ModuleNameTaken
    );
    // A new module is not put beside a contract module (W57).
    assert_eq!(
        refused(commands::add_module(
            &mut document,
            Some(&made.element),
            "M"
        )),
        Refusal::NotAModule
    );
    assert_eq!(written(&document), after);
    // The codes, as the interface and an agent read them.
    assert_eq!(Refusal::ParticipantWithoutInterface.code(), "AF-EDIT-083");
    assert_eq!(Refusal::TooFewParticipants.code(), "AF-EDIT-084");
}

#[test]
fn w71_the_dialog_lists_every_module_with_the_interface_it_takes_part_through() {
    let document = case();
    let listed: Vec<(String, String, Option<String>, Option<Refusal>)> =
        contract_participants(&document)
            .into_iter()
            .map(|participant| {
                (
                    participant.package,
                    participant.identifier,
                    participant.interface,
                    participant.refusal,
                )
            })
            .collect();
    assert_eq!(
        listed,
        [
            (
                "pkg_vehicle".to_owned(),
                "Vehicle".to_owned(),
                Some("api_vehicle".to_owned()),
                None
            ),
            (
                "pkg_braking".to_owned(),
                "Braking".to_owned(),
                Some("api_braking".to_owned()),
                None
            ),
            (
                "pkg_steering".to_owned(),
                "Steering".to_owned(),
                None,
                Some(Refusal::ParticipantWithoutInterface)
            ),
            (
                "pkg_lights".to_owned(),
                "Lights".to_owned(),
                None,
                Some(Refusal::SeveralInterfaces)
            ),
        ]
    );
}

// ===== W72: its away elements =====

#[test]
fn w72_away_elements_are_added_and_joined_as_table_1_4_2_allows() {
    let (document, k, [top, below, assumption, context]) = built();
    let whole = view(&document, "en");
    // Each is in the contract module, an away element of the kind cited.
    for (id, kind, cites) in [
        (&top, NodeKind::Goal, "G2"),
        (&below, NodeKind::Goal, "BG1"),
        (&assumption, NodeKind::Assumption, "VA1"),
        (&context, NodeKind::Context, "BC1"),
    ] {
        let drawn = node(&whole, id);
        assert_eq!(drawn.kind, kind, "{id}");
        assert_eq!(drawn.contract.as_deref(), Some(k.as_str()), "{id}");
        assert_eq!(
            drawn.away.as_ref().map(|away| away.cites.as_str()),
            Some(cites),
            "{id}"
        );
    }
    // CA6: through the participant interface that publishes it, as the
    // K1 fixture cites (R20).
    let cited = |id: &str| {
        document.get(id).and_then(|element| {
            element
                .cited_element()
                .map(|cited| cited.as_str().to_owned())
        })
    };
    assert_eq!(cited(&top).as_deref(), Some("api_G2"));
    assert_eq!(cited(&below).as_deref(), Some("api_BG1"));
    assert_eq!(cited(&assumption).as_deref(), Some("api_VA1"));
    assert_eq!(cited(&context).as_deref(), Some("api_BC1"));
    let element = document.get(&top).expect("added");
    assert_eq!(element.kind(), SacmKind::Claim);
    assert_eq!(
        element.assertion_declaration(),
        Some(AssertionDeclaration::AsCited)
    );
    assert_eq!(
        document.get(&context).map(|element| element.kind()),
        Some(SacmKind::ArtifactReference)
    );
    // Table 1:4-2, in a contract module: away_goal-to-away_goal (support),
    // away_goal-to-away_assumption and away_goal-to-away_context (context).
    let shown = of_package(&document, &whole, &k).expect("drawn");
    let lines: Vec<(view::EdgeKind, &str, &str)> = shown
        .edges
        .iter()
        .map(|edge| (edge.kind, edge.from.as_str(), edge.to.as_str()))
        .collect();
    for line in [
        (view::EdgeKind::SupportedBy, top.as_str(), below.as_str()),
        (
            view::EdgeKind::InContextOf,
            top.as_str(),
            assumption.as_str(),
        ),
        (
            view::EdgeKind::InContextOf,
            below.as_str(),
            context.as_str(),
        ),
    ] {
        assert!(lines.contains(&line), "{line:?} in {lines:?}");
    }
    // Everything it holds is a citation or a relationship (CA4), so no
    // check reports it: not AF-GSN-014's lines from away elements, nor
    // AF-GSN-021 to 024.
    for held in document.get(&k).expect("made").children() {
        assert!(
            held.is_citation()
                || held
                    .kind()
                    .is_a(sacm::model::AbstractClass::AssertedRelationship),
            "{:?} {}",
            held.kind(),
            held.id().as_str()
        );
    }
    let reported: Vec<String> = wellformed::check(&document, &whole)
        .iter()
        .filter(|finding| {
            finding
                .nodes
                .iter()
                .any(|id| [&top, &below, &assumption, &context].contains(&id))
        })
        .map(|finding| finding.rule.code().to_owned())
        .collect();
    assert!(reported.is_empty(), "{reported:?}");
    // Written, it reads back strictly with no diagnostic, as made.
    let read = round_trip(&document);
    let again = view(&read, "en");
    assert_eq!(
        node(&again, &below)
            .away
            .as_ref()
            .map(|away| away.cites.as_str()),
        Some("BG1")
    );
}

#[test]
fn w72_the_canvas_takes_an_away_goal_from_the_participants_only() {
    let (document, k) = with_contract();
    let whole = view(&document, "en");
    let choices = away_choices(&document, &whole, &k);
    // An away goal on the canvas, by support only: its top away goal.
    let goal = choices
        .kinds
        .iter()
        .find(|choice| choice.kind == ElementKind::Goal)
        .expect("listed");
    assert_eq!(goal.refusal, None);
    assert_eq!(goal.context_refusal, Some(Refusal::TopLevelGoalOnly));
    for choice in choices
        .kinds
        .iter()
        .filter(|choice| choice.kind != ElementKind::Goal)
    {
        assert_eq!(
            choice.refusal,
            Some(Refusal::TopLevelGoalOnly),
            "{:?}",
            choice.kind
        );
    }
    // The participants' modules, each with what its interface publishes:
    // not G9, which Vehicle keeps to itself, nor Steering or Lights.
    let modules: Vec<(&str, bool, Vec<&str>)> = choices
        .modules
        .iter()
        .map(|module| {
            (
                module.identifier.as_str(),
                module.interface,
                module.elements.iter().map(String::as_str).collect(),
            )
        })
        .collect();
    assert_eq!(
        modules,
        [
            ("Vehicle", true, vec!["G1", "G2", "VA1"]),
            ("Braking", true, vec!["BG1", "BSn1", "BC1", "BJ1"]),
        ]
    );
    // No module reference goes there (CA7).
    assert_eq!(
        choices.reference.refusal,
        Some(Refusal::ReferenceInContract)
    );
    assert_eq!(
        choices.reference.context_refusal,
        Some(Refusal::ReferenceInContract)
    );
}

/// A contract reference naming `contract` in support of `goal`, written as
/// R28 reads one, as a file may hold it: the editor adds none (W68).
fn contract_reference(document: &mut Document, goal: &str, contract: &str) {
    use sacm::edit::{CreateArtifactReference, CreateAssertedEvidence, SetReferences};
    use sacm::model::{ElementId, LangString, ReferenceEnd};
    sacm::edit::batch(document, |tx| -> Result<(), sacm::edit::BatchError> {
        let created = tx.apply(CreateArtifactReference::new(
            ElementId::from("pkg_vehicle"),
            LangString::default(),
        ))?;
        let reference = created.created_ids()[0].clone();
        tx.apply(SetReferences::new(
            reference.clone(),
            ReferenceEnd::ReferencedArtifactElement,
            [ElementId::from(contract)],
        ))?;
        tx.apply(CreateAssertedEvidence::new(
            ElementId::from("pkg_vehicle"),
            LangString::default(),
            [reference],
            ElementId::from(goal),
        ))?;
        Ok(())
    })
    .expect("written");
}

#[test]
fn w72_an_away_goal_repeating_what_a_contract_reference_supports_would_be_circular() {
    // G1 rests on a contract reference to K, which stands for K's top
    // goals (V16): an away goal there repeating G1, or anything above it,
    // would argue in a circle (AF-EDIT-018), on K's canvas or below.
    let (mut document, k) = with_contract();
    contract_reference(&mut document, "G1", &k);
    let whole = view(&document, "en");
    assert_eq!(
        refused(add_away(
            &mut document,
            &whole,
            &k,
            ElementKind::Goal,
            "G1",
            false
        )),
        Refusal::UnderItself
    );
    let top = away(&mut document, &k, ElementKind::Goal, "BG1", false);
    let before = written(&document);
    let whole = view(&document, "en");
    assert_eq!(
        refused(add_away(
            &mut document,
            &whole,
            &top,
            ElementKind::Goal,
            "G1",
            false
        )),
        Refusal::UnderItself
    );
    assert_eq!(written(&document), before, "a refusal changes nothing");
    // What the reference does not stand above is still cited.
    away(&mut document, &top, ElementKind::Goal, "G2", false);
}

#[test]
fn w72_refusals_leave_the_document_as_it_was() {
    let (mut document, k, [top, below, assumption, _]) = built();
    let before = written(&document);
    let mut check =
        |parent: &str, kind: ElementKind, cites: &str, as_context: bool, expected: Refusal| {
            let whole = view(&document, "en");
            assert_eq!(
                refused(add_away(
                    &mut document,
                    &whole,
                    parent,
                    kind,
                    cites,
                    as_context
                )),
                expected,
                "{kind:?} citing {cites} under {parent}"
            );
            assert_eq!(written(&document), before);
            // The menu refuses the same.
            let choice = away_choices(&document, &whole, parent)
                .kinds
                .into_iter()
                .find(|choice| choice.kind == kind)
                .expect("listed");
            let menu = if as_context {
                choice.context_refusal
            } else {
                choice.refusal
            };
            // What is cited is the dialog's: the menu refuses the place alone.
            if !matches!(
                expected,
                Refusal::NotAParticipant | Refusal::UnderItself | Refusal::AwayNotOfKind
            ) {
                assert_eq!(menu, Some(expected), "the menu, {kind:?} under {parent}");
            }
        };
    // The canvas takes only an away goal in support (AF-EDIT-006).
    check(
        &k,
        ElementKind::Context,
        "BC1",
        true,
        Refusal::TopLevelGoalOnly,
    );
    check(
        &k,
        ElementKind::Goal,
        "BG1",
        true,
        Refusal::TopLevelGoalOnly,
    );
    // Under an away goal: no away solution (Table 1:4-2 lists none from an
    // away goal), and no away goal as context (AF-EDIT-066).
    check(
        &top,
        ElementKind::Solution,
        "BSn1",
        false,
        Refusal::UnderAway,
    );
    check(&top, ElementKind::Goal, "BG1", true, Refusal::UnderAway);
    // Nothing under an away assumption or context (AF-EDIT-066).
    check(
        &assumption,
        ElementKind::Goal,
        "BG1",
        false,
        Refusal::UnderAway,
    );
    // CA6: only what a participant's interface publishes (AF-EDIT-085): not
    // what Vehicle keeps to itself, nor a module that takes no part.
    check(
        &below,
        ElementKind::Goal,
        "G9",
        false,
        Refusal::NotAParticipant,
    );
    check(
        &below,
        ElementKind::Goal,
        "SG1",
        false,
        Refusal::NotAParticipant,
    );
    check(
        &k,
        ElementKind::Goal,
        "LG1",
        false,
        Refusal::NotAParticipant,
    );
    // An element of another kind than chosen, or no element (AF-EDIT-065).
    check(
        &top,
        ElementKind::Goal,
        "VA1",
        false,
        Refusal::AwayNotOfKind,
    );
    check(
        &top,
        ElementKind::Goal,
        "nothing",
        false,
        Refusal::AwayNotOfKind,
    );
    // W60: not what it supports through the contract: the goal it cites,
    // or one that goal supports (AF-EDIT-018).
    check(&top, ElementKind::Goal, "G2", false, Refusal::UnderItself);
    check(&below, ElementKind::Goal, "G1", false, Refusal::UnderItself);
    assert_eq!(Refusal::NotAParticipant.code(), "AF-EDIT-085");
}

// ===== W73: renamed and removed =====

#[test]
fn w73_a_contract_module_is_renamed_and_removed_when_empty() {
    let (mut document, k, [top, below, assumption, context]) = built();
    // Renamed as a module is (W58), its name its contract identifier (R28).
    let renamed = rename_module(&mut document, &k, " Brakes ").expect("renamed");
    assert!(matches!(renamed, TextSet::Changed(_)));
    assert_eq!(
        view::module_identifier(&document, &k).as_deref(),
        Some("Brakes")
    );
    assert_eq!(
        refused(rename_module(&mut document, &k, "Braking")),
        Refusal::ModuleNameTaken
    );
    // Not while it holds anything (AF-EDIT-061).
    assert_eq!(module_removal(&document, &k), Err(Refusal::ModuleNotEmpty));
    let before = written(&document);
    assert_eq!(
        refused(remove_module(&mut document, &k)),
        Refusal::ModuleNotEmpty
    );
    assert_eq!(written(&document), before);
    // Its away elements are removed as any leaf is, the lowest first.
    for id in [&context, &assumption, &below, &top] {
        let whole = view(&document, "en");
        remove(&mut document, &whole, id).unwrap_or_else(|error| panic!("{id}: {error:?}"));
    }
    assert_eq!(document.get(&k).expect("kept").children().count(), 0);
    round_trip(&document);
    // Then it is removed, and nothing else changes.
    assert_eq!(module_removal(&document, &k), Ok(()));
    remove_module(&mut document, &k).expect("removed");
    assert!(document.get(&k).is_none());
    assert_eq!(written(&document), written(&case()));
}

#[test]
fn w73_a_contract_module_a_contract_reference_names_is_not_removed() {
    let (mut document, k) = with_contract();
    // A contract reference naming it, as R28 reads one.
    let mut text = written(&document);
    text = text.replacen(
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="G9">"#,
        &format!(
            r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="ref_k" referencedArtifactElement="{k}"><name content=""/></argumentElement><argumentElement xmi:type="sacm:Claim" xmi:id="G9">"#
        ),
        1,
    );
    document = read_strictly(&text);
    assert_eq!(
        module_removal(&document, &k),
        Err(Refusal::ModuleReferredTo)
    );
    let before = written(&document);
    assert_eq!(
        refused(remove_module(&mut document, &k)),
        Refusal::ModuleReferredTo
    );
    assert_eq!(written(&document), before);
}

// ===== W74: what it may not hold =====

#[test]
fn w74_what_a_contract_module_may_not_hold_is_refused_and_nothing_changes() {
    let (mut document, k, [top, below, _, context]) = built();
    let before = written(&document);
    let whole = view(&document, "en");
    // CA4: an element of its own (AF-EDIT-080): a Goal on its canvas or
    // under an away goal, and every kind the add menu lists there.
    assert_eq!(
        refused(commands::add_in(
            &mut document,
            &whole,
            Target::Canvas,
            ElementKind::Goal,
            Some(&k)
        )),
        Refusal::ContractOwnElement
    );
    for choice in commands::choices(&document, &whole, Target::Node(&top)) {
        assert_eq!(
            choice.refusal,
            Some(Refusal::ContractOwnElement),
            "{:?}",
            choice.kind
        );
    }
    assert_eq!(
        refused(commands::add(
            &mut document,
            &whole,
            Target::Node(&top),
            ElementKind::Strategy
        )),
        Refusal::ContractOwnElement
    );
    // A counter goal or counter evidence (AF-EDIT-080).
    for choice in commands::challenge_choices(&document, &whole, Challenged::Node(&below)) {
        assert_eq!(
            choice.refusal,
            Some(Refusal::ContractOwnElement),
            "{:?}",
            choice.kind
        );
    }
    assert_eq!(
        refused(commands::challenge(
            &mut document,
            &whole,
            Challenged::Node(&below),
            ElementKind::Goal
        )),
        Refusal::ContractOwnElement
    );
    // An ACP's Claim (AF-EDIT-080).
    let relationship = whole
        .edges
        .iter()
        .find(|edge| edge.from == top && edge.to == below)
        .map(|edge| edge.relationship.clone())
        .expect("the support line");
    let line = Line {
        relationship: &relationship,
        from: &top,
        to: &below,
    };
    let acps = commands::acp_choices(&document, &whole, line);
    assert!(
        acps.choices
            .iter()
            .all(|(_, refusal)| *refusal == Some(Refusal::ContractOwnElement))
    );
    assert_eq!(
        refused(commands::add_acp(
            &mut document,
            &whole,
            line,
            AcpKind::Description,
            ""
        )),
        Refusal::ContractOwnElement
    );
    // CA7: a module reference (AF-EDIT-081).
    assert_eq!(
        refused(commands::add_module_reference(
            &mut document,
            &whole,
            &top,
            "pkg_steering",
            false
        )),
        Refusal::ReferenceInContract
    );
    // CA7: the public decorator, and the contract mark (AF-EDIT-082).
    assert_eq!(
        commands::public_change(&document, &whole, &context, true),
        Err(Refusal::DecoratorInContract)
    );
    assert_eq!(
        refused(commands::set_public(&mut document, &whole, &context, true)),
        Refusal::DecoratorInContract
    );
    // An away goal's mark is the cited goal's (AF-EDIT-067, W62).
    assert_eq!(
        commands::supported_by_contract_change(&document, &whole, &top, true),
        Err(Refusal::AwayRepeats)
    );
    // What stays refused there (AF-EDIT-079): a move, and a connection of
    // an element that has its line.
    assert_eq!(
        commands::move_targets(&document, &whole, &context).err(),
        Some(Refusal::InContractModule)
    );
    assert_eq!(
        commands::connect_targets(&document, &whole, &context).err(),
        Some(Refusal::InContractModule)
    );
    assert_eq!(written(&document), before, "a refusal changes nothing");
    assert_eq!(Refusal::ContractOwnElement.code(), "AF-EDIT-080");
    assert_eq!(Refusal::ReferenceInContract.code(), "AF-EDIT-081");
    assert_eq!(Refusal::DecoratorInContract.code(), "AF-EDIT-082");
}

/// Removes the line from `from` to `to`.
fn unjoin(document: &mut Document, from: &str, to: &str) {
    let whole = view(document, "en");
    let relationship = whole
        .edges
        .iter()
        .find(|edge| edge.from == from && edge.to == to)
        .map(|edge| edge.relationship.clone())
        .unwrap_or_else(|| panic!("a line from {from} to {to}"));
    let line = Line {
        relationship: &relationship,
        from,
        to,
    };
    commands::remove_line(document, &whole, line).expect("the line removed");
}

/// The lines of the view: their kind, and what they join.
fn lines(document: &Document) -> Vec<(view::EdgeKind, String, String)> {
    let mut lines: Vec<_> = view(document, "en")
        .edges
        .iter()
        .map(|edge| (edge.kind, edge.from.clone(), edge.to.clone()))
        .collect();
    lines.sort_by(|a, b| (&a.1, &a.2).cmp(&(&b.1, &b.2)));
    lines
}

#[test]
fn w47_a_line_removed_in_a_contract_module_is_drawn_again() {
    // #1629: each line W72 makes there, removed (W51) and connected again,
    // is the relationship the add made, in the contract module.
    let (original, k, [top, below, assumption, context]) = built();
    for (parent, child, kind) in [
        (&top, &below, SacmKind::AssertedInference),
        (&top, &assumption, SacmKind::AssertedContext),
        (&below, &context, SacmKind::AssertedContext),
    ] {
        let mut document = original.clone();
        unjoin(&mut document, parent, child);
        assert_ne!(lines(&document), lines(&original), "setup");
        let whole = view(&document, "en");
        let targets = commands::connect_targets(&document, &whole, child).expect("connectable");
        let place = targets
            .nodes
            .iter()
            .find(|target| target.node == *parent)
            .expect("listed");
        assert_eq!(place.refusal, None);
        // One line each, so nothing is asked; and nothing is developed.
        assert_eq!(
            (place.support, place.context, place.develops),
            (
                kind == SacmKind::AssertedInference,
                kind == SacmKind::AssertedContext,
                false
            )
        );
        commands::connect_node(&mut document, &whole, child, parent).expect("connected");
        assert_eq!(lines(&document), lines(&original));
        let edge = view(&document, "en")
            .edges
            .iter()
            .find(|edge| edge.to == **child)
            .expect("the line")
            .relationship
            .clone();
        let relationship = document.get(&edge).expect("made");
        assert_eq!(relationship.kind(), kind);
        assert_eq!(
            relationship.parent().map(|parent| parent.id().as_str()),
            Some(k.as_str())
        );
        // MX3: the away goal above keeps its declaration.
        assert_eq!(
            document
                .get(parent)
                .and_then(|element| element.assertion_declaration()),
            Some(AssertionDeclaration::AsCited)
        );
        round_trip(&document);
    }
}

#[test]
fn w48_where_an_away_element_of_a_contract_module_is_not_connected() {
    let (mut document, k, [top, below, assumption, context]) = built();
    unjoin(&mut document, &top, &below);
    let whole = view(&document, "en");
    let before = written(&document);
    let targets = commands::connect_targets(&document, &whole, &below).expect("connectable");
    let refusal = |id: &str| {
        targets
            .nodes
            .iter()
            .find(|target| target.node == id)
            .unwrap_or_else(|| panic!("{id} is listed"))
            .refusal
    };
    assert_eq!(refusal(&top), None);
    // Itself and what is under it; what is under the goal it repeats; an
    // away element that is no goal; and an element of another module.
    assert_eq!(refusal(&below), Some(Refusal::UnderItself));
    assert_eq!(refusal(&context), Some(Refusal::UnderItself));
    assert_eq!(refusal("BC1"), Some(Refusal::UnderItself));
    assert_eq!(refusal(&assumption), Some(Refusal::UnderAway));
    assert_eq!(refusal("G1"), Some(Refusal::OtherPackage));
    // Every place is made or refused as it is answered, and a refusal
    // changes nothing.
    for target in &targets.nodes {
        let mut tried = document.clone();
        let made = commands::connect_node(&mut tried, &whole, &below, &target.node);
        match target.refusal {
            Some(refusal) => {
                assert_eq!(refused(made), refusal, "{}", target.node);
                assert_eq!(written(&tried), before, "{}", target.node);
            }
            None => assert!(made.is_ok(), "{}: {made:?}", target.node),
        }
    }
    // An away goal as context, which W72 does not add there.
    assert_eq!(
        refused(commands::connect_node_as(
            &mut document,
            &whole,
            &below,
            &top,
            Some(true)
        )),
        Refusal::UnderAway
    );
    // Joined again, it is given no second parent, and not from the
    // parent's side (W96).
    let other = away(&mut document, &k, ElementKind::Goal, "G1", false);
    let whole = view(&document, "en");
    commands::connect_node(&mut document, &whole, &below, &top).expect("connected");
    let whole = view(&document, "en");
    assert_eq!(
        refused(commands::connect_node(
            &mut document,
            &whole,
            &below,
            &other
        )),
        Refusal::InContractModule
    );
    assert_eq!(
        commands::connect_children(&document, &whole, &top).err(),
        Some(Refusal::UnderAway)
    );
}

#[test]
fn w48_a_contract_modules_own_and_unfit_elements_are_not_connected() {
    // A file's own goal, an away solution, and another contract module.
    let text = CASE.replace(
        "</sacm:AssuranceCasePackage>",
        r#"  <argumentPackage xmi:type="sacm:ArgumentPackageBinding" xmi:id="k1" participantPackage="api_vehicle api_braking"><name content="K1"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="own"><name content="own"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="k1_BG1" isCitation="true" citedElement="api_BG1" assertionDeclaration="asCited"><name content=""/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="k1_BSn1" isCitation="true" citedElement="api_BSn1"><name content=""/></argumentElement>
  </argumentPackage>
  <argumentPackage xmi:type="sacm:ArgumentPackageBinding" xmi:id="k2" participantPackage="api_vehicle api_braking"><name content="K2"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="k2_G2" isCitation="true" citedElement="api_G2" assertionDeclaration="asCited"><name content=""/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#,
    );
    let document = xmi::read(text.as_bytes(), &ReadOptions::default())
        .expect("read")
        .document()
        .clone();
    let whole = view(&document, "en");
    assert_eq!(
        commands::connect_targets(&document, &whole, "own").err(),
        Some(Refusal::InContractModule)
    );
    assert_eq!(
        commands::connect_targets(&document, &whole, "k1_BSn1").err(),
        Some(Refusal::UnderAway)
    );
    let targets = commands::connect_targets(&document, &whole, "k1_BG1").expect("connectable");
    let refusal = |id: &str| {
        targets
            .nodes
            .iter()
            .find(|target| target.node == id)
            .and_then(|target| target.refusal)
    };
    assert_eq!(refusal("own"), Some(Refusal::ContractOwnElement));
    assert_eq!(refusal("k2_G2"), Some(Refusal::OtherPackage));
}

/// A contract module whose file left it a goal of its own, marked public
/// and to be supported by contract: neither mark is set there, and each is
/// cleared, which the contract module may then hold (CA7).
#[test]
fn w74_a_files_marks_in_a_contract_module_are_cleared_not_set() {
    let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="a"><name content="A"/>
    <argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="ia" implements="a"><name content="IA"/></argumentElement>
  </argumentPackage>
  <argumentPackage xmi:id="b"><name content="B"/>
    <argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="ib" implements="b"><name content="IB"/></argumentElement>
  </argumentPackage>
  <argumentPackage xmi:type="sacm:ArgumentPackageBinding" xmi:id="k" participantPackage="ia ib"><name content="K"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="own" assertionDeclaration="needsSupport"><name content="own"/>
      <taggedValue xmi:id="tv_own"><key><value content="assuranceForge.gsn.supportedByContract"/></key><content><value content="true"/></content></taggedValue>
    </argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="plain"><name content="plain"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;
    let output = xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    )
    .expect("read");
    let mut document = output.document().clone();
    let whole = view(&document, "en");
    assert!(node(&whole, "own").supported_by_contract);
    let before = written(&document);
    // Not set on a goal of its own (AF-EDIT-082), nor anything added under
    // it (AF-EDIT-080).
    assert_eq!(
        commands::supported_by_contract_change(&document, &whole, "plain", true),
        Err(Refusal::DecoratorInContract)
    );
    assert_eq!(
        refused(commands::add(
            &mut document,
            &whole,
            Target::Node("plain"),
            ElementKind::Goal
        )),
        Refusal::ContractOwnElement
    );
    let whole_after = view(&document, "en");
    assert_eq!(
        refused(add_away(
            &mut document,
            &whole_after,
            "plain",
            ElementKind::Goal,
            "x",
            false
        )),
        Refusal::ContractOwnElement
    );
    assert_eq!(written(&document), before);
    // Cleared.
    commands::set_supported_by_contract(&mut document, &whole, "own", false).expect("cleared");
    assert!(!node(&view(&document, "en"), "own").supported_by_contract);
}

#[test]
fn w74_what_the_editor_does_not_edit_in_a_contract_module_is_af_edit_079() {
    // A file's own elements in a contract module, which CA4 lets it hold
    // and the view draws (CA5): their marks are not set or cleared, two
    // sharing an identifier are not renumbered, and a Strategy is not
    // folded (AF-EDIT-079).
    let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="a"><name content="A"/>
    <argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="ia" implements="a"><name content="IA"/></argumentElement>
  </argumentPackage>
  <argumentPackage xmi:id="b"><name content="B"/>
    <argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="ib" implements="b"><name content="IB"/></argumentElement>
  </argumentPackage>
  <argumentPackage xmi:type="sacm:ArgumentPackageBinding" xmi:id="k" participantPackage="ia ib"><name content="K"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="top"><name content="P1"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="below"><name content="P2"/></argumentElement>
    <argumentElement xmi:type="sacm:ArgumentReasoning" xmi:id="s"><name content="S1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="inf_k" source="below" target="top" reasoning="s"><name content=""/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="abs" isAbstract="true"><name content="A1"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="d1"><name content="D"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="d2"><name content="D"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;
    let output = xmi::read(text.as_bytes(), &ReadOptions::default()).expect("read");
    let document = output.document().clone();
    let whole = view(&document, "en");
    assert_eq!(node(&whole, "s").kind, NodeKind::Strategy, "setup");
    assert_eq!(
        commands::undeveloped_change(&document, &whole, "below", true),
        Err(Refusal::InContractModule)
    );
    assert_eq!(
        commands::uninstantiated_change(&document, &whole, "abs", false),
        Err(Refusal::InContractModule)
    );
    let edge = whole
        .edges
        .iter()
        .find(|edge| edge.to == "below")
        .expect("a line into below");
    let line = Line {
        relationship: &edge.relationship,
        from: &edge.from,
        to: &edge.to,
    };
    assert_eq!(
        commands::balls(&document, &whole, line).err(),
        Some(Refusal::InContractModule)
    );
    assert_eq!(
        commands::renumbering(&document, &whole, &["d1".to_owned(), "d2".to_owned()]),
        Err(Refusal::InContractModule)
    );
    assert_eq!(
        commands::strategy_fold(&document, &whole, "s").err(),
        Some(Refusal::InContractModule)
    );
}
