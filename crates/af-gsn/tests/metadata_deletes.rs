//! A change that would delete what XMI metadata names is refused before it
//! is offered (#799). libSACM refuses to delete an element while metadata
//! outside it (an `xmi:Add`'s `addition`, an `xmi:Difference`'s
//! `container`, an `xmi:Replace`'s `replacement`) names it or what it
//! holds (LIB-EDIT-026), since the metadata would then name nothing. Each
//! command that deletes says so with AF-EDIT-089, as the question its menu
//! asks does: the menu does not offer what the command would then fail to
//! make. The metadata is never scrubbed, and the document is unchanged.
//! Metadata naming what the change keeps refuses nothing.
//!
//! A text set that shortens a tag's values drops the ids of the values
//! beyond its new length, libSACM keeping a value's id by its position: it
//! is refused the same way while metadata names one (#802).

use af_gsn::ElementKind;
use af_gsn::commands::{
    AcpKind, AddError, Challenged, Line, PatternNamed, Refusal, Target, TextField, acp_removal,
    add, add_acp, add_away, add_in, add_module, balls, choices, connect_node, connect_targets,
    defeat_change, fold_strategy, label_removal, label_settable, line_removable, line_removal,
    module_removal, move_node, move_targets, new_case, new_pattern, public_change, removal, remove,
    remove_acp, remove_line, remove_module, repair_join, repairable, set_ball, set_defeated,
    set_public, set_supported_by_contract, set_text, set_undeveloped, strategy_fold,
    supported_by_contract_change, undeveloped_change,
};
use af_gsn::interfaces::interface_citations;
use af_gsn::view::{
    Code, MULTIPLICITY_KEY, MULTIPLICITY_LABEL_KEY, MultiplicityKind, SUPPORTED_BY_CONTRACT_KEY,
    View, view,
};
use sacm::model::{Document, SacmElement};
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

/// The three kinds of XMI metadata that name an element by its id.
const NAMINGS: [(&str, &str); 3] = [
    ("xmi:Add", "addition"),
    ("xmi:Difference", "container"),
    ("xmi:Replace", "replacement"),
];

const XMI_NS: &str = "http://www.omg.org/spec/XMI/20131001";

fn read(text: &str) -> Document {
    match xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    ) {
        Ok(output) => output.document().clone(),
        Err(error) => panic!("setup: a strict read refused the file: {error:?}"),
    }
}

/// `document` written, and read back with `metadata` at the top of the
/// file, under `xmi:XMI`.
fn with_metadata(document: &Document, metadata: &str) -> Document {
    let written = xmi::write(document, &WriteOptions::default())
        .unwrap_or_else(|error| panic!("setup: not written: {error:?}"));
    let body = written
        .find("?>")
        .map_or(written.as_str(), |at| &written[at + 2..])
        .trim_start();
    let text = match body.strip_prefix("<xmi:XMI") {
        Some(rest) => {
            let close = rest.find('>').unwrap_or_else(|| panic!("setup: {rest}"));
            format!(
                "<xmi:XMI{}>{metadata}{}",
                &rest[..close],
                &rest[close + 1..]
            )
        }
        None => format!(r#"<xmi:XMI xmlns:xmi="{XMI_NS}">{metadata}{body}</xmi:XMI>"#),
    };
    let read = read(&text);
    assert_eq!(
        read.element_count(),
        document.element_count(),
        "setup: read back"
    );
    read
}

/// `<element attribute="id"/>`.
fn naming((element, attribute): (&str, &str), id: &str) -> String {
    format!(r#"<{element} {attribute}="{id}"/>"#)
}

fn shown(document: &Document) -> View {
    view(document, "en")
}

/// For each kind of metadata naming `named`, which the change deletes or
/// drops: `query` refuses it with AF-EDIT-089, and `command` too, the
/// document left as it was. With the metadata naming `kept` instead, which
/// the change keeps, both make it. Without metadata, both make it too.
fn refused_for_metadata(
    base: &Document,
    named: &str,
    kept: &str,
    query: impl Fn(&Document, &View) -> Result<(), Refusal>,
    command: impl Fn(&mut Document, &View) -> Result<(), AddError>,
) {
    // An element's id, or a value's.
    assert!(base.is_id_in_use(named), "setup: {named} is an id");
    assert!(base.is_id_in_use(kept), "setup: {kept} is an id");
    for kind in NAMINGS {
        let document = with_metadata(base, &naming(kind, named));
        let at = shown(&document);
        assert_eq!(
            query(&document, &at),
            Err(Refusal::NamedByMetadata),
            "{named} named by {}: the question",
            kind.0
        );
        assert_eq!(Refusal::NamedByMetadata.code(), "AF-EDIT-089");
        let mut edited = document.clone();
        match command(&mut edited, &at) {
            Err(AddError::Refused(Refusal::NamedByMetadata)) => {}
            other => panic!("{named} named by {}: the command: {other:?}", kind.0),
        }
        assert!(edited == document, "{named} named by {}: unchanged", kind.0);
    }
    for document in [base.clone(), with_metadata(base, &naming(NAMINGS[0], kept))] {
        let at = shown(&document);
        assert_eq!(query(&document, &at), Ok(()), "{kept} named: the question");
        let mut edited = document.clone();
        command(&mut edited, &at).unwrap_or_else(|error| panic!("{kept} named: {error:?}"));
        assert!(edited != document, "{kept} named: made");
    }
}

fn added(document: &mut Document, parent: &str, kind: ElementKind) -> String {
    let at = shown(document);
    add(document, &at, Target::Node(parent), kind)
        .unwrap_or_else(|error| panic!("setup: {kind:?} under {parent}: {error:?}"))
        .element
}

/// The relationship the view draws from `from` to `to`.
fn relationship(document: &Document, from: &str, to: &str) -> String {
    shown(document)
        .edges
        .iter()
        .find(|edge| edge.from == from && edge.to == to)
        .map(|edge| edge.relationship.clone())
        .unwrap_or_else(|| panic!("setup: no line {from} to {to}"))
}

fn tag_with<'d>(element: SacmElement<'d>, key: &str) -> SacmElement<'d> {
    element
        .tagged_values()
        .find(|tag| {
            tag.key()
                .and_then(|key| key.values().first())
                .and_then(|value| value.content())
                == Some(key)
        })
        .unwrap_or_else(|| panic!("setup: no tag {key}"))
}

