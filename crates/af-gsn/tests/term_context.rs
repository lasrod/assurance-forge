//! A term of the glossary as context (L7 of
//! `docs/roadmap/milestone-3-terminology.md`), against T4 and W44 of
//! `docs/standards/sacm-gsn-mapping.md`: a Context that names one term is
//! drawn with the term's name and definition while it has none of its own,
//! each text on its own, as the term is now; adding one makes it as W5 makes
//! a Context, and a strict write reads back as the same term context.

use af_gsn::commands::{
    AddError, Refusal, TextField, add_term_context, remove, set_text, term_context_refusal,
    term_contexts,
};
use af_gsn::view::{EdgeKind, Node, NodeKind, TermContext, View, view};
use af_terms::edit::{TermField, remove_term, set_term_text};
use sacm::model::{Document, ElementKind as SacmKind, ReferenceEnd};
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

fn read(bytes: &[u8]) -> Document {
    match xmi::read(bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: a strict read refused the file: {error:?}"),
    }
}

fn sample() -> Document {
    let path = format!(
        "{}/../../testdata/sacm/terms.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    read(&bytes)
}

/// The bytes of a strict write.
fn written(document: &Document) -> String {
    let bytes = xmi::write(document, &WriteOptions::default().with_mode(Mode::Strict))
        .unwrap_or_else(|error| panic!("the document is not written: {error:?}"));
    let bytes: &[u8] = bytes.as_ref();
    String::from_utf8(bytes.to_vec()).unwrap_or_else(|error| panic!("{error}"))
}

/// A case with the sample's glossary terms `term_odd` (named) and
/// `expr_iso` (an expression with no name and no definition), and `body`
/// in its argument package.
fn case(body: &str) -> Document {
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <terminologyPackage xmi:id="tp"><name content="Terms"/>
    <terminologyElement xmi:type="sacm:Term" xmi:id="term_odd" value="ODD">
      <name content="Operational design domain"/>
      <description xmi:id="d_odd"><content><value lang="en" content="Where it is designed to operate."/><value lang="ja" content="動作するよう設計された条件。"/></content></description>
    </terminologyElement>
    <terminologyElement xmi:type="sacm:Expression" xmi:id="expr_iso" value="ISO 26262"/>
    <terminologyElement xmi:type="sacm:Category" xmi:id="cat"><name content="Scope"/></terminologyElement>
  </terminologyPackage>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="g1"><name content="Safe"/></argumentElement>
    {body}
  </argumentPackage>
</sacm:AssuranceCasePackage>"#
    );
    read(text.as_bytes())
}

/// `body` with an `ArtifactReference` `c` holding `inner` and naming
/// `referenced`, as context of `g1`.
fn context_naming(referenced: &str, inner: &str) -> Document {
    case(&format!(
        r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="c" referencedArtifactElement="{referenced}">{inner}</argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="ac" source="c" target="g1"/>"#
    ))
}

fn node<'a>(view: &'a View, id: &str) -> &'a Node {
    view.nodes
        .iter()
        .find(|node| node.id == id)
        .unwrap_or_else(|| panic!("no node {id}"))
}

fn added(document: &mut Document, node: &str, term: &str) -> String {
    let before = view(document, "en");
    add_term_context(document, &before, node, term)
        .unwrap_or_else(|error| panic!("{node} {term}: {error}"))
        .element
}

fn refusal(document: &mut Document, node: &str, term: &str) -> Refusal {
    let before = view(document, "en");
    let was = written(document);
    match add_term_context(document, &before, node, term) {
        Err(AddError::Refused(refusal)) => {
            assert_eq!(written(document), was, "a refusal changes nothing");
            refusal
        }
        other => panic!("{node} {term}: {other:?}"),
    }
}

#[test]
fn t4_a_term_context_is_drawn_with_its_terms_name_and_definition() {
    let document = sample();
    let english = view(&document, "en");
    let c1 = node(&english, "C1");
    assert_eq!(c1.kind, NodeKind::Context);
    assert_eq!(c1.name.as_deref(), Some("Hazard"));
    assert_eq!(c1.statement.as_deref(), Some("A potential source of harm."));
    assert_eq!(
        c1.term,
        Some(TermContext {
            term: "term_hazard".to_owned(),
            name: true,
            statement: true,
        })
    );
    // The definition in the language shown; the name has one.
    let japanese = view(&document, "ja");
    let c1 = node(&japanese, "C1");
    assert_eq!(c1.name.as_deref(), Some("Hazard"));
    assert_eq!(c1.statement.as_deref(), Some("危害の潜在的な源。"));

    // An expression with no name is drawn with its value, and with no
    // definition, no statement.
    let document = context_naming("expr_iso", "<name/>");
    let drawn = view(&document, "en");
    let c = node(&drawn, "c");
    assert_eq!(c.name.as_deref(), Some("ISO 26262"));
    assert_eq!(c.statement, None);
    assert!(c.term.is_some());
}

