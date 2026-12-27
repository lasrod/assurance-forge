//! The public decorator (R26 and W67 of `docs/standards/sacm-gsn-mapping.md`;
//! M7 of `docs/roadmap/modular-extension.md`, MX16, MX6 c): an element is
//! public when an `ArgumentPackageInterface` of its module cites it; set by
//! citing it in the module's one interface, made when it has none, cleared
//! by removing those citations, and taken with the element when it is
//! removed. With an interface, only what it publishes is cited (W60, W66
//! narrowed; AF-EDIT-073), and an away element citing anything else is
//! AF-GSN-016. Each write reads back strictly with no diagnostic; each
//! refusal leaves the document as it was, to the byte.

use af_gsn::ElementKind;
use af_gsn::commands::{
    AddError, Narrowing, Refusal, TextSet, add_away, add_contract_module, away_choices,
    is_public_in, public_change, public_citers, public_citers_in, public_modules, public_narrowing,
    public_plan, public_widening, removal, remove, set_all_public, set_public, set_public_in,
};
use af_gsn::view::{Code, View, module_identifier, referenced_goals, view};
use af_gsn::wellformed::{self, Finding, Rule};
use sacm::model::{AssertionDeclaration, Document, ElementKind as SacmKind};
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

fn bytes(document: &Document) -> String {
    xmi::write(document, &WriteOptions::default()).expect("written")
}

/// Written and read back strictly: no diagnostic, the same document, and
/// the same bytes written again.
fn reads_back(document: &Document) {
    let written = bytes(document);
    let read = strict(written.as_bytes());
    assert!(read.diagnostics().is_empty(), "{:?}", read.diagnostics());
    assert_eq!(read.document(), document, "reads back as written");
    assert_eq!(bytes(read.document()), written);
}

fn public(view: &View) -> Vec<&str> {
    view.nodes
        .iter()
        .filter(|node| node.public)
        .map(|node| node.id.as_str())
        .collect()
}

fn is_public(document: &Document, id: &str) -> bool {
    view(document, "en")
        .nodes
        .iter()
        .any(|node| node.id == id && node.public)
}

/// The fixture: Braking's interface publishes BG1 and BA1; Steering has
/// none.
fn fixture() -> Document {
    sample("modular-public.sacm.xmi")
}

/// `set_public` refused with `refusal`, the document unchanged to the byte.
fn refused(document: &mut Document, id: &str, to: bool, refusal: Refusal) {
    let before = bytes(document);
    let shown = view(document, "en");
    assert_eq!(
        public_change(document, &shown, id, to),
        Err(refusal),
        "{id}"
    );
    assert!(
        matches!(set_public(document, &shown, id, to), Err(AddError::Refused(got)) if got == refusal),
        "{id}"
    );
    assert_eq!(bytes(document), before, "{id}: unchanged");
}

/// A file of its own: `vehicle` and `braking` are the bodies of two
/// argument packages, and `more` follows them.
fn case(vehicle: &str, braking: &str, more: &str) -> Document {
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case"><name content="Case"/>
<argumentPackage xmi:id="vehicle"><name content="Vehicle"/>{vehicle}</argumentPackage>
<argumentPackage xmi:id="braking"><name content="Braking"/>{braking}</argumentPackage>{more}
</sacm:AssuranceCasePackage>"#
    );
    strict(text.as_bytes()).document().clone()
}

fn claim(id: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="{id}"><name content="{id}"/></argumentElement>"#
    )
}

fn citation(id: &str, cited: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="{id}" isCitation="true" citedElement="{cited}" assertionDeclaration="asCited"><name content=""/></argumentElement>"#
    )
}

fn interface(id: &str, implements: &str, body: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="{id}" implements="{implements}"><name content="{id}"/>{body}</argumentElement>"#
    )
}

// ===== R26: read =====

#[test]
fn r26_what_an_interface_cites_is_public_and_nothing_else() {
    let document = fixture();
    let shown = view(&document, "en");
    // BG1 and BA1, which Braking's interface cites, and the away assumption
    // Vehicle's interface lists as a dependency (§1:4.6.3 item 6); not BG2,
    // BSn1 or BC1, which no interface cites, nor Steering's, which has no
    // interface, nor the other away elements.
    let mut listed = public(&shown);
    listed.sort_unstable();
    assert_eq!(listed, ["BA1", "BG1", "away_through"]);
    // The interface's own citations are not drawn: they are no nodes.
    assert!(!shown.nodes.iter().any(|node| node.id.starts_with("api_")));
}

#[test]
fn r26_a_citation_through_a_contained_module_s_interface_publishes_its_element() {
    // §1:4.6.5: a containing module's interface promotes an element of a
    // contained one by citing that one's interface citation.
    let inner = format!(
        r#"<argumentElement xmi:type="sacm:ArgumentPackage" xmi:id="inner"><name content="Inner"/>{}{}</argumentElement>"#,
        claim("deep"),
        interface("api_inner", "inner", &citation("api_deep", "deep"))
    );
    let document = case(
        &claim("g"),
        &format!(
            "{}{inner}{}",
            claim("bg"),
            interface("api_braking", "braking", &citation("promoted", "api_deep"))
        ),
        "",
    );
    assert_eq!(public(&view(&document, "en")), ["deep"]);
}

#[test]
fn r26_an_interface_that_implements_no_module_holding_the_element_publishes_nothing() {
    // R20: every interface a citation reads through implements a package
    // holding what it cites. Vehicle's interface citing Braking's goal does not.
    let document = case(
        &format!(
            "{}{}",
            claim("g"),
            interface("api_vehicle", "vehicle", &citation("stray", "bg"))
        ),
        &claim("bg"),
        "",
    );
    assert_eq!(public(&view(&document, "en")), Vec::<&str>::new());
}

fn unplaced(view: &View) -> Vec<(&str, Code)> {
    view.unplaced
        .iter()
        .map(|item| (item.id.as_str(), item.code))
        .collect()
}

#[test]
fn r15_an_interface_and_a_citation_publishing_a_node_raise_no_code() {
    // #1327: drawn as the public decorator (R26), not "a kind the diagram
    // does not draw" (AF-VIEW-006).
    let document = case(
        &claim("g"),
        &format!(
            "{}{}",
            claim("bg"),
            interface("api_braking", "braking", &citation("api_bg", "bg"))
        ),
        "",
    );
    let shown = view(&document, "en");
    assert_eq!(public(&shown), ["bg"]);
    assert_eq!(unplaced(&shown), []);
    // Every interface of the architecture sample publishes what it cites.
    let architecture = view(&sample("architecture.sacm.xmi"), "en");
    assert!(
        !architecture
            .unplaced
            .iter()
            .any(|item| item.code == Code::KindNotDrawn),
        "{:?}",
        unplaced(&architecture)
    );
}

#[test]
fn r15_a_citation_in_an_interface_that_publishes_nothing_keeps_its_code() {
    // It names nothing; and it cites another module's goal, which the
    // interface does not implement (R20). Not the interface, and not the
    // citation that publishes bg.
    let document = case(
        &format!(
            "{}{}",
            claim("g"),
            interface(
                "api_vehicle",
                "vehicle",
                &format!(
                    "{}{}{}",
                    citation("names_nothing", "nowhere"),
                    citation("stray", "bg"),
                    citation("api_g", "g")
                )
            )
        ),
        &claim("bg"),
        "",
    );
    let shown = view(&document, "en");
    assert_eq!(public(&shown), ["g"]);
    assert_eq!(
        unplaced(&shown),
        [
            ("names_nothing", Code::KindNotDrawn),
            ("stray", Code::KindNotDrawn)
        ]
    );
}