/// G1 supported by G2, supported by the Solution Sn.
fn chain() -> (Document, [String; 3]) {
    let made = new_case("Case", "Argument").unwrap_or_else(|error| panic!("setup: {error:?}"));
    let mut document = made.document;
    let g2 = added(&mut document, &made.goal, ElementKind::Goal);
    let sn = added(&mut document, &g2, ElementKind::Solution);
    (document, [made.goal, g2, sn])
}

#[test]
fn w18_a_node_is_not_removed_while_metadata_names_it_or_what_goes_with_it() {
    let (document, [g1, g2, sn]) = chain();
    let line = relationship(&document, &g1, &g2);
    let query = |document: &Document, at: &View| removal(document, at, &g2).map(|_| ());
    let command = |document: &mut Document, at: &View| remove(document, at, &g2).map(|_| ());
    // The node, a node that goes with it, and its line.
    for named in [&g2, &sn, &line] {
        refused_for_metadata(&document, named, &g1, query, command);
    }
}

#[test]
fn w18_metadata_in_an_element_that_stays_refuses_too() {
    // In an element's own `xmi:Extension`, not at the top of the file.
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="{XMI_NS}" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="g"><name content="g"/><xmi:Extension><xmi:Add addition="sub"/></xmi:Extension></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="sub"><name content="sub"/><xmi:Extension><xmi:Add addition="sub"/></xmi:Extension></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="other"><name content="other"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i1" source="sub" target="g"><name content="i1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i2" source="other" target="g"><name content="i2"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#
    );
    let document = read(&text);
    let at = shown(&document);
    assert_eq!(
        removal(&document, &at, "sub").map(|_| ()),
        Err(Refusal::NamedByMetadata)
    );
    let mut edited = document.clone();
    assert!(matches!(
        remove(&mut edited, &at, "sub"),
        Err(AddError::Refused(Refusal::NamedByMetadata))
    ));
    assert!(edited == document);
    // Metadata that goes with what it names refuses nothing: `sub`'s own
    // names only `sub`, and `other` is named by nothing.
    let without = read(&text.replace(
        r#"<xmi:Extension><xmi:Add addition="sub"/></xmi:Extension></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="sub">"#,
        r#"</argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="sub">"#,
    ));
    let at = shown(&without);
    assert!(removal(&without, &at, "sub").is_ok());
    let mut edited = without.clone();
    remove(&mut edited, &at, "sub").unwrap_or_else(|error| panic!("{error:?}"));
    assert!(!edited.contains("sub"));
    assert!(removal(&document, &shown(&document), "other").is_ok());
}