#[test]
fn t4_its_own_text_wins_each_on_its_own() {
    let mut document = context_naming("term_odd", "<name/>");
    let before = view(&document, "en");
    set_text(
        &mut document,
        &before,
        "c",
        TextField::Name,
        "Where it runs",
        "en",
    )
    .unwrap_or_else(|error| panic!("{error}"));
    let drawn = view(&document, "en");
    let c = node(&drawn, "c");
    assert_eq!(c.name.as_deref(), Some("Where it runs"));
    assert_eq!(
        c.statement.as_deref(),
        Some("Where it is designed to operate.")
    );
    assert_eq!(
        c.term.as_ref().map(|term| (term.name, term.statement)),
        Some((false, true))
    );

    // A statement of its own, and the name emptied again: the term's name.
    set_text(
        &mut document,
        &drawn,
        "c",
        TextField::Statement,
        "Roads only.",
        "en",
    )
    .unwrap_or_else(|error| panic!("{error}"));
    let drawn = view(&document, "en");
    set_text(&mut document, &drawn, "c", TextField::Name, "", "en")
        .unwrap_or_else(|error| panic!("{error}"));
    let drawn = view(&document, "en");
    let c = node(&drawn, "c");
    assert_eq!(c.name.as_deref(), Some("Operational design domain"));
    assert_eq!(c.statement.as_deref(), Some("Roads only."));
    assert_eq!(
        c.term.as_ref().map(|term| (term.name, term.statement)),
        Some((true, false))
    );

    // A name of spaces draws nothing, so the term's is drawn.
    let document = context_naming("term_odd", r#"<name content="  "/>"#);
    let drawn = view(&document, "en");
    assert_eq!(
        node(&drawn, "c").name.as_deref(),
        Some("Operational design domain")
    );
}

#[test]
fn t4_a_renamed_or_redefined_term_shows_as_it_is_now() {
    let mut document = sample();
    for (field, text) in [
        (TermField::Name, "Hazard (ISO 26262)"),
        (TermField::Definition, "A source of harm."),
    ] {
        set_term_text(&mut document, "term_hazard", field, text, "en")
            .unwrap_or_else(|error| panic!("{error}"));
    }
    let drawn = view(&document, "en");
    let c1 = node(&drawn, "C1");
    assert_eq!(c1.name.as_deref(), Some("Hazard (ISO 26262)"));
    assert_eq!(c1.statement.as_deref(), Some("A source of harm."));
    // Nothing of the term was copied into the context.
    let file = written(&document);
    let context = &file[file.find(r#"xmi:id="C1""#).unwrap_or_else(|| panic!("C1"))..];
    let context = &context[..context.find("</argumentElement>").unwrap_or(context.len())];
    assert!(
        !context.contains("Hazard") && !context.contains("harm"),
        "{context}"
    );
}

#[test]
fn t4_only_a_context_naming_exactly_one_term_is_a_term_context() {
    let not_a_term_context = |document: &Document, id: &str| {
        let drawn = view(document, "en");
        let found = node(&drawn, id);
        assert!(found.term.is_none(), "{found:?}");
        assert!(found.name.as_deref().is_none_or(str::is_empty), "{found:?}");
    };
    // A category, two terms, the same term twice, no element.
    for referenced in ["cat", "term_odd expr_iso", "term_odd term_odd", "p"] {
        not_a_term_context(&context_naming(referenced, "<name/>"), "c");
    }
    // A Solution naming a term: evidence, not context.
    let document = case(
        r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="s" referencedArtifactElement="term_odd"><name/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="ae" source="s" target="g1"/>"#,
    );
    let drawn = view(&document, "en");
    assert_eq!(node(&drawn, "s").kind, NodeKind::Solution);
    not_a_term_context(&document, "s");
    // An href besides the term.
    let document = case(
        r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="c"><name/><referencedArtifactElement xmi:idref="term_odd"/><referencedArtifactElement href="other.sacm.xmi#t"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="ac" source="c" target="g1"/>"#,
    );
    not_a_term_context(&document, "c");
}

#[test]
fn w44_a_term_is_added_as_context_of_a_goal_and_of_a_strategy() {
    let mut document = case(
        r#"<argumentElement xmi:type="sacm:ArgumentReasoning" xmi:id="s1"><name content="Argue"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="g2"><name content="Sub"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i1" source="g2" target="g1" reasoning="s1"/>"#,
    );
    let goal_context = added(&mut document, "g1", "term_odd");
    let strategy_context = added(&mut document, "s1", "expr_iso");
    let drawn = view(&document, "en");
    for (context, of, term, identifier) in [
        (&goal_context, "g1", "term_odd", "C1"),
        (&strategy_context, "s1", "expr_iso", "C2"),
    ] {
        let found = node(&drawn, context);
        assert_eq!(found.kind, NodeKind::Context);
        assert_eq!(found.identifier, identifier);
        assert_eq!(found.term.as_ref().map(|t| t.term.as_str()), Some(term));
        assert!(
            drawn
                .edges
                .iter()
                .any(|edge| edge.kind == EdgeKind::InContextOf
                    && edge.from == of
                    && edge.to == *context)
        );
        assert_eq!(
            term_contexts(&drawn, of)
                .iter()
                .map(|node| node.id.as_str())
                .collect::<Vec<_>>(),
            [context.as_str()]
        );
        // What the file holds: an ArtifactReference in the node's package,
        // naming the term, with no text of its own.
        let element = document.get(context).unwrap_or_else(|| panic!("{context}"));
        assert_eq!(element.kind(), SacmKind::ArtifactReference);
        assert_eq!(element.parent().map(|p| p.id().as_str()), Some("p"));
        assert_eq!(
            element.references(ReferenceEnd::ReferencedArtifactElement),
            [term]
        );
        assert!(
            element
                .name()
                .and_then(|name| name.content())
                .is_none_or(str::is_empty)
        );
        assert_eq!(element.descriptions().count(), 0);
    }
    assert_eq!(term_context_refusal(&document, &drawn, "g1"), None);
}

#[test]
fn w44_is_refused_where_a_context_cannot_go_and_for_what_is_not_a_new_term() {
    let mut document = case(
        r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="sol"><name content="Tests"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="ae" source="sol" target="g1"/>"#,
    );
    // A Solution is a leaf.
    assert_eq!(refusal(&mut document, "sol", "term_odd"), Refusal::Leaf);
    let drawn = view(&document, "en");
    assert_eq!(
        term_context_refusal(&document, &drawn, "sol"),
        Some(Refusal::Leaf)
    );
    // No node of that id.
    assert_eq!(
        refusal(&mut document, "nothing", "term_odd"),
        Refusal::KindUnknown
    );
    // A category, a package, an argument element, nothing: no term.
    for term in ["cat", "tp", "g1", "nothing"] {
        assert_eq!(
            refusal(&mut document, "g1", term),
            Refusal::NotATerm,
            "{term}"
        );
    }
    // The same term again on the same node.
    added(&mut document, "g1", "term_odd");
    assert_eq!(
        refusal(&mut document, "g1", "term_odd"),
        Refusal::AlreadyTermContext
    );
    // Another term is no repeat.
    added(&mut document, "g1", "expr_iso");
}

#[test]
fn w44_a_term_context_written_strictly_reads_back_as_one() {
    let mut document = sample();
    let context = added(&mut document, "G1", "term_odd");
    let file = written(&document);
    assert!(
        file.contains(r#"referencedArtifactElement="term_odd""#),
        "{file}"
    );
    let back = read(file.as_bytes());
    let before = sacm::compare::changes(&document, &back);
    assert!(
        before.created_ids().is_empty()
            && before.changed_ids().is_empty()
            && before.deleted_ids().is_empty(),
        "{before:?}"
    );
    let drawn = view(&back, "en");
    let found = node(&drawn, &context);
    assert_eq!(found.name.as_deref(), Some("Operational design domain"));
    assert_eq!(
        found.statement.as_deref(),
        Some("The conditions under which the system is designed to operate.")
    );
    assert_eq!(view(&document, "en"), drawn);
}

#[test]
fn l9_a_term_with_a_context_is_not_removed_until_the_context_goes() {
    let mut document = sample();
    assert!(remove_term(&mut document, "term_hazard").is_err());
    let drawn = view(&document, "en");
    remove(&mut document, &drawn, "C1").unwrap_or_else(|error| panic!("{error}"));
    assert!(remove_term(&mut document, "term_hazard").is_ok());
}

#[test]
fn t4_a_term_named_with_spaces_only_is_drawn_with_its_value() {
    let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <terminologyPackage xmi:id="tp"><name content="Terms"/>
    <terminologyElement xmi:type="sacm:Term" xmi:id="t" value="ODD"><name content="  "/></terminologyElement>
  </terminologyPackage>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="g1"><name content="Safe"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="c" referencedArtifactElement="t"><name/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="ac" source="c" target="g1"/>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;
    let document = read(text.as_bytes());
    let drawn = view(&document, "en");
    assert_eq!(node(&drawn, "c").name.as_deref(), Some("ODD"));
}

#[test]
fn w44_a_term_with_no_value_is_no_term_to_add() {
    // SACM requires a value (§10.9); a tolerant read keeps a term without
    // one, which T4 does not read as a term, so it is not added.
    let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <terminologyPackage xmi:id="tp"><name content="Terms"/>
    <terminologyElement xmi:type="sacm:Term" xmi:id="t"><name content="Nameless"/></terminologyElement>
  </terminologyPackage>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="g1"><name content="Safe"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;
    let mut document = match xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Tolerant),
    ) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {error:?}"),
    };
    assert_eq!(refusal(&mut document, "g1", "t"), Refusal::NotATerm);
}