#[test]
fn r15_an_interface_that_publishes_no_node_keeps_its_code() {
    // #1327: drawn as no decorator, it is still something the diagram does
    // not draw: one with no citation, and one whose only citation publishes
    // nothing.
    let document = case(
        &format!("{}{}", claim("g"), interface("api_vehicle", "vehicle", "")),
        &format!(
            "{}{}",
            claim("bg"),
            interface("api_braking", "braking", &citation("stray", "g"))
        ),
        "",
    );
    let shown = view(&document, "en");
    assert_eq!(public(&shown), Vec::<&str>::new());
    assert_eq!(
        unplaced(&shown),
        [
            ("api_vehicle", Code::KindNotDrawn),
            ("api_braking", Code::KindNotDrawn),
            ("stray", Code::KindNotDrawn)
        ]
    );
}

// ===== W67: set =====

#[test]
fn w67_setting_it_cites_the_element_in_its_module_s_interface() {
    let mut document = fixture();
    let shown = view(&document, "en");
    assert_eq!(public_change(&document, &shown, "BG2", true), Ok(true));
    let set = set_public(&mut document, &shown, "BG2", true).expect("set");
    assert!(matches!(set, TextSet::Changed(_)));
    // One Claim more in Braking's interface, citing BG2, declared asCited
    // (§11.5); no interface more.
    let made: Vec<_> = document
        .elements()
        .filter(|element| {
            element.parent().map(|parent| parent.id().as_str()) == Some("api_braking")
                && element.cited_element().map(|cited| cited.as_str()) == Some("BG2")
        })
        .collect();
    assert_eq!(made.len(), 1);
    assert_eq!(made[0].kind(), SacmKind::Claim);
    assert!(made[0].is_citation());
    assert_eq!(
        made[0].assertion_declaration(),
        Some(AssertionDeclaration::AsCited)
    );
    assert_eq!(
        document
            .elements()
            .filter(|element| element.kind() == SacmKind::ArgumentPackageInterface)
            .count(),
        2,
        "Braking's and Vehicle's, as before"
    );
    assert!(is_public(&document, "BG2") && is_public(&document, "BG1"));
    reads_back(&document);
}

#[test]
fn w67_setting_it_on_evidence_cites_it_with_an_artifact_reference_and_no_declaration() {
    let mut document = fixture();
    let shown = view(&document, "en");
    set_public(&mut document, &shown, "BSn1", true).expect("set");
    let made = document
        .elements()
        .find(|element| {
            element.parent().map(|parent| parent.id().as_str()) == Some("api_braking")
                && element.cited_element().map(|cited| cited.as_str()) == Some("BSn1")
        })
        .expect("a citation of BSn1");
    assert_eq!(made.kind(), SacmKind::ArtifactReference);
    assert_eq!(made.assertion_declaration(), None);
    assert!(is_public(&document, "BSn1"));
    reads_back(&document);
}

#[test]
fn w67_setting_it_in_a_module_without_an_interface_makes_one_that_names_no_module() {
    let mut document = fixture();
    let before = module_identifier(&document, "pkg_steering");
    let shown = view(&document, "en");
    set_public(&mut document, &shown, "SSn1", true).expect("set");
    let made = document
        .get("pkg_steering_interface")
        .expect("an interface of Steering");
    assert_eq!(made.kind(), SacmKind::ArgumentPackageInterface);
    assert_eq!(
        made.parent().map(|parent| parent.id().as_str()),
        Some("pkg_steering")
    );
    assert_eq!(
        made.implements().map(|id| id.as_str()),
        Some("pkg_steering")
    );
    // No name of its own: no module takes another's name, and MX5 draws
    // every module as before.
    assert_eq!(module_identifier(&document, "pkg_steering"), before);
    assert_eq!(
        module_identifier(&document, "pkg_braking").as_deref(),
        Some("Braking")
    );
    assert!(is_public(&document, "SSn1"));
    reads_back(&document);
    // A second element of the module goes into the interface made: no
    // other is made.
    let shown = view(&document, "en");
    set_public(&mut document, &shown, "SG1", true).expect("set");
    assert_eq!(
        document
            .elements()
            .filter(|element| element.kind() == SacmKind::ArgumentPackageInterface)
            .count(),
        3,
        "Braking's, Vehicle's and the one made"
    );
    assert!(is_public(&document, "SG1"));
    reads_back(&document);
}

#[test]
fn w67_the_interface_made_takes_an_id_nothing_has_and_no_module_is_named() {
    // A module named `vehicle_interface`, and an element with that id: the
    // interface made is `vehicle_interface_3`.
    let more = r#"<argumentPackage xmi:id="vehicle_interface_2"><name content="Other"/></argumentPackage><argumentPackage xmi:id="third"><name content="vehicle_interface"/></argumentPackage>"#;
    let mut document = case(&claim("g"), &claim("bg"), more);
    let shown = view(&document, "en");
    set_public(&mut document, &shown, "g", true).expect("set");
    assert!(document.contains("vehicle_interface_3"));
    reads_back(&document);
}

#[test]
fn w67_setting_what_is_set_changes_nothing() {
    let mut document = fixture();
    let before = bytes(&document);
    let shown = view(&document, "en");
    assert_eq!(public_change(&document, &shown, "BG1", true), Ok(false));
    assert!(matches!(
        set_public(&mut document, &shown, "BG1", true),
        Ok(TextSet::Unchanged)
    ));
    assert_eq!(public_change(&document, &shown, "BG2", false), Ok(false));
    assert!(matches!(
        set_public(&mut document, &shown, "BG2", false),
        Ok(TextSet::Unchanged)
    ));
    assert_eq!(bytes(&document), before);
}

#[test]
fn w67_what_no_away_element_may_repeat_is_not_made_public() {
    let vehicle = [
        claim("g"),
        r#"<argumentElement xmi:type="sacm:ArgumentReasoning" xmi:id="s"><name content="s"/></argumentElement>"#.to_owned(),
        r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="i" source="g2" target="g" reasoning="s"><name content="i"/></argumentElement>"#.to_owned(),
        claim("g2"),
        citation("away", "bg"),
        r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="i2" source="away" target="g2"><name content="i2"/></argumentElement>"#.to_owned(),
    ]
    .concat();
    let mut document = case(&vehicle, &claim("bg"), "");
    // A Strategy, and an away element (a citation of it would be a signpost).
    refused(&mut document, "s", true, Refusal::NotPublishable);
    refused(&mut document, "away", true, Refusal::NotPublishable);
    refused(&mut document, "nothing", true, Refusal::NotANode);
}

#[test]
fn w67_a_module_with_several_interfaces_is_refused() {
    let mut document = case(
        &claim("g"),
        &format!(
            "{}{}{}",
            claim("bg"),
            interface("one", "braking", ""),
            interface("two", "braking", "")
        ),
        "",
    );
    refused(&mut document, "bg", true, Refusal::SeveralInterfaces);
}