#[test]
fn w63_an_away_element_is_not_removed_while_metadata_names_it() {
    let made = new_case("Case", "Argument").unwrap_or_else(|error| panic!("setup: {error:?}"));
    let mut document = made.document;
    let module = add_module(&mut document, None, "Braking")
        .unwrap_or_else(|error| panic!("setup: {error:?}"))
        .element;
    let at = shown(&document);
    let cited = add_in(
        &mut document,
        &at,
        Target::Canvas,
        ElementKind::Goal,
        Some(&module),
    )
    .unwrap_or_else(|error| panic!("setup: {error:?}"))
    .element;
    let at = shown(&document);
    let away = add_away(
        &mut document,
        &at,
        &made.goal,
        ElementKind::Goal,
        &cited,
        false,
    )
    .unwrap_or_else(|error| panic!("setup: {error:?}"))
    .element;
    assert!(
        shown(&document)
            .nodes
            .iter()
            .any(|node| node.id == away && node.away.is_some()),
        "setup: {away} is drawn away"
    );
    refused_for_metadata(
        &document,
        &away,
        &made.goal,
        |document, at| removal(document, at, &away).map(|_| ()),
        |document, at| remove(document, at, &away).map(|_| ()),
    );
}

#[test]
fn w37_a_line_is_not_removed_while_metadata_names_its_relationship() {
    let (document, [g1, g2, _]) = chain();
    let named = relationship(&document, &g1, &g2);
    let line = Line {
        relationship: &named,
        from: &g1,
        to: &g2,
    };
    refused_for_metadata(
        &document,
        &named,
        &g2,
        |document, at| line_removal(document, at, line).map(|_| ()),
        |document, at| remove_line(document, at, line).map(|_| ()),
    );
    // The problem list's question, by the plan alone, says the same.
    let document = with_metadata(&document, &naming(NAMINGS[0], &named));
    assert_eq!(
        line_removable(&document, &shown(&document), line),
        Err(Refusal::NamedByMetadata)
    );
}

#[test]
fn w35_an_acps_description_is_not_removed_while_metadata_names_it() {
    let (mut document, [g1, g2, _]) = chain();
    let named = relationship(&document, &g1, &g2);
    let line = Line {
        relationship: &named,
        from: &g1,
        to: &g2,
    };
    let at = shown(&document);
    let claim = add_acp(&mut document, &at, line, AcpKind::Description, "Confidence")
        .unwrap_or_else(|error| panic!("setup: {error:?}"))
        .element;
    refused_for_metadata(
        &document,
        &claim,
        &g2,
        |document, at| acp_removal(document, at, &named, &claim).map(|_| ()),
        |document, at| remove_acp(document, at, &named, &claim, false).map(|_| ()),
    );
}

#[test]
fn w35_a_confidence_argument_metadata_names_stays_and_its_acp_may_go() {
    let (mut document, [g1, g2, _]) = chain();
    let named = relationship(&document, &g1, &g2);
    let line = Line {
        relationship: &named,
        from: &g1,
        to: &g2,
    };
    let at = shown(&document);
    let claim = add_acp(&mut document, &at, line, AcpKind::Argument, "Confidence")
        .unwrap_or_else(|error| panic!("setup: {error:?}"))
        .element;
    let package = document
        .get(claim.as_str())
        .and_then(SacmElement::parent)
        .map(|package| package.id().as_str().to_owned())
        .unwrap_or_else(|| panic!("setup: the confidence argument's package"));
    let refusal = |document: &Document| {
        acp_removal(document, &shown(document), &named, &claim)
            .unwrap_or_else(|refusal| panic!("{refusal:?}"))
            .argument
            .unwrap_or_else(|| panic!("a confidence argument"))
            .refusal
    };
    assert_eq!(refusal(&document), None, "setup");
    for kind in NAMINGS {
        // The package, or the confidence Claim it holds.
        for named_id in [&package, &claim] {
            let base = with_metadata(&document, &naming(kind, named_id));
            assert_eq!(refusal(&base), Some(Refusal::NamedByMetadata));
            let at = shown(&base);
            let mut edited = base.clone();
            assert!(matches!(
                remove_acp(&mut edited, &at, &named, &claim, true),
                Err(AddError::Refused(Refusal::NamedByMetadata))
            ));
            assert!(edited == base);
            // The ACP alone goes; the argument stays.
            remove_acp(&mut edited, &at, &named, &claim, false)
                .unwrap_or_else(|error| panic!("{error:?}"));
            assert!(edited.contains(package.as_str()) && edited.contains(claim.as_str()));
        }
    }
}