#[test]
fn w67_a_neutral_node_is_refused() {
    // A Claim declared assumed in an inference's premises is neither a goal
    // nor an assumption GSN knows: drawn neutral, as R4 reads it.
    let mut document = case(
        &format!(
            "{}{}{}",
            claim("g"),
            r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="odd"><name content="odd"/></argumentElement>"#,
            r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="i" source="odd" target="g"><name content="i"/></argumentElement>"#,
        ),
        &claim("bg"),
        "",
    );
    let shown = view(&document, "en");
    let odd = shown
        .nodes
        .iter()
        .find(|node| node.id == "odd")
        .expect("setup");
    assert_eq!(odd.kind, af_gsn::view::NodeKind::Neutral, "setup");
    refused(&mut document, "odd", true, Refusal::KindUnknown);
}

#[test]
fn w67_a_neutral_node_an_interface_publishes_is_made_private() {
    // Clearing needs no kind: the publication is removed as any other.
    let vehicle = [
        claim("g"),
        r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="odd"><name content="odd"/></argumentElement>"#.to_owned(),
        r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="i" source="odd" target="g"><name content="i"/></argumentElement>"#.to_owned(),
        interface(
            "api_vehicle",
            "vehicle",
            r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="api_odd" isCitation="true" citedElement="odd"><name content=""/></argumentElement>"#,
        ),
    ]
    .concat();
    let mut document = case(&vehicle, &claim("bg"), "");
    let shown = view(&document, "en");
    let odd = shown
        .nodes
        .iter()
        .find(|node| node.id == "odd")
        .expect("setup");
    assert!(
        odd.kind == af_gsn::view::NodeKind::Neutral && odd.public,
        "setup"
    );
    set_public(&mut document, &shown, "odd", false).expect("cleared");
    assert!(!document.contains("api_odd") && !is_public(&document, "odd"));
    reads_back(&document);
}

#[test]
fn mx6_a_module_held_in_one_with_an_interface_offers_only_what_that_publishes() {
    // §1:4.6.5: Braking's interface says what of Braking, and of the module
    // it holds, is cited. Inner has none of its own.
    let inner = format!(
        r#"<argumentElement xmi:type="sacm:ArgumentPackage" xmi:id="inner"><name content="Inner"/>{}</argumentElement>"#,
        claim("deep")
    );
    let braking = format!(
        "{}{inner}{}",
        claim("bg"),
        interface("api_braking", "braking", &citation("api_bg", "bg"))
    );
    let vehicle = [
        claim("g"),
        citation("away", "deep"),
        r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="i" source="away" target="g"><name content="i"/></argumentElement>"#.to_owned(),
    ]
    .concat();
    let document = case(&vehicle, &braking, "");
    let shown = view(&document, "en");
    let inner = away_choices(&document, &shown, "g")
        .modules
        .into_iter()
        .find(|module| module.package == "inner")
        .expect("Inner listed");
    assert!(inner.interface && inner.elements.is_empty(), "{inner:?}");
    // The away element citing it is warned of, naming the module whose
    // interface does not publish it.
    let found: Vec<Finding> = wellformed::check(&document, &shown)
        .into_iter()
        .filter(|finding| finding.rule == Rule::AwayNotPublished)
        .collect();
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(
        wellformed::unpublished_module(&document, &shown, &found[0]).as_deref(),
        Some("Braking")
    );
}

// ===== W67: clear =====

#[test]
fn w67_clearing_it_removes_the_interface_s_citation_and_keeps_the_interface() {
    let mut document = fixture();
    let shown = view(&document, "en");
    assert_eq!(public_change(&document, &shown, "BG1", false), Ok(true));
    set_public(&mut document, &shown, "BG1", false).expect("cleared");
    assert!(!document.contains("api_BG1"));
    assert!(document.contains("api_braking"), "the interface stays");
    assert!(!is_public(&document, "BG1"));
    reads_back(&document);
    // The away element that cites BG1 directly is drawn as before, and now
    // cites what the module does not publish (AF-GSN-016).
    let shown = view(&document, "en");
    let found: Vec<Vec<String>> = wellformed::check(&document, &shown)
        .into_iter()
        .filter(|finding| finding.rule == Rule::AwayNotPublished)
        .map(|finding| finding.nodes)
        .collect();
    assert!(
        found.contains(&vec!["away_published".to_owned()]),
        "{found:?}"
    );
}

#[test]
fn w67_clearing_it_is_refused_while_an_away_element_cites_it_through_the_interface() {
    let mut document = fixture();
    let shown = view(&document, "en");
    assert_eq!(public_citers(&document, &shown, "BA1"), ["away_through"]);
    // An away element citing the element itself does not refuse it.
    assert_eq!(
        public_citers(&document, &shown, "BG1"),
        Vec::<String>::new()
    );
    refused(&mut document, "BA1", false, Refusal::PublicCitedByAway);
}

#[test]
fn w67_clearing_it_removes_a_promotion_too_and_a_citer_of_the_promotion_refuses_it() {
    let inner = format!(
        r#"<argumentElement xmi:type="sacm:ArgumentPackage" xmi:id="inner"><name content="Inner"/>{}{}</argumentElement>"#,
        claim("deep"),
        interface("api_inner", "inner", &citation("api_deep", "deep"))
    );
    let braking = format!(
        "{}{inner}{}",
        claim("bg"),
        interface("api_braking", "braking", &citation("promoted", "api_deep"))
    );
    let mut document = case(&claim("g"), &braking, "");
    let shown = view(&document, "en");
    set_public(&mut document, &shown, "deep", false).expect("cleared");
    assert!(!document.contains("api_deep") && !document.contains("promoted"));
    reads_back(&document);
    // Vehicle citing the promotion: refused, naming it.
    let vehicle = format!(
        "{}{}{}",
        claim("g"),
        citation("away", "promoted"),
        r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="i" source="away" target="g"><name content="i"/></argumentElement>"#
    );
    let mut document = case(&vehicle, &braking, "");
    let shown = view(&document, "en");
    assert_eq!(public_citers(&document, &shown, "deep"), ["away"]);
    refused(&mut document, "deep", false, Refusal::PublicCitedByAway);
}

#[test]
fn w67_clearing_it_is_refused_when_something_else_names_the_citation() {
    // A relationship in the interface with the citation as its source: the
    // diagram does not draw it, so it would change unseen.
    let braking = format!(
        "{}{}{}",
        claim("bg"),
        claim("bg2"),
        interface(
            "api_braking",
            "braking",
            &format!(
                "{}{}",
                citation("api_bg", "bg"),
                r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="bound" source="api_bg" target="bg2"><name content="bound"/></argumentElement>"#
            )
        )
    );
    let mut document = case(&claim("g"), &braking, "");
    refused(&mut document, "bg", false, Refusal::Entangled);
}