/// G1, and the module Braking with the Goal it publishes, made public by
/// a citation in an interface the editor made.
fn published() -> (Document, String, String) {
    let made = new_case("Case", "Argument").unwrap_or_else(|error| panic!("setup: {error:?}"));
    let mut document = made.document;
    let module = add_module(&mut document, None, "Braking")
        .unwrap_or_else(|error| panic!("setup: {error:?}"))
        .element;
    let at = shown(&document);
    let goal = add_in(
        &mut document,
        &at,
        Target::Canvas,
        ElementKind::Goal,
        Some(&module),
    )
    .unwrap_or_else(|error| panic!("setup: {error:?}"))
    .element;
    let at = shown(&document);
    set_public(&mut document, &at, &goal, true).unwrap_or_else(|error| panic!("setup: {error:?}"));
    (document, goal, made.goal)
}

#[test]
fn w67_a_public_mark_is_not_cleared_while_metadata_names_its_citation() {
    let (document, goal, g1) = published();
    let citations = interface_citations(&document, &goal);
    let [citation] = citations.as_slice() else {
        panic!("setup: {citations:?}");
    };
    refused_for_metadata(
        &document,
        citation.as_str(),
        &g1,
        |document, at| public_change(document, at, &goal, false).map(|_| ()),
        |document, at| set_public(document, at, &goal, false).map(|_| ()),
    );
}

#[test]
fn w67_an_interface_metadata_names_stays_when_its_last_mark_is_cleared() {
    let (document, goal, _) = published();
    let interface = document
        .get(interface_citations(&document, &goal)[0].as_str())
        .and_then(SacmElement::parent)
        .map(|interface| interface.id().as_str().to_owned())
        .unwrap_or_else(|| panic!("setup: the interface"));
    let mut document = with_metadata(&document, &naming(NAMINGS[0], &interface));
    let at = shown(&document);
    assert_eq!(public_change(&document, &at, &goal, false), Ok(true));
    set_public(&mut document, &at, &goal, false).unwrap_or_else(|error| panic!("{error:?}"));
    assert!(interface_citations(&document, &goal).is_empty());
    assert!(document.contains(interface.as_str()), "#778: it stays");
}

#[test]
fn w21_a_node_is_not_moved_to_the_top_while_metadata_names_its_line() {
    let (document, [g1, g2, _]) = chain();
    let named = relationship(&document, &g1, &g2);
    refused_for_metadata(
        &document,
        &named,
        &g2,
        |document, at| match move_targets(document, at, &g2)?.canvas {
            Some(refusal) => Err(refusal),
            None => Ok(()),
        },
        |document, at| move_node(document, at, &g2, Target::Canvas).map(|_| ()),
    );
}

/// G1 with a Strategy S holding the place of its first Goal, and the Goal
/// G3 beside it under G1. The held place's Claim and its tag.
fn held_place() -> (Document, [String; 3], String, String) {
    let made = new_case("Case", "Argument").unwrap_or_else(|error| panic!("setup: {error:?}"));
    let mut document = made.document;
    let strategy = added(&mut document, &made.goal, ElementKind::Strategy);
    let g3 = added(&mut document, &made.goal, ElementKind::Goal);
    let at = shown(&document);
    let placeholder = at
        .unplaced
        .iter()
        .find(|item| item.code == Code::Placeholder)
        .map(|item| item.id.clone())
        .unwrap_or_else(|| panic!("setup: no held place"));
    let tag = document
        .get(placeholder.as_str())
        .map(|claim| {
            tag_with(claim, "assuranceForge.gsn.placeholder")
                .id()
                .as_str()
                .to_owned()
        })
        .unwrap_or_else(|| panic!("setup: the held place"));
    (document, [made.goal, strategy, g3], placeholder, tag)
}

#[test]
fn w47_a_node_is_not_connected_where_metadata_names_the_held_place() {
    let (document, [g1, strategy, g3], placeholder, _) = held_place();
    refused_for_metadata(
        &document,
        &placeholder,
        &g1,
        |document, at| {
            let targets = connect_targets(document, at, &g3)?;
            let target = targets
                .nodes
                .iter()
                .find(|target| target.node == strategy)
                .unwrap_or_else(|| panic!("{strategy} is offered"));
            target.refusal.map_or(Ok(()), Err)
        },
        |document, at| connect_node(document, at, &g3, &strategy).map(|_| ()),
    );
    // A move there takes the held place too.
    refused_for_metadata(
        &document,
        &placeholder,
        &g1,
        |document, at| {
            let targets = move_targets(document, at, &g3)?;
            let target = targets
                .nodes
                .iter()
                .find(|target| target.node == strategy)
                .unwrap_or_else(|| panic!("{strategy} is offered"));
            target.refusal.map_or(Ok(()), Err)
        },
        |document, at| move_node(document, at, &g3, Target::Node(&strategy)).map(|_| ()),
    );
}

#[test]
fn w3_a_goal_is_not_added_where_metadata_names_the_held_places_tag() {
    let (document, [g1, strategy, _], _, tag) = held_place();
    refused_for_metadata(
        &document,
        &tag,
        &g1,
        |document, at| {
            let goal = choices(document, at, Target::Node(&strategy))
                .into_iter()
                .find(|choice| choice.kind == ElementKind::Goal)
                .unwrap_or_else(|| panic!("a Goal is listed"));
            goal.refusal.map_or(Ok(()), Err)
        },
        |document, at| add(document, at, Target::Node(&strategy), ElementKind::Goal).map(|_| ()),
    );
}

fn fold_case(metadata: &str) -> Document {
    let element = |kind: &str, id: &str, attributes: &str| {
        format!(
            r#"<argumentElement xmi:type="sacm:{kind}" xmi:id="{id}"{attributes}><name content="{id}"/></argumentElement>"#
        )
    };
    read(&format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<xmi:XMI xmlns:xmi="{XMI_NS}" xmlns:sacm="http://www.omg.org/spec/SACM/20220301">
  {metadata}
  <sacm:AssuranceCasePackage xmi:id="case"><name content="Case"/>
    <argumentPackage xmi:id="p"><name content="P"/>{}</argumentPackage>
  </sacm:AssuranceCasePackage>
</xmi:XMI>"#,
        [
            element("ArgumentReasoning", "s", ""),
            element("Claim", "g", ""),
            element("Claim", "g2", ""),
            element("Claim", "g3", ""),
            element("AssertedInference", "up", r#" source="s" target="g""#,),
            element("AssertedInference", "down", r#" source="g2 g3" target="s""#,),
        ]
        .concat()
    ))
}

#[test]
fn w39_a_strategy_is_not_folded_while_metadata_names_a_relationship_below() {
    refused_for_metadata(
        &fold_case(""),
        "down",
        "g",
        |document, at| strategy_fold(document, at, "s").map(|_| ()),
        |document, at| fold_strategy(document, at, "s").map(|_| ()),
    );
}

#[test]
fn w27_a_join_is_not_repaired_while_metadata_names_its_relationship() {
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="{XMI_NS}" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="g"><name content="g"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="a" assertionDeclaration="assumed"><name content="a"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="ia" source="a" target="g"><name content="ia"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#
    );
    refused_for_metadata(
        &read(&text),
        "ia",
        "g",
        |document, at| repairable(document, at, "a", "ia"),
        |document, at| repair_join(document, at, "a", "ia").map(|_| ()),
    );
}

#[test]
fn w26_w70_a_mark_whose_tag_metadata_names_is_not_changed() {
    let made = new_case("Case", "Argument").unwrap_or_else(|error| panic!("setup: {error:?}"));
    let mut document = made.document;
    let goal = made.goal;
    let at = shown(&document);
    set_supported_by_contract(&mut document, &at, &goal, true)
        .unwrap_or_else(|error| panic!("setup: {error:?}"));
    let tag = document
        .get(goal.as_str())
        .map(|element| {
            tag_with(element, SUPPORTED_BY_CONTRACT_KEY)
                .id()
                .as_str()
                .to_owned()
        })
        .unwrap_or_else(|| panic!("setup: the goal"));
    let kept = added(&mut document, &goal, ElementKind::Context);
    // Marking it undeveloped takes the tag (W26); clearing the mark does (W70).
    refused_for_metadata(
        &document,
        &tag,
        &kept,
        |document, at| undeveloped_change(document, at, &goal, true).map(|_| ()),
        |document, at| set_undeveloped(document, at, &goal, true).map(|_| ()),
    );
    refused_for_metadata(
        &document,
        &tag,
        &kept,
        |document, at| supported_by_contract_change(document, at, &goal, false).map(|_| ()),
        |document, at| set_supported_by_contract(document, at, &goal, false).map(|_| ()),
    );
}