#[test]
fn w67_clearing_it_is_refused_when_one_of_its_citations_names_another_by_metaclaim() {
    // Two citations in Braking's interface publish bg, and one is the
    // metaClaim of the other: only a promotion's citedElement is part of
    // what goes, so clearing and removing are refused, in either direction,
    // rather than deleting one the other still names.
    for (first, second) in [("api_a", "api_b"), ("api_b", "api_a")] {
        let with_meta = citation(first, "bg").replace(
            r#"assertionDeclaration="asCited""#,
            &format!(r#"assertionDeclaration="asCited" metaClaim="{second}""#),
        );
        let braking = format!(
            "{}{}",
            claim("bg"),
            interface(
                "api_braking",
                "braking",
                &format!("{with_meta}{}", citation(second, "bg"))
            )
        );
        let mut document = case(&claim("g"), &braking, "");
        assert!(is_public(&document, "bg"), "setup");
        refused(&mut document, "bg", false, Refusal::Entangled);
        let shown = view(&document, "en");
        assert_eq!(
            removal(&document, &shown, "bg").err(),
            Some(Refusal::Entangled),
            "{first}"
        );
    }
}

#[test]
fn w67_clearing_it_keeps_a_citation_in_an_interface_that_does_not_publish_it() {
    // Vehicle's interface cites bg too, but bg is not Vehicle's (R26): that
    // citation publishes nothing, so clearing bg leaves it, and removing
    // bg does not take it as a publication.
    let vehicle = format!(
        "{}{}",
        claim("g"),
        interface("api_vehicle", "vehicle", &citation("api_vehicle_bg", "bg"))
    );
    let braking = format!(
        "{}{}",
        claim("bg"),
        interface("api_braking", "braking", &citation("api_bg", "bg"))
    );
    let mut document = case(&vehicle, &braking, "");
    let shown = view(&document, "en");
    // Removing bg would leave Vehicle's citation citing nothing: refused,
    // as anything else that names it refuses (W19).
    assert_eq!(
        removal(&document, &shown, "bg").err(),
        Some(Refusal::Entangled)
    );
    set_public(&mut document, &shown, "bg", false).expect("cleared");
    assert!(!document.contains("api_bg"));
    assert!(
        document.contains("api_vehicle_bg"),
        "not Braking's to clear"
    );
    reads_back(&document);
}

// ===== MX16: warn, and switch back (decided 6 December 2026) =====

/// The away elements AF-GSN-016 reports.
fn unpublished(document: &Document) -> Vec<String> {
    let shown = view(document, "en");
    wellformed::check(document, &shown)
        .into_iter()
        .filter(|finding| finding.rule == Rule::AwayNotPublished)
        .flat_map(|finding| finding.nodes)
        .collect()
}

#[test]
fn mx16_the_first_public_mark_names_the_away_elements_its_interface_narrows() {
    let document = fixture();
    let shown = view(&document, "en");
    // Steering has no interface: making SSn1 public makes one, and Vehicle's
    // away goal citing SG1 then cites what Steering does not publish.
    assert_eq!(
        public_narrowing(&document, &shown, "SSn1"),
        Some(Narrowing {
            package: "pkg_steering".to_owned(),
            affected: vec!["away_steering".to_owned()],
            references: Vec::new(),
        })
    );
    // SG1 itself: the away goal cites what is then published.
    assert_eq!(
        public_narrowing(&document, &shown, "SG1"),
        Some(Narrowing {
            package: "pkg_steering".to_owned(),
            affected: Vec::new(),
            references: Vec::new(),
        })
    );
    // Braking has an interface, and BG1 is public already: nothing narrows.
    assert_eq!(public_narrowing(&document, &shown, "BG2"), None);
    assert_eq!(public_narrowing(&document, &shown, "BG1"), None);
    // What it names is what the check then reports anew.
    let before = unpublished(&document);
    let mut made = document.clone();
    set_public(&mut made, &shown, "SSn1", true).expect("set");
    let after: Vec<String> = unpublished(&made)
        .into_iter()
        .filter(|id| !before.contains(id))
        .collect();
    assert_eq!(after, ["away_steering"]);
}

#[test]
fn mx16_it_names_only_what_the_new_interface_narrows() {
    // Vehicle's away goals cite BG2, BG itself, DEEP2 in a module Braking
    // holds, and SG in Steering. Making BG public narrows Braking and what
    // it holds: the first and third, not BG itself or Steering's.
    let away = |id: &str, cited: &str| {
        format!(
            r#"{}<argumentElement xmi:type="sacm:AssertedInference" xmi:id="i_{id}" source="{id}" target="g"><name content="i_{id}"/></argumentElement>"#,
            citation(id, cited)
        )
    };
    let vehicle = format!(
        "{}{}{}{}{}",
        claim("g"),
        away("away_a", "bg2"),
        away("away_b", "bg"),
        away("away_c", "deep2"),
        away("away_d", "sg")
    );
    let inner = format!(
        r#"<argumentElement xmi:type="sacm:ArgumentPackage" xmi:id="inner"><name content="Inner"/>{}{}</argumentElement>"#,
        claim("deep"),
        claim("deep2")
    );
    let steering = format!(
        r#"<argumentPackage xmi:id="steering"><name content="Steering"/>{}</argumentPackage>"#,
        claim("sg")
    );
    let braking = format!("{}{}{inner}", claim("bg"), claim("bg2"));
    let document = case(&vehicle, &braking, &steering);
    let shown = view(&document, "en");
    assert_eq!(
        public_narrowing(&document, &shown, "bg"),
        Some(Narrowing {
            package: "braking".to_owned(),
            affected: vec!["away_a".to_owned(), "away_c".to_owned()],
            references: Vec::new(),
        })
    );
    // With Braking's interface, Inner is narrowed already: making DEEP
    // public gives Inner one, and names nothing.
    let braking = format!(
        "{}{}{inner}{}",
        claim("bg"),
        claim("bg2"),
        interface("api_braking", "braking", &citation("api_bg", "bg"))
    );
    let document = case(&vehicle, &braking, &steering);
    let shown = view(&document, "en");
    assert_eq!(
        public_narrowing(&document, &shown, "deep"),
        Some(Narrowing {
            package: "inner".to_owned(),
            affected: Vec::new(),
            references: Vec::new(),
        })
    );
}

#[test]
fn mx16_clearing_the_last_mark_removes_the_interface_the_editor_made() {
    let original = fixture();
    let mut document = original.clone();
    let shown = view(&document, "en");
    set_public(&mut document, &shown, "SSn1", true).expect("set");
    let shown = view(&document, "en");
    set_public(&mut document, &shown, "SG1", true).expect("set");
    // One of two cleared: the interface still publishes SG1, and stays.
    let shown = view(&document, "en");
    assert!(public_widening(&document, &shown, "SSn1").is_empty());
    set_public(&mut document, &shown, "SSn1", false).expect("cleared");
    assert!(document.contains("pkg_steering_interface"));
    // The last cleared: the interface goes in the same step, and the file
    // is as it was, Steering sharing everything again.
    let shown = view(&document, "en");
    assert_eq!(
        public_widening(&document, &shown, "SG1"),
        ["pkg_steering_interface"]
    );
    set_public(&mut document, &shown, "SG1", false).expect("cleared");
    assert!(!document.contains("pkg_steering_interface"));
    assert_eq!(bytes(&document), bytes(&original));
    assert!(!unpublished(&document).contains(&"away_steering".to_owned()));
    reads_back(&document);
}

#[test]
fn mx16_removing_the_last_public_element_removes_the_interface_the_editor_made() {
    let mut document = fixture();
    let shown = view(&document, "en");
    set_public(&mut document, &shown, "SSn1", true).expect("set");
    let shown = view(&document, "en");
    set_public(&mut document, &shown, "SG1", true).expect("set");
    // Another public element left: the interface stays.
    let shown = view(&document, "en");
    let asked = removal(&document, &shown, "SSn1").expect("removable");
    assert!(asked.interfaces.is_empty());
    set_public(&mut document, &shown, "SG1", false).expect("cleared");
    // The last: listed, and it goes with the element.
    let shown = view(&document, "en");
    let asked = removal(&document, &shown, "SSn1").expect("removable");
    assert_eq!(asked.interfaces, ["pkg_steering_interface"]);
    remove(&mut document, &shown, "SSn1").expect("removed");
    assert!(!document.contains("pkg_steering_interface"));
    assert!(!document.contains("SSn1"));
    reads_back(&document);
}

#[test]
fn mx16_clearing_the_last_mark_keeps_an_interface_the_file_gave() {
    let unnamed = |id: &str, body: &str| {
        format!(
            r#"<argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="{id}" implements="braking"><name content=""/>{body}</argumentElement>"#
        )
    };
    let described = r#"<description xmi:id="kept"><content><value lang="en" content="Kept."/></content></description>"#;
    for (why, interface) in [
        (
            "named",
            interface("braking_interface", "braking", &citation("api_bg", "bg")),
        ),
        (
            "another id",
            unnamed("api_braking", &citation("api_bg", "bg")),
        ),
        (
            "holding something else",
            unnamed(
                "braking_interface",
                &format!("{described}{}", citation("api_bg", "bg")),
            ),
        ),
    ] {
        let braking = format!("{}{interface}", claim("bg"));
        let mut document = case(&claim("g"), &braking, "");
        let interface_id = if why == "another id" {
            "api_braking"
        } else {
            "braking_interface"
        };
        let shown = view(&document, "en");
        assert!(public_widening(&document, &shown, "bg").is_empty(), "{why}");
        set_public(&mut document, &shown, "bg", false).expect("cleared");
        assert!(!document.contains("api_bg"), "{why}");
        assert!(document.contains(interface_id), "{why}: kept");
        reads_back(&document);
    }
    // The editor's id, unnamed, holding only the citation: it goes.
    let braking = format!(
        "{}{}",
        claim("bg"),
        unnamed("braking_interface_2", &citation("api_bg", "bg"))
    );
    let mut document = case(&claim("g"), &braking, "");
    let shown = view(&document, "en");
    set_public(&mut document, &shown, "bg", false).expect("cleared");
    assert!(!document.contains("braking_interface_2"));
    reads_back(&document);
}

// ===== W18, W63: removal takes its publications =====

#[test]
fn w18_removing_a_public_element_lists_and_removes_its_citations_in_interfaces() {
    let mut document = fixture();
    let shown = view(&document, "en");
    set_public(&mut document, &shown, "SSn1", true).expect("setup");
    let citation = document
        .elements()
        .find(|element| {
            element.parent().map(|parent| parent.id().as_str()) == Some("pkg_steering_interface")
        })
        .map(|element| element.id().as_str().to_owned())
        .expect("setup");
    let shown = view(&document, "en");
    let asked = removal(&document, &shown, "SSn1").expect("removable");
    assert_eq!(asked.publications, [("SSn1".to_owned(), citation.clone())]);
    remove(&mut document, &shown, "SSn1").expect("removed");
    assert!(!document.contains("SSn1") && !document.contains(citation.as_str()));
    reads_back(&document);
}

#[test]
fn w63_removing_an_element_cited_through_its_interface_is_refused() {
    let mut document = fixture();
    let before = bytes(&document);
    let shown = view(&document, "en");
    assert_eq!(
        removal(&document, &shown, "BA1").err(),
        Some(Refusal::CitedByAway)
    );
    assert!(remove(&mut document, &shown, "BA1").is_err());
    assert_eq!(bytes(&document), before);
}

// ===== MX6 c: the narrowing =====

#[test]
fn w60_with_an_interface_only_what_it_publishes_is_offered_and_cited() {
    let mut document = fixture();
    let shown = view(&document, "en");
    let choices = away_choices(&document, &shown, "G1");
    let listed: Vec<(&str, bool, Vec<&str>)> = choices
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
        listed,
        [
            ("Braking", true, vec!["BG1", "BA1"]),
            ("Steering", false, vec!["SG1", "SSn1"]),
        ]
    );
    // What it does not publish is refused, the document unchanged.
    let before = bytes(&document);
    for (kind, cites) in [
        (ElementKind::Goal, "BG2"),
        (ElementKind::Solution, "BSn1"),
        (ElementKind::Context, "BC1"),
    ] {
        assert!(
            matches!(
                add_away(
                    &mut document,
                    &shown,
                    "G1",
                    kind,
                    cites,
                    kind == ElementKind::Context
                ),
                Err(AddError::Refused(Refusal::AwayNotPublished))
            ),
            "{cites}"
        );
        assert_eq!(bytes(&document), before, "{cites}");
    }
    // What it publishes is cited, and so is anything of a module without one.
    add_away(&mut document, &shown, "G1", ElementKind::Goal, "BG1", false).expect("published");
    let shown = view(&document, "en");
    add_away(&mut document, &shown, "G1", ElementKind::Goal, "SG1", false).expect("no interface");
    reads_back(&document);
    // Once published, offered and cited.
    let shown = view(&document, "en");
    set_public(&mut document, &shown, "BG2", true).expect("set");
    let shown = view(&document, "en");
    assert!(
        away_choices(&document, &shown, "G1").modules[0]
            .elements
            .contains(&"BG2".to_owned())
    );
    add_away(&mut document, &shown, "G1", ElementKind::Goal, "BG2", false).expect("now published");
    reads_back(&document);
}

// ===== AF-GSN-016 =====

#[test]
fn af_gsn_016_fires_on_each_away_element_citing_what_its_module_does_not_publish() {
    let document = fixture();
    let shown = view(&document, "en");
    let found: Vec<Finding> = wellformed::check(&document, &shown)
        .into_iter()
        .filter(|finding| finding.rule == Rule::AwayNotPublished)
        .collect();
    assert_eq!(
        found,
        [
            Finding {
                rule: Rule::AwayNotPublished,
                nodes: vec!["away_unpublished".to_owned()],
                relationship: None,
            },
            Finding {
                rule: Rule::AwayNotPublished,
                nodes: vec!["away_solution_unpublished".to_owned()],
                relationship: None,
            },
        ]
    );
    // Its requirement by the kind it repeats; the module it names.
    assert_eq!(found[0].requirement(&shown), "GSN3-MOD-003");
    assert_eq!(found[1].requirement(&shown), "GSN3-MOD-004");
    assert_eq!(
        wellformed::unpublished_module(&document, &shown, &found[0]).as_deref(),
        Some("Braking")
    );
    assert_eq!(Rule::AwayNotPublished.code(), "AF-GSN-016");
    assert_eq!(
        Rule::AwayNotPublished.severity(),
        wellformed::Severity::Warning
    );
}