#[test]
fn w55_w56_a_ball_or_label_metadata_names_is_not_removed() {
    let made = new_pattern(
        "Pattern",
        "Argument",
        PatternNamed {
            identifier: "P1",
            version: "1",
        },
    )
    .unwrap_or_else(|error| panic!("setup: {error:?}"));
    let mut document = made.document;
    let g1 = made.goal;
    let g2 = added(&mut document, &g1, ElementKind::Goal);
    let named = relationship(&document, &g1, &g2);
    let line = Line {
        relationship: &named,
        from: &g1,
        to: &g2,
    };
    let at = shown(&document);
    set_ball(&mut document, &at, line, Some(MultiplicityKind::Many))
        .unwrap_or_else(|error| panic!("setup: {error:?}"));
    let at = shown(&document);
    set_text(
        &mut document,
        &at,
        &g2,
        TextField::MultiplicityLabel,
        "one per hazard",
        "en",
    )
    .unwrap_or_else(|error| panic!("setup: {error:?}"));
    let element = document.get(g2.as_str()).unwrap_or_else(|| panic!("setup"));
    let ball = tag_with(element, MULTIPLICITY_KEY).id().as_str().to_owned();
    let label = tag_with(element, MULTIPLICITY_LABEL_KEY)
        .id()
        .as_str()
        .to_owned();
    let constraint = element
        .implementation_constraints()
        .next()
        .map(|constraint| constraint.id().as_str().to_owned())
        .unwrap_or_else(|| panic!("setup: the label"));
    // None removes the ball with its label (W55).
    for named in [&ball, &label, &constraint] {
        refused_for_metadata(
            &document,
            named,
            &g1,
            |document, at| {
                let none = balls(document, at, line)?
                    .choices
                    .into_iter()
                    .find(|(kind, _)| kind.is_none())
                    .unwrap_or_else(|| panic!("None is listed"));
                none.1.map_or(Ok(()), Err)
            },
            |document, at| set_ball(document, at, line, None).map(|_| ()),
        );
    }
    // An empty label removes the label (W56).
    for named in [&label, &constraint] {
        refused_for_metadata(
            &document,
            named,
            &ball,
            |document, at| label_removal(document, at, &g2).map(|_| ()),
            |document, at| {
                set_text(document, at, &g2, TextField::MultiplicityLabel, "", "en").map(|_| ())
            },
        );
    }
}