#[test]
fn af_gsn_016_is_silent_on_every_other_sample_though_the_modular_one_has_an_interface() {
    // Made not to pass vacuously: the modular sample's away elements cite
    // a module with an interface, so the check ran over them.
    let modular = sample("modular.sacm.xmi");
    let shown = view(&modular, "en");
    assert!(
        shown
            .nodes
            .iter()
            .filter(|node| node.away.is_some())
            .count()
            >= 10
            && !public(&shown).is_empty(),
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
        // The contract table's sample has one on purpose: a reference
        // between participants that no interface publishes (K5, step 3).
        if !name.ends_with(".sacm.xmi")
            || name == "modular-public.sacm.xmi"
            || name == "contract-table.sacm.xmi"
        {
            continue;
        }
        let bytes = std::fs::read(&path).expect("setup: a sample");
        let Ok(output) = xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict)) else {
            continue;
        };
        let document = output.document();
        let view = view(document, "en");
        let found: Vec<Finding> = wellformed::check(document, &view)
            .into_iter()
            .filter(|finding| finding.rule == Rule::AwayNotPublished)
            .collect();
        assert_eq!(found, [], "{name}");
        read += 1;
    }
    assert!(read > 20, "setup: {read} samples read");
}

// W107 (#1361; GSN v3 §1:4.6.5): a module of modules promotes what a module
// in it publishes.

/// `platform` holds `sensors` and `compute`; `outer` around it when
/// `deeper`. In Sensors, goal `sg` with context `sc` and assumption `sa`,
/// and goal `sg2` with context `sc` too. Compute has `cg`, and Vehicle `g`,
/// supported by an away goal citing `cg`.
fn modules(sensors: &str, platform: &str) -> Document {
    let braking = format!(
        r#"<argumentElement xmi:type="sacm:ArgumentPackage" xmi:id="platform"><name content="Platform"/>
<argumentElement xmi:type="sacm:ArgumentPackage" xmi:id="sensors"><name content="Sensors"/>{}{}{}{}
<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="sc"><name content="sc"/></argumentElement>
<argumentElement xmi:type="sacm:AssertedContext" xmi:id="x1" source="sc" target="sg"><name content="x1"/></argumentElement>
<argumentElement xmi:type="sacm:AssertedContext" xmi:id="x2" source="sc" target="sg2"><name content="x2"/></argumentElement>
<argumentElement xmi:type="sacm:AssertedContext" xmi:id="x3" source="sa" target="sg"><name content="x3"/></argumentElement>
</argumentElement>
<argumentElement xmi:type="sacm:ArgumentPackage" xmi:id="compute"><name content="Compute"/>{}</argumentElement>{platform}</argumentElement>"#,
        claim("sg"),
        claim("sg2"),
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="sa" assertionDeclaration="assumed"><name content="sa"/></argumentElement>"#,
        sensors,
        claim("cg"),
    );
    let vehicle = format!(
        "{}{}{}",
        claim("g"),
        citation("away", "cg"),
        r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="i" source="away" target="g"><name content="i"/></argumentElement>"#
    );
    case(&vehicle, &braking, "")
}

fn publish(document: &mut Document, id: &str, public: bool, module: &str) {
    let shown = view(document, "en");
    let set = set_public_in(document, &shown, id, public, Some(module));
    assert!(
        matches!(set, Ok(TextSet::Changed(_))),
        "{id} {public} in {module}: {set:?}"
    );
    reads_back(document);
}

/// The modules `id` is public in, its own first.
fn public_in(document: &Document, id: &str) -> Vec<String> {
    public_modules(document, id)
        .iter()
        .filter(|module| is_public_in(document, id, module.as_str()))
        .map(|module| module.as_str().to_owned())
        .collect()
}

fn refused_in(document: &mut Document, id: &str, to: bool, module: &str, refusal: Refusal) {
    let before = bytes(document);
    let shown = view(document, "en");
    let set = set_public_in(document, &shown, id, to, Some(module));
    assert!(
        matches!(set, Err(AddError::Refused(got)) if got == refusal),
        "{id} in {module}: {set:?}"
    );
    assert_eq!(bytes(document), before, "{id}: unchanged");
}

/// Made again on the sample without it, the promotion is the sample's own:
/// the outer interface's citation cites the inner interface's.
#[test]
fn w107_a_promotion_is_written_as_the_architecture_sample_has_it() {
    let mut document = sample("architecture.sacm.xmi");
    let citation = |document: &Document, id: &str| {
        let element = document.get(id).expect("the citation");
        (
            element.kind(),
            element.is_citation(),
            element.cited_element().cloned(),
            element.assertion_declaration(),
            element.parent().expect("held").id().clone(),
        )
    };
    let was = citation(&document, "api_platform_SnG1");
    assert_eq!(
        public_in(&document, "SnG1"),
        ["pkg_sensors", "pkg_platform"]
    );
    // An away goal cites the promotion: taken out first.
    refused_in(
        &mut document,
        "SnG1",
        false,
        "pkg_platform",
        Refusal::PublicCitedByAway,
    );
    let shown = view(&document, "en");
    assert_eq!(
        public_citers_in(&document, &shown, "SnG1", Some("pkg_platform")),
        ["VG_sensors"]
    );
    remove(&mut document, &shown, "VG_sensors").expect("removed");
    publish(&mut document, "SnG1", false, "pkg_platform");
    assert!(!document.contains("api_platform_SnG1"));
    assert_eq!(public_in(&document, "SnG1"), ["pkg_sensors"]);
    // The file's own interface stays, and takes it again.
    publish(&mut document, "SnG1", true, "pkg_platform");
    let made = af_gsn::interfaces::interface_citations(&document, "SnG1")[0].clone();
    assert_eq!(citation(&document, made.as_str()), was);
    assert!(is_public(&document, "SnG1"));
}

/// The maintainer's decision 3 and 4 on #1361: every module between is
/// published in, and the goal's context with it, in one batch.
#[test]
fn w107_promoting_a_goal_publishes_every_module_between_and_its_context() {
    let mut document = modules("", "");
    let shown = view(&document, "en");
    let modules = public_modules(&document, "sg");
    let modules: Vec<&str> = modules.iter().map(|module| module.as_str()).collect();
    assert_eq!(modules, ["sensors", "platform", "braking"]);
    let plan = public_plan(&document, &shown, "sg", true, Some("platform"))
        .expect("allowed")
        .expect("a change");
    assert_eq!(plan.with, ["sc", "sa"]);
    // Both modules are given an interface; Compute, in Platform, is then
    // narrowed by Platform's, so what cites it is named there.
    assert_eq!(
        plan.narrowings(&document, &shown),
        [
            Narrowing {
                package: "sensors".to_owned(),
                affected: Vec::new(),
                references: Vec::new(),
            },
            Narrowing {
                package: "platform".to_owned(),
                affected: vec!["away".to_owned()],
                references: Vec::new(),
            },
        ]
    );
    publish(&mut document, "sg", true, "platform");
    for id in ["sg", "sc", "sa"] {
        assert_eq!(public_in(&document, id), ["sensors", "platform"], "{id}");
        let citations = af_gsn::interfaces::interface_citations(&document, id);
        assert_eq!(citations.len(), 2);
        let outer = document.get(citations[0].as_str()).expect("held");
        assert_eq!(outer.cited_element(), Some(&citations[1]), "{id}");
    }
    assert!(public_in(&document, "sg2").is_empty());
    let found: Vec<Vec<String>> = wellformed::check(&document, &view(&document, "en"))
        .into_iter()
        .filter(|finding| finding.rule == Rule::AwayNotPublished)
        .map(|finding| finding.nodes)
        .collect();
    assert_eq!(found, [["away".to_owned()]], "what the narrowing named");
    // Further out: only the module still without it is written.
    let before = document.elements().count();
    publish(&mut document, "sg", true, "braking");
    assert_eq!(public_in(&document, "sg"), modules);
    assert_eq!(
        document.elements().count(),
        before + 4,
        "one interface, three citations"
    );
    // Set already: nothing changes.
    let shown = view(&document, "en");
    assert!(matches!(
        set_public_in(&mut document, &shown, "sg", true, Some("platform")),
        Ok(TextSet::Unchanged)
    ));
}

/// Its own module is W67's: nothing else is published with it.
#[test]
fn w107_a_goal_s_context_is_not_published_with_it_in_its_own_module() {
    let mut document = modules("", "");
    publish(&mut document, "sg", true, "sensors");
    assert_eq!(public_in(&document, "sg"), ["sensors"]);
    assert!(!is_public(&document, "sc") && !is_public(&document, "sa"));
    // A context promoted by itself takes nothing with it.
    publish(&mut document, "sc", true, "platform");
    assert_eq!(public_in(&document, "sg"), ["sensors"]);
}

#[test]
fn w107_taking_a_promotion_back_takes_its_context_unless_it_is_needed_there() {
    let mut document = modules("", "");
    publish(&mut document, "sg", true, "braking");
    publish(&mut document, "sg2", true, "platform");
    // From Platform out: `sc` stays in Platform, for `sg2`, and `sa` goes.
    let shown = view(&document, "en");
    let plan = public_plan(&document, &shown, "sg", false, Some("platform"))
        .expect("allowed")
        .expect("a change");
    assert_eq!(plan.with, ["sc", "sa"]);
    publish(&mut document, "sg", false, "platform");
    assert_eq!(public_in(&document, "sg"), ["sensors"]);
    assert_eq!(public_in(&document, "sc"), ["sensors", "platform"]);
    assert_eq!(public_in(&document, "sa"), ["sensors"]);
    assert!(package_interface(&document, "braking").is_none(), "emptied");
    // The last goal: now nothing is left in Platform, whose interface goes.
    publish(&mut document, "sg2", false, "platform");
    assert_eq!(public_in(&document, "sc"), ["sensors"]);
    assert!(
        package_interface(&document, "platform").is_none(),
        "emptied"
    );
    assert!(package_interface(&document, "sensors").is_some());
}

/// What was promoted on its own further out than the goal, or is cited
/// there, is not the goal's to take back.
#[test]
fn w107_a_context_promoted_further_out_or_cited_stays() {
    let mut document = modules("", "");
    publish(&mut document, "sg", true, "platform");
    publish(&mut document, "sc", true, "braking");
    publish(&mut document, "sg", false, "platform");
    assert_eq!(
        public_in(&document, "sc"),
        ["sensors", "platform", "braking"]
    );
    assert_eq!(public_in(&document, "sa"), ["sensors"]);
}

fn package_interface(document: &Document, package: &str) -> Option<String> {
    af_gsn::interfaces::package_interfaces(document, package)
        .first()
        .map(|id| id.as_str().to_owned())
}

/// Clearing W67's mark, in every module, takes the promotions with it.
#[test]
fn w107_clearing_the_mark_in_its_own_module_clears_every_module() {
    for module in [None, Some("sensors")] {
        let mut document = modules("", "");
        publish(&mut document, "sg", true, "braking");
        let shown = view(&document, "en");
        set_public_in(&mut document, &shown, "sg", false, module).expect("cleared");
        reads_back(&document);
        assert!(public_in(&document, "sg").is_empty());
        assert_eq!(
            public_in(&document, "sc"),
            ["sensors"],
            "its own mark stays"
        );
        assert!(package_interface(&document, "platform").is_none());
    }
}

#[test]
fn w107_a_module_not_around_it_or_with_several_interfaces_is_refused() {
    let mut document = modules("", "");
    for module in ["compute", "vehicle", "case", "nothing", "sg"] {
        refused_in(&mut document, "sg", true, module, Refusal::NotAround);
        refused_in(&mut document, "sg", false, module, Refusal::NotAround);
    }
    let two = format!(
        "{}{}",
        interface("one", "platform", ""),
        interface("two", "platform", "")
    );
    let mut document = modules("", &two);
    refused_in(
        &mut document,
        "sg",
        true,
        "platform",
        Refusal::SeveralInterfaces,
    );
    refused_in(
        &mut document,
        "sg",
        true,
        "braking",
        Refusal::SeveralInterfaces,
    );
    publish(&mut document, "sg", true, "sensors");
}

/// An outer citation of the element itself, a form a file may hold, is read
/// as it is and continued from, never rewritten.
#[test]
fn w107_an_outer_interface_that_cites_the_element_itself_is_kept() {
    let mut document = modules(
        "",
        &interface("api_platform", "platform", &citation("direct", "sg")),
    );
    assert_eq!(public_in(&document, "sg"), ["platform"]);
    publish(&mut document, "sg", true, "braking");
    let citations = af_gsn::interfaces::interface_citations(&document, "sg");
    assert_eq!(citations.len(), 2);
    assert_eq!(citations[1].as_str(), "direct");
}

/// What a promotion is for: a contract, and an away element, outside the
/// module of modules cites it.
#[test]
fn w107_what_is_promoted_is_cited_from_outside() {
    let mut document = modules("", "");
    let shown = view(&document, "en");
    set_public(&mut document, &shown, "g", true).expect("set");
    publish(&mut document, "sg", true, "platform");
    let shown = view(&document, "en");
    let away = add_away(&mut document, &shown, "g", ElementKind::Goal, "sg", false)
        .expect("an away goal")
        .element;
    let contract = add_contract_module(&mut document, "Contract", &["vehicle", "platform"])
        .expect("a contract module")
        .element;
    let shown = view(&document, "en");
    let top = add_away(
        &mut document,
        &shown,
        contract.as_str(),
        ElementKind::Goal,
        "g",
        false,
    )
    .expect("the top away goal")
    .element;
    let shown = view(&document, "en");
    let through = add_away(
        &mut document,
        &shown,
        top.as_str(),
        ElementKind::Goal,
        "sg",
        false,
    )
    .expect("an away goal through Platform's interface")
    .element;
    let promotion = af_gsn::interfaces::interface_citations(&document, "sg")[0].clone();
    assert_eq!(
        document
            .get(through.as_str())
            .expect("made")
            .cited_element(),
        Some(&promotion)
    );
    reads_back(&document);
    let shown = view(&document, "en");
    for id in [away.as_str(), through.as_str()] {
        let node = shown
            .nodes
            .iter()
            .find(|node| node.id == id)
            .expect("drawn");
        assert_eq!(node.away.as_ref().expect("away").cites, "sg");
    }
    // The contract's citation holds the promotion; the other does not.
    assert_eq!(
        public_citers_in(&document, &shown, "sg", Some("platform")),
        [through.as_str()]
    );
}