#[test]
fn w56_a_label_is_not_set_while_metadata_names_a_label_tag_it_removes() {
    let made = new_pattern(
        "Pattern",
        "Argument",
        PatternNamed {
            identifier: "P1",
            version: "1",
        },
    )
    .unwrap_or_else(|error| panic!("setup: {error:?}"));
    let mut document = made.document;
    let g1 = made.goal;
    let g2 = added(&mut document, &g1, ElementKind::Goal);
    let named = relationship(&document, &g1, &g2);
    let line = Line {
        relationship: &named,
        from: &g1,
        to: &g2,
    };
    let at = shown(&document);
    set_ball(&mut document, &at, line, Some(MultiplicityKind::Many))
        .unwrap_or_else(|error| panic!("setup: {error:?}"));
    let at = shown(&document);
    set_text(
        &mut document,
        &at,
        &g2,
        TextField::MultiplicityLabel,
        "one per hazard",
        "en",
    )
    .unwrap_or_else(|error| panic!("setup: {error:?}"));
    let element = document.get(g2.as_str()).unwrap_or_else(|| panic!("setup"));
    let first = tag_with(element, MULTIPLICITY_LABEL_KEY)
        .id()
        .as_str()
        .to_owned();
    // A second label tag that names nothing: the tags disagree, so R18
    // draws no label, and a new one removes every label tag but the first.
    let written = xmi::write(&document, &WriteOptions::default())
        .unwrap_or_else(|error| panic!("setup: not written: {error:?}"));
    let anchor = format!(r#"<taggedValue xmi:id="{first}">"#);
    let close = "</taggedValue>";
    let at = written
        .find(&anchor)
        .and_then(|start| {
            written[start..]
                .find(close)
                .map(|end| start + end + close.len())
        })
        .unwrap_or_else(|| panic!("setup: no {anchor}"));
    let extra = format!(
        r#"<taggedValue xmi:id="second_label"><content><value content="nothing"/></content><key><value content="{MULTIPLICITY_LABEL_KEY}"/></key></taggedValue>"#
    );
    let text = format!("{}{extra}{}", &written[..at], &written[at..]);
    let base = read(&text);
    assert!(base.contains("second_label"), "setup: the second tag");
    refused_for_metadata(
        &base,
        "second_label",
        &first,
        |document, at| label_settable(document, at, &g2),
        |document, at| {
            set_text(
                document,
                at,
                &g2,
                TextField::MultiplicityLabel,
                "one per hazard and mode",
                "en",
            )
            .map(|_| ())
        },
    );
}

#[test]
fn w59_a_module_metadata_names_is_not_removed() {
    let (mut document, [g1, _, _]) = chain();
    let module = add_module(&mut document, None, "Braking")
        .unwrap_or_else(|error| panic!("setup: {error:?}"))
        .element;
    refused_for_metadata(
        &document,
        &module,
        &g1,
        |document, _| module_removal(document, &module),
        |document, _| remove_module(document, &module).map(|_| ()),
    );
}

/// `document` written, with `xml` put in before the first `close` after
/// `xmi:id="id"`, and read back.
fn inserted(document: &Document, id: &str, close: &str, xml: &str) -> Document {
    let written = xmi::write(document, &WriteOptions::default())
        .unwrap_or_else(|error| panic!("setup: not written: {error:?}"));
    let anchor = format!(r#"xmi:id="{id}""#);
    let at = written
        .find(&anchor)
        .and_then(|start| written[start..].find(close).map(|end| start + end))
        .unwrap_or_else(|| panic!("setup: no {close} after {anchor}"));
    read(&format!("{}{xml}{}", &written[..at], &written[at..]))
}

/// A pattern whose G1 is supported by G2, the line between them carrying a
/// solid ball.
fn ball() -> (Document, [String; 3]) {
    let made = new_pattern(
        "Pattern",
        "Argument",
        PatternNamed {
            identifier: "P1",
            version: "1",
        },
    )
    .unwrap_or_else(|error| panic!("setup: {error:?}"));
    let mut document = made.document;
    let g1 = made.goal;
    let g2 = added(&mut document, &g1, ElementKind::Goal);
    let named = relationship(&document, &g1, &g2);
    let at = shown(&document);
    let line = Line {
        relationship: &named,
        from: &g1,
        to: &g2,
    };
    set_ball(&mut document, &at, line, Some(MultiplicityKind::Many))
        .unwrap_or_else(|error| panic!("setup: {error:?}"));
    (document, [g1, g2, named])
}

#[test]
fn w70_a_mark_is_not_set_while_metadata_names_a_value_its_tag_drops() {
    // The goal's tag says `no`, then `true`: not every value says `true`, so
    // R29 marks nothing. Marking sets the tag to `true`, one value, which
    // drops the second; the first keeps its id.
    let made = new_case("Case", "Argument").unwrap_or_else(|error| panic!("setup: {error:?}"));
    let goal = made.goal;
    let tag = format!(
        r#"<taggedValue xmi:id="contract_tag"><content><value xmi:id="first_value" content="no"/><value xmi:id="second_value" content="true"/></content><key><value content="{SUPPORTED_BY_CONTRACT_KEY}"/></key></taggedValue>"#
    );
    let base = inserted(&made.document, &goal, "</argumentElement>", &tag);
    let at = shown(&base);
    assert!(
        at.nodes
            .iter()
            .any(|node| node.id == goal && !node.supported_by_contract),
        "setup: the goal is not marked"
    );
    refused_for_metadata(
        &base,
        "second_value",
        "first_value",
        |document, at| supported_by_contract_change(document, at, &goal, true).map(|_| ()),
        |document, at| set_supported_by_contract(document, at, &goal, true).map(|_| ()),
    );
}

#[test]
fn w55_a_ball_is_not_changed_while_metadata_names_a_value_its_tag_drops() {
    // The multiplicity tag says `many` twice: a hollow ball sets it to
    // `optional`, one value, which drops the second.
    let (document, [g1, g2, named]) = ball();
    let element = document.get(g2.as_str()).unwrap_or_else(|| panic!("setup"));
    let tag = tag_with(element, MULTIPLICITY_KEY).id().as_str().to_owned();
    let base = inserted(
        &document,
        &tag,
        "</content>",
        r#"<value xmi:id="second_value" content="many"/>"#,
    );
    let line = Line {
        relationship: &named,
        from: &g1,
        to: &g2,
    };
    let choice = |document: &Document, at: &View, wanted: MultiplicityKind| {
        let (_, refusal) = balls(document, at, line)?
            .choices
            .into_iter()
            .find(|(kind, _)| *kind == Some(wanted))
            .unwrap_or_else(|| panic!("{wanted:?} is listed"));
        refusal.map_or(Ok(()), Err)
    };
    refused_for_metadata(
        &base,
        "second_value",
        &tag,
        |document, at| choice(document, at, MultiplicityKind::Optional),
        |document, at| set_ball(document, at, line, Some(MultiplicityKind::Optional)).map(|_| ()),
    );
    // The ball it has already changes nothing, so drops nothing: offered,
    // and made as nothing.
    let document = with_metadata(&base, &naming(NAMINGS[0], "second_value"));
    let at = shown(&document);
    assert_eq!(choice(&document, &at, MultiplicityKind::Many), Ok(()));
    let mut edited = document.clone();
    let set = set_ball(&mut edited, &at, line, Some(MultiplicityKind::Many))
        .unwrap_or_else(|error| panic!("{error:?}"));
    assert!(matches!(set, af_gsn::commands::TextSet::Unchanged));
    assert!(edited == document);
}

#[test]
fn w56_a_label_is_not_set_while_metadata_names_a_value_its_tag_drops() {
    // A label tag whose two values name no constraint: R18 draws no label,
    // and a new one sets the tag to the new constraint's id, one value,
    // which drops the second.
    let (document, [g1, g2, _]) = ball();
    let tag = format!(
        r#"<taggedValue xmi:id="label_tag"><content><value content="nothing"/><value xmi:id="second_value" content="nothing"/></content><key><value content="{MULTIPLICITY_LABEL_KEY}"/></key></taggedValue>"#
    );
    let base = inserted(&document, &g2, "</argumentElement>", &tag);
    refused_for_metadata(
        &base,
        "second_value",
        &g1,
        |document, at| label_settable(document, at, &g2),
        |document, at| {
            set_text(
                document,
                at,
                &g2,
                TextField::MultiplicityLabel,
                "one per hazard",
                "en",
            )
            .map(|_| ())
        },
    );
}

#[test]
fn w87_w88_a_declaration_tag_metadata_names_is_not_deleted() {
    // G2, challenged by CG1: defeated with its tag, and undefeated with a
    // stray second tag that marking deletes.
    let case = |g2: &str| {
        read(&format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="{XMI_NS}" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    {g2}
    <argumentElement xmi:type="sacm:Claim" xmi:id="CG1"><name content="CG1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1" source="G2" target="G1"><name content="I1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="CH1" source="CG1" target="G2" isCounter="true"><name content="CH1"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#
        ))
    };
    let tag = |id: &str, value: &str| {
        format!(
            r#"<taggedValue xmi:id="{id}"><key><value content="assuranceForge.gsn.declaration"/></key><content><value content="{value}"/></content></taggedValue>"#
        )
    };
    let defeated = case(&format!(
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="G2" assertionDeclaration="defeated"><name content="G2"/>{}</argumentElement>"#,
        tag("tv_a", "asserted")
    ));
    // Clear Defeat deletes the tag (W88).
    refused_for_metadata(
        &defeated,
        "tv_a",
        "G1",
        |document, at| defeat_change(document, at, Challenged::Node("G2"), false).map(|_| ()),
        |document, at| set_defeated(document, at, Challenged::Node("G2"), false).map(|_| ()),
    );
    // Mark Defeated deletes every tag but the first (W87).
    let stray = case(&format!(
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="G2"><name content="G2"/>{}{}</argumentElement>"#,
        tag("tv_a", "asserted"),
        tag("tv_b", "assumed")
    ));
    refused_for_metadata(
        &stray,
        "tv_b",
        "tv_a",
        |document, at| defeat_change(document, at, Challenged::Node("G2"), true).map(|_| ()),
        |document, at| set_defeated(document, at, Challenged::Node("G2"), true).map(|_| ()),
    );
}

/// W85 with W91: Remove choice deletes the choice's `ArgumentReasoning` with
/// what it holds, the ball's label constraint among it, which the editor
/// now writes there (G5-Q1); while metadata names that constraint, it is
/// refused, as for any element the change deletes.
#[test]
fn w85_w91_a_choice_whose_ball_label_metadata_names_is_not_removed() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/sacm/pattern-choice-ball.sacm.xmi"
    );
    let text = std::fs::read_to_string(path).unwrap_or_else(|error| panic!("setup: {error}"));
    let base = read(&text);
    assert!(
        base.get("ic_Ch1_label").is_some(),
        "setup: the label constraint"
    );
    refused_for_metadata(
        &base,
        "ic_Ch1_label",
        "G2",
        |document, at| af_gsn::commands::choice_removable(document, at, "Ch1").map(|_| ()),
        |document, at| af_gsn::commands::remove_choice(document, at, "Ch1").map(|_| ()),
    );
}

/// W95 (#742): clearing an away element's own text deletes its
/// descriptions and its identifier tags; while metadata names one, it is
/// refused, and AF-GSN-015's repair says so, as for any element a change
/// deletes.
#[test]
fn w95_an_away_text_metadata_names_is_not_cleared() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/sacm/modular-checks.sacm.xmi"
    );
    let text = std::fs::read_to_string(path).unwrap_or_else(|error| panic!("setup: {error}"));
    let base = read(&text);
    for named in ["d_away_solution", "tv_away_solution"] {
        refused_for_metadata(
            &base,
            named,
            "d_away_context",
            |document, at| {
                af_gsn::commands::away_text_clearing(document, at, "away_solution").map(|_| ())
            },
            |document, at| {
                af_gsn::commands::clear_away_text(document, at, "away_solution").map(|_| ())
            },
        );
    }
}