/// Every node that can be made public, made so in one batch, is the case it
/// is when each is marked in turn, read again before each: with an interface
/// and without, in one module, several and nested ones.
#[test]
fn w67_all_made_public_at_once_are_as_each_made_in_turn() {
    let mut marked = 0;
    for name in [
        "modular-public.sacm.xmi",
        "modular.sacm.xmi",
        "nested-modules.sacm.xmi",
        "modules-numbered-per-module.sacm.xmi",
        "assurance-forge-braking-example.sacm.xmi",
    ] {
        let document = sample(name);
        let shown = view(&document, "en");
        // A node public already is asked for too, and left as it is.
        let ids: Vec<String> = shown
            .nodes
            .iter()
            .filter(|node| public_plan(&document, &shown, &node.id, true, None).is_ok())
            .map(|node| node.id.clone())
            .collect();
        let mut in_turn = document.clone();
        for id in &ids {
            let shown = view(&in_turn, "en");
            set_public(&mut in_turn, &shown, id, true)
                .unwrap_or_else(|error| panic!("{name} {id}: {error:?}"));
        }
        let mut at_once = document.clone();
        set_all_public(&mut at_once, &shown, &ids)
            .unwrap_or_else(|error| panic!("{name}: {error:?}"));
        assert_eq!(bytes(&at_once), bytes(&in_turn), "{name}");
        marked += ids.len();

        // One that cannot be leaves the document as it was.
        let mut refused = document.clone();
        let last = ids.len();
        let with_unknown = [ids, vec!["nowhere".to_owned()]].concat();
        let error = set_all_public(&mut refused, &shown, &with_unknown);
        assert!(
            matches!(&error, Err((at, AddError::Refused(Refusal::NotANode))) if *at == last),
            "{error:?}"
        );
        assert_eq!(bytes(&refused), bytes(&document), "{name}");
    }
    assert!(marked > 20, "setup: {marked} nodes marked");
}

// ===== #1771: the module references a first interface changes =====

#[test]
fn mx16_the_first_public_mark_names_the_module_references_it_changes() {
    let reference = |id: &str, names: &str| {
        format!(
            r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="{id}" referencedArtifactElement="{names}"><name content=""/></argumentElement><argumentElement xmi:type="sacm:AssertedContext" xmi:id="x_{id}" source="{id}" target="g"><name content="x_{id}"/></argumentElement>"#
        )
    };
    let vehicle = format!(
        "{}{}{}{}",
        claim("g"),
        reference("m_braking", "braking"),
        reference("m_inner", "inner"),
        reference("m_steering", "steering")
    );
    // Braking's top goals: bg, and Inner's deep. bg2 supports bg.
    let braking = format!(
        r#"{}{}<argumentElement xmi:type="sacm:AssertedInference" xmi:id="i_bg" source="bg2" target="bg"><name content="i_bg"/></argumentElement><argumentElement xmi:type="sacm:ArgumentPackage" xmi:id="inner"><name content="Inner"/>{}</argumentElement>"#,
        claim("bg"),
        claim("bg2"),
        claim("deep")
    );
    let steering = format!(
        r#"<argumentPackage xmi:id="steering"><name content="Steering"/>{}</argumentPackage>"#,
        claim("sg")
    );
    let document = case(&vehicle, &braking, &steering);
    let shown = view(&document, "en");
    let changed = |document: &Document| -> Vec<(String, Vec<String>)> {
        let shown = view(document, "en");
        ["m_braking", "m_inner", "m_steering"]
            .iter()
            .zip(["braking", "inner", "steering"])
            .map(|(id, module)| {
                let goals = referenced_goals(document, &shown, module);
                (
                    (*id).to_owned(),
                    goals.into_iter().map(str::to_owned).collect(),
                )
            })
            .collect()
    };
    let before = changed(&document);
    for (node, named) in [
        // Braking then stands for bg2, and Inner, in it, for nothing.
        ("bg2", vec!["m_braking", "m_inner"]),
        ("bg", vec!["m_braking", "m_inner"]),
        // Steering's one top goal, public, is what its reference stood for.
        ("sg", vec![]),
        // Inner's own interface publishes its one goal: Inner's reference
        // stands for the same, and Braking has none.
        ("deep", vec![]),
    ] {
        let narrowing = public_narrowing(&document, &shown, node).expect("a first interface");
        assert_eq!(narrowing.references, named, "{node}");
        // What it names is what then changes.
        let mut made = document.clone();
        set_public(&mut made, &shown, node, true).expect("set");
        let differ: Vec<String> = before
            .iter()
            .zip(changed(&made))
            .filter(|(before, after)| **before != *after)
            .map(|(before, _)| before.0.clone())
            .collect();
        assert_eq!(differ, narrowing.references, "{node}");
    }
}

#[test]
fn mx16_a_reference_to_a_module_between_an_interface_and_the_first_mark_is_not_changed() {
    // Braking has an interface; Middle in it, and Leaf in Middle, have none.
    // A reference to Middle stands for the goals of it that a module around
    // it publishes. The first mark in Leaf publishes `deep` in Leaf alone,
    // so it changes what Leaf's reference stands for and not Middle's.
    // Changed with #1755: until the maintainer's decision of 27 December
    // 2026 Middle's stood for `deep` too, and was named.
    let package = |id: &str, body: &str| {
        format!(
            r#"<argumentElement xmi:type="sacm:ArgumentPackage" xmi:id="{id}"><name content="{id}"/>{body}</argumentElement>"#
        )
    };
    let leaf = package("leaf", &[claim("deep"), claim("deep2")].concat());
    let braking = [
        claim("bg"),
        interface("api", "braking", &citation("api_bg", "bg")),
        package("middle", &leaf),
    ]
    .concat();
    let reference = |id: &str, names: &str| {
        format!(
            r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="{id}" referencedArtifactElement="{names}"><name content=""/></argumentElement>"#
        )
    };
    let vehicle = [
        claim("g"),
        reference("m_braking", "braking"),
        reference("m_middle", "middle"),
        reference("m_leaf", "leaf"),
    ]
    .concat();
    let document = case(&vehicle, &braking, "");
    let goals = |document: &Document| -> Vec<Vec<String>> {
        let shown = view(document, "en");
        ["braking", "middle", "leaf"]
            .iter()
            .map(|module| {
                referenced_goals(document, &shown, module)
                    .into_iter()
                    .map(str::to_owned)
                    .collect()
            })
            .collect()
    };
    let bg = vec!["bg".to_owned()];
    assert_eq!(goals(&document), [bg.clone(), vec![], vec![]]);
    let shown = view(&document, "en");
    let narrowing = public_narrowing(&document, &shown, "deep").expect("a first interface");
    let mut made = document.clone();
    set_public(&mut made, &shown, "deep", true).expect("set");
    let deep = vec!["deep".to_owned()];
    assert_eq!(goals(&made), [bg, vec![], deep], "what changes");
    assert_eq!(narrowing.package, "leaf");
    assert_eq!(narrowing.references, ["m_leaf"]);
}
