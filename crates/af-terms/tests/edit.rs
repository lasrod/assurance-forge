//! Changing the glossary of the terms sample (`testdata/sacm/terms.sacm.xmi`):
//! W40 to W43, W110 and W111 of `docs/standards/sacm-gsn-mapping.md`, and L9 of
//! `docs/roadmap/milestone-3-terminology.md`. Each change is checked to
//! write strictly, read back as made and leave the file valid.

use af_terms::edit::{
    Place, Refusal, TermError, TermField, Use, add_category, add_glossary, add_term,
    remove_category, remove_term, set_category_name, set_glossary_name, set_term_categories,
    set_term_text, uses,
};
use af_terms::{Glossary, TermKind, glossary};
use sacm::model::{Document, ElementKind, ReferenceEnd};
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

fn read(bytes: &[u8]) -> Document {
    match xmi::read(bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => {
            assert!(
                output.diagnostics().is_empty(),
                "{:?}",
                output.diagnostics()
            );
            output.document().clone()
        }
        Err(error) => panic!("a strict read refused it: {error:?}"),
    }
}

fn sample(name: &str) -> Document {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    read(&bytes)
}

/// The document written strictly and read back, checked valid.
fn strict(document: &Document) -> Document {
    let written = xmi::write(document, &WriteOptions::default().with_mode(Mode::Strict))
        .unwrap_or_else(|error| panic!("a strict write refused it: {error:?}"));
    let back = read(written.as_bytes());
    assert!(sacm::validation::validate(&back).is_empty());
    back
}

fn refusal<T: std::fmt::Debug>(result: Result<T, TermError>) -> Refusal {
    match result {
        Err(TermError::Refused(refusal)) => refusal,
        other => panic!("expected a refusal, got {other:?}"),
    }
}

fn place(package: Option<&str>) -> Place<'_> {
    Place {
        package,
        new_package_name: "Glossary",
        new_package_language: None,
    }
}

fn term<'a>(glossary: &'a Glossary, id: &str) -> &'a af_terms::Term {
    glossary
        .packages
        .iter()
        .flat_map(|package| &package.terms)
        .find(|term| term.id == id)
        .unwrap_or_else(|| panic!("no term {id}"))
}

#[test]
fn w40_a_term_is_added_to_the_package_chosen_as_a_term() {
    let mut document = sample("terms.sacm.xmi");
    let made = add_term(
        &mut document,
        place(Some("tp_standards")),
        " Fault ",
        " fault ",
        None,
        &[],
    )
    .expect("added");
    let back = strict(&document);
    let found = glossary(&back, "en");
    let added = term(&found, &made.element);
    assert_eq!(added.kind, TermKind::Term);
    // Held without the space around it.
    assert_eq!(
        (added.name.as_deref(), added.value.as_str()),
        (Some("Fault"), "fault")
    );
    assert_eq!(
        found.packages[1].terms.last().map(|t| t.id.as_str()),
        Some(made.element.as_str())
    );
    // No name: none is written, and the term is shown by its text (L2).
    let unnamed = add_term(
        &mut document,
        place(Some("tp_core")),
        "",
        "SOTIF",
        None,
        &[],
    )
    .expect("added");
    assert_eq!(
        term(&glossary(&strict(&document), "en"), &unnamed.element).name,
        None
    );
}

#[test]
fn w40_a_term_is_added_in_its_categories_in_the_same_step() {
    let mut document = sample("terms.sacm.xmi");
    let categories = ["cat_risk", "cat_scope", "cat_risk"].map(str::to_owned);
    let definition = af_terms::edit::Definition {
        text: "An abnormal condition.",
        language: "en",
    };
    let made = add_term(
        &mut document,
        place(Some("tp_core")),
        "",
        "fault",
        Some(definition),
        &categories,
    )
    .expect("added");
    let found = glossary(&strict(&document), "en");
    let added = term(&found, &made.element);
    let named: Vec<&str> = added.categories.iter().map(|c| c.id.as_str()).collect();
    // In the order given, each once.
    assert_eq!(named, ["cat_risk", "cat_scope"]);
    assert_eq!(added.definition.as_deref(), Some("An abnormal condition."));

    // No category, a term or an id the file does not have: nothing is added.
    for wrong in ["term_odd", "gone"] {
        let mut document = sample("terms.sacm.xmi");
        let categories = ["cat_risk", wrong].map(str::to_owned);
        assert_eq!(
            refusal(add_term(
                &mut document,
                place(Some("tp_core")),
                "",
                "fault",
                None,
                &categories
            )),
            Refusal::NotACategory
        );
        assert_eq!(document, sample("terms.sacm.xmi"));
    }
}

#[test]
fn a_term_goes_in_no_category_of_a_patterns_copy() {
    use sacm::edit;
    let mut document = sample("terms.sacm.xmi");
    let case = document
        .roots()
        .find(|root| root.kind() == ElementKind::AssuranceCasePackage)
        .map(|root| root.id().clone())
        .expect("a case");
    let name = sacm::model::LangString::new;
    // A pattern's copy is an abstract package in the case (TP5).
    let copy = edit::CreateAssuranceCasePackage::new(case, name("Copy")).with_id("copy");
    edit::apply(&mut document, copy).expect("a package");
    let of_copy = edit::CreateTerminologyPackage::new("copy", name("Its own")).with_id("tp_copy");
    edit::apply(&mut document, of_copy).expect("a glossary");
    let category = edit::CreateCategory::new("tp_copy", name("Method")).with_id("cat_copy");
    edit::apply(&mut document, category).expect("a category");
    let is_abstract = edit::SetFlag::new("copy", sacm::model::Flag::IsAbstract, true);
    edit::apply(&mut document, is_abstract).expect("a pattern's");
    let before = document.clone();
    let categories = ["cat_copy".to_owned()];
    assert_eq!(
        refusal(add_term(
            &mut document,
            place(Some("tp_core")),
            "",
            "fault",
            None,
            &categories
        )),
        Refusal::InPatternPackage
    );
    assert_eq!(
        refusal(set_term_categories(&mut document, "term_odd", &categories)),
        Refusal::InPatternPackage
    );
    assert_eq!(document, before);
}

#[test]
fn w40_the_package_is_the_one_the_file_has_or_a_new_one_or_asked_for() {
    // Several packages and none chosen: asked for (L1).
    let mut document = sample("terms.sacm.xmi");
    assert_eq!(
        refusal(add_term(&mut document, place(None), "", "fault", None, &[])),
        Refusal::ChoosePackage
    );
    // An interface, or anything else, is no place for one.
    assert_eq!(
        refusal(add_term(
            &mut document,
            place(Some("G1")),
            "",
            "fault",
            None,
            &[]
        )),
        Refusal::NotAPackage
    );
    assert_eq!(
        refusal(add_term(
            &mut document,
            place(Some("tp_core")),
            "",
            "  ",
            None,
            &[]
        )),
        Refusal::TextEmpty
    );
    // Written as another term is, an expression's text included: refused.
    assert_eq!(
        refusal(add_term(
            &mut document,
            place(Some("tp_core")),
            "",
            "ISO 26262",
            None,
            &[]
        )),
        Refusal::TextTaken
    );
    assert_eq!(document, sample("terms.sacm.xmi"));

    // One package: it.
    let mut one = sample("acps.sacm.xmi");
    let first = add_term(&mut one, place(None), "", "fault", None, &[]).expect("added");
    let made = one
        .get(first.element.as_str())
        .and_then(|term| term.parent())
        .expect("held");
    assert_eq!(made.kind(), ElementKind::TerminologyPackage);
    // In the file's assurance case package, named as the interface says.
    assert_eq!(
        made.parent().map(|case| case.kind()),
        Some(ElementKind::AssuranceCasePackage)
    );
    assert_eq!(
        made.name().and_then(|name| name.content()),
        Some("Glossary")
    );
    // The next goes into the one made.
    let second = add_term(&mut one, place(None), "", "hazard", None, &[]).expect("added");
    let back = strict(&one);
    let found = glossary(&back, "en");
    assert_eq!(found.packages.len(), 1);
    let ids: Vec<&str> = found.packages[0]
        .terms
        .iter()
        .map(|t| t.id.as_str())
        .collect();
    assert_eq!(ids, [first.element.as_str(), second.element.as_str()]);
}

#[test]
fn w41_a_terms_texts_are_set_and_read_back_as_set() {
    let mut document = sample("terms.sacm.xmi");
    let set = |document: &mut Document, field, text: &str, language: &str| {
        set_term_text(document, "term_hazard", field, text, language).expect("set")
    };
    // Held without the space around it, as an add holds it.
    assert!(set(&mut document, TermField::Name, " Hazard source ", "en").is_some());
    assert!(set(&mut document, TermField::Text, " hazards ", "en").is_some());
    assert!(
        set(
            &mut document,
            TermField::Definition,
            "A source of harm.",
            "en"
        )
        .is_some()
    );
    assert!(set(&mut document, TermField::Source, "ISO 26262-1", "en").is_some());
    // Set to what it is: nothing changes.
    assert!(set(&mut document, TermField::Text, "hazards", "en").is_none());
    let back = strict(&document);
    let hazard = term(&glossary(&back, "en"), "term_hazard").clone();
    assert_eq!(hazard.name.as_deref(), Some("Hazard source"));
    assert_eq!(hazard.value, "hazards");
    assert_eq!(hazard.definition.as_deref(), Some("A source of harm."));
    assert_eq!(hazard.source.as_deref(), Some("ISO 26262-1"));
    // The Japanese definition is the one set in Japanese; the English stays.
    assert!(set(&mut document, TermField::Definition, "危害の源。", "ja").is_some());
    let back = strict(&document);
    assert_eq!(
        term(&glossary(&back, "ja"), "term_hazard")
            .definition
            .as_deref(),
        Some("危害の源。")
    );
    assert_eq!(
        term(&glossary(&back, "en"), "term_hazard")
            .definition
            .as_deref(),
        Some("A source of harm.")
    );
    // An empty source removes it.
    assert!(set(&mut document, TermField::Source, "", "en").is_some());
    assert_eq!(
        term(&glossary(&strict(&document), "en"), "term_hazard").source,
        None
    );
    // A definition where there was none makes a description.
    let mut bare = sample("terms.sacm.xmi");
    set_term_text(
        &mut bare,
        "expr_iso26262",
        TermField::Definition,
        "Road vehicles: functional safety.",
        "en",
    )
    .expect("set");
    assert_eq!(
        term(&glossary(&strict(&bare), "en"), "expr_iso26262")
            .definition
            .as_deref(),
        Some("Road vehicles: functional safety.")
    );
    // #1307: a definition cleared in one language leaves the other; cleared
    // in its last, the description goes, leaving no empty value.
    assert!(set(&mut document, TermField::Definition, "", "en").is_some());
    let back = strict(&document);
    assert_eq!(
        term(&glossary(&back, "ja"), "term_hazard")
            .definition
            .as_deref(),
        Some("危害の源。")
    );
    assert!(set(&mut document, TermField::Definition, "", "ja").is_some());
    let back = strict(&document);
    assert_eq!(term(&glossary(&back, "en"), "term_hazard").definition, None);
    assert!(
        back.get("term_hazard")
            .is_some_and(|hazard| hazard.descriptions().next().is_none())
    );
}

#[test]
fn w41_what_cannot_be_set_is_refused_and_nothing_changes() {
    let mut document = sample("terms.sacm.xmi");
    let original = document.clone();
    let mut refused =
        |id: &str, field, text: &str| refusal(set_term_text(&mut document, id, field, text, "en"));
    assert_eq!(
        refused("term_hazard", TermField::Text, " "),
        Refusal::TextEmpty
    );
    assert_eq!(
        refused("term_hazard", TermField::Text, "ODD"),
        Refusal::TextTaken
    );
    assert_eq!(
        refused("expr_iso26262", TermField::Source, "ISO"),
        Refusal::NoSource
    );
    assert_eq!(refused("G1", TermField::Name, "x"), Refusal::NotATerm);
    assert_eq!(
        refused("cat_scope", TermField::Name, "x"),
        Refusal::NotATerm
    );
    assert_eq!(document, original);
}

#[test]
fn w41_a_terms_categories_are_set_in_order_each_once() {
    let mut document = sample("terms.sacm.xmi");
    let categories = [
        "cat_risk".to_owned(),
        "cat_scope".to_owned(),
        "cat_risk".to_owned(),
    ];
    assert!(
        set_term_categories(&mut document, "term_safety", &categories)
            .expect("set")
            .is_some()
    );
    let back = strict(&document);
    let safety = term(&glossary(&back, "en"), "term_safety").clone();
    let ids: Vec<&str> = safety
        .categories
        .iter()
        .map(|category| category.id.as_str())
        .collect();
    assert_eq!(ids, ["cat_risk", "cat_scope"]);
    assert!(
        set_term_categories(&mut document, "term_safety", &categories[..2])
            .expect("set")
            .is_none()
    );
    assert!(
        set_term_categories(&mut document, "term_safety", &[])
            .expect("set")
            .is_some()
    );
    assert!(
        term(&glossary(&strict(&document), "en"), "term_safety")
            .categories
            .is_empty()
    );
    assert_eq!(
        refusal(set_term_categories(
            &mut document,
            "term_safety",
            &["term_odd".to_owned()]
        )),
        Refusal::NotACategory
    );

    // An id the term names already, which names no category of the file, is
    // kept: the term's categories can still be changed.
    let path = format!(
        "{}/../../testdata/sacm/terms.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).expect("setup").replace(
        r#"category="cat_scope""#,
        r#"category="cat_scope cat_gone""#,
    );
    let output = xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Tolerant),
    )
    .unwrap_or_else(|error| panic!("setup: a tolerant read refused it: {error:?}"));
    let mut dangling = output.document().clone();
    let odd = dangling.get("term_odd").expect("setup");
    assert_eq!(
        odd.references(ReferenceEnd::Category).len(),
        2,
        "setup: the dangling id is kept"
    );
    let both = [
        "cat_scope".to_owned(),
        "cat_gone".to_owned(),
        "cat_risk".to_owned(),
    ];
    assert!(
        set_term_categories(&mut dangling, "term_odd", &both)
            .expect("set")
            .is_some()
    );
    assert_eq!(
        refusal(set_term_categories(
            &mut dangling,
            "term_odd",
            &["cat_other".to_owned()]
        )),
        Refusal::NotACategory
    );
}

/// Each glossary's name and its language, in document order.
fn glossary_names(document: &Document) -> Vec<(String, Option<String>)> {
    document
        .elements()
        .filter(|element| element.kind() == ElementKind::TerminologyPackage)
        .map(|element| {
            let name = element.name().cloned().unwrap_or_default();
            (
                name.content().unwrap_or_default().to_owned(),
                name.lang().map(str::to_owned),
            )
        })
        .collect()
}

#[test]
fn w110_a_glossary_is_added_empty_beside_the_others_and_takes_terms() {
    let mut document = sample("terms.sacm.xmi");
    let before = glossary_names(&document);
    let made = add_glossary(&mut document, " 規格 ", Some("ja")).expect("added");
    let mut expected = before.clone();
    expected.push(("規格".to_owned(), Some("ja".to_owned())));
    let back = strict(&document);
    assert_eq!(glossary_names(&back), expected);
    let element = back.get(made.element.as_str()).expect("made");
    assert_eq!(
        element.parent().map(|parent| parent.kind()),
        Some(ElementKind::AssuranceCasePackage)
    );
    assert_eq!(element.children().count(), 0);
    // A term goes in it, by its id.
    let term = add_term(
        &mut document,
        place(Some(&made.element)),
        "",
        "SOTIF",
        None,
        &[],
    )
    .expect("a term in it");
    let found = glossary(&strict(&document), "en");
    let held = found
        .packages
        .iter()
        .find(|package| package.id == made.element)
        .expect("listed");
    assert_eq!(
        held.terms.iter().map(|t| &t.id).collect::<Vec<_>>(),
        [&term.element]
    );
    // With no language chosen, English, as W40 names the first (W16).
    add_glossary(&mut document, "Standards of the plant", None).expect("added");
    assert_eq!(
        glossary_names(&document).last(),
        Some(&("Standards of the plant".to_owned(), Some("en".to_owned())))
    );
}

#[test]
fn w110_w111_a_glossary_name_is_given_and_no_others() {
    let mut document = sample("terms.sacm.xmi");
    let names = glossary_names(&document);
    let (first, second) = (names[0].0.clone(), names[1].0.clone());
    let before = strict(&document);
    assert_eq!(
        refusal(add_glossary(&mut document, "  ", None)),
        Refusal::GlossaryNameEmpty
    );
    assert_eq!(
        refusal(add_glossary(&mut document, &format!(" {second} "), None)),
        Refusal::GlossaryNameTaken
    );
    assert_eq!(
        refusal(set_glossary_name(&mut document, "tp_core", " ", None)),
        Refusal::GlossaryNameEmpty
    );
    assert_eq!(
        refusal(set_glossary_name(&mut document, "tp_core", &second, None)),
        Refusal::GlossaryNameTaken
    );
    for not in ["cat_scope", "G1", "nothing"] {
        assert_eq!(
            refusal(set_glossary_name(&mut document, not, "Terms", None)),
            Refusal::NotAPackage,
            "{not}"
        );
    }
    assert!(strict(&document) == before, "a refusal changes nothing");
    // Its own name is not another's.
    assert!(
        set_glossary_name(&mut document, "tp_core", &first, None)
            .expect("kept")
            .is_none()
    );
    assert_eq!(Refusal::GlossaryNameTaken.code(), "AF-TERM-013");
    assert_eq!(Refusal::GlossaryNameEmpty.code(), "AF-TERM-014");
}

#[test]
fn w111_of_two_glossaries_a_file_names_alike_each_keeps_its_name_or_moves_its_language() {
    let path = format!(
        "{}/../../testdata/sacm/terms.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).expect("setup");
    let mut document = read(text.replace("\"Standards\"", "\"CoreTerms\"").as_bytes());
    let names = glossary_names(&document);
    assert_eq!(names[0].0, names[1].0, "two alike");
    assert!(
        set_glossary_name(&mut document, "tp_core", "CoreTerms", None)
            .expect("its own name")
            .is_none()
    );
    set_glossary_name(&mut document, "tp_core", "CoreTerms", Some("ja")).expect("its language");
    let after = glossary_names(&strict(&document));
    assert_eq!(after[0], ("CoreTerms".to_owned(), Some("ja".to_owned())));
    assert_eq!(after[1], names[1]);
}

#[test]
fn w111_a_glossary_is_renamed_and_its_language_kept_unless_chosen() {
    let mut document = sample("terms.sacm.xmi");
    let held = glossary_names(&document)[0].1.clone();
    let change = set_glossary_name(&mut document, "tp_core", " Core words ", None)
        .expect("set")
        .expect("changed");
    assert_eq!(change.changed_ids().len(), 1);
    assert_eq!(
        glossary_names(&strict(&document))[0],
        ("Core words".to_owned(), held)
    );
    set_glossary_name(&mut document, "tp_core", "基本用語", Some("ja")).expect("set");
    set_glossary_name(&mut document, "tp_core", "基礎用語", None).expect("set");
    assert_eq!(
        glossary_names(&strict(&document))[0],
        ("基礎用語".to_owned(), Some("ja".to_owned()))
    );
}

#[test]
fn w42_a_category_is_added_and_renamed_its_name_once_in_its_package() {
    let mut document = sample("terms.sacm.xmi");
    let made =
        add_category(&mut document, place(Some("tp_core")), " Method ", None).expect("added");
    let back = strict(&document);
    let found = glossary(&back, "en");
    let names: Vec<Option<&str>> = found.packages[0]
        .categories
        .iter()
        .map(|c| c.name.as_deref())
        .collect();
    assert_eq!(names, [Some("Scope"), Some("Risk"), Some("Method")]);
    assert_eq!(
        refusal(add_category(
            &mut document,
            place(Some("tp_core")),
            "Risk",
            None
        )),
        Refusal::CategoryNameTaken
    );
    assert_eq!(
        refusal(add_category(
            &mut document,
            place(Some("tp_core")),
            " ",
            None
        )),
        Refusal::CategoryNameEmpty
    );
    // Another package may have a category of that name.
    add_category(&mut document, place(Some("tp_standards")), "Risk", None).expect("added");
    assert!(
        set_category_name(&mut document, &made.element, "Methods", None)
            .expect("set")
            .is_some()
    );
    assert!(
        set_category_name(&mut document, &made.element, "Methods", None)
            .expect("set")
            .is_none()
    );
    assert_eq!(
        refusal(set_category_name(
            &mut document,
            &made.element,
            "Scope",
            None
        )),
        Refusal::CategoryNameTaken
    );
    assert_eq!(
        refusal(set_category_name(&mut document, "term_odd", "x", None)),
        Refusal::NotACategory
    );
    // A term names it by its new name.
    set_term_categories(
        &mut document,
        "term_odd",
        std::slice::from_ref(&made.element),
    )
    .expect("set");
    let back = strict(&document);
    assert_eq!(
        term(&glossary(&back, "en"), "term_odd").categories[0].name,
        "Methods"
    );
}

#[test]
fn l9_what_refers_to_a_term_or_a_category_is_found() {
    let document = sample("terms.sacm.xmi");
    // G3's statement is the term: a use by G3, not by its description.
    assert_eq!(
        uses(&document, "term_odd"),
        [Use {
            element: "G3".to_owned(),
            end: ReferenceEnd::Expression,
            in_description: true,
        }]
    );
    assert!(uses(&document, "term_safety").is_empty());
    let named =
        |id: &str| -> Vec<String> { uses(&document, id).into_iter().map(|u| u.element).collect() };
    assert_eq!(named("cat_risk"), ["term_hazard", "term_kiken"]);
    assert_eq!(named("cat_scope"), ["term_odd"]);
}

#[test]
fn w43_a_term_or_a_category_is_removed_only_when_nothing_refers_to_it() {
    let mut document = sample("terms.sacm.xmi");
    let original = document.clone();
    assert_eq!(
        refusal(remove_term(&mut document, "term_odd")),
        Refusal::InUse
    );
    assert_eq!(
        refusal(remove_category(&mut document, "cat_risk")),
        Refusal::InUse
    );
    assert_eq!(
        refusal(remove_term(&mut document, "cat_risk")),
        Refusal::NotATerm
    );
    assert_eq!(
        refusal(remove_category(&mut document, "term_safety")),
        Refusal::NotACategory
    );
    assert_eq!(document, original);
    // The term goes with its definition.
    let removed = remove_term(&mut document, "term_safety").expect("removed");
    assert!(
        removed
            .deleted_ids()
            .iter()
            .any(|id| id.as_str() == "d_term_safety")
    );
    // Once no term names it, the category goes.
    set_term_categories(&mut document, "term_odd", &[]).expect("set");
    remove_category(&mut document, "cat_scope").expect("removed");
    let back = strict(&document);
    let found = glossary(&back, "en");
    assert!(
        found.packages[0]
            .terms
            .iter()
            .all(|t| t.id != "term_safety")
    );
    let categories: Vec<&str> = found.packages[0]
        .categories
        .iter()
        .map(|c| c.id.as_str())
        .collect();
    assert_eq!(categories, ["cat_risk"]);
}

/// The terms sample, with `metadata` at the top of the file, under
/// `xmi:XMI`.
fn sample_with_metadata(metadata: &str) -> Document {
    let path = format!(
        "{}/../../testdata/sacm/terms.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("setup: {error}"));
    let root = text
        .find("<sacm:")
        .unwrap_or_else(|| panic!("setup: no root"));
    read(
        format!(
            r#"<xmi:XMI xmlns:xmi="http://www.omg.org/spec/XMI/20131001">{metadata}{}</xmi:XMI>"#,
            &text[root..]
        )
        .as_bytes(),
    )
}

#[test]
fn w43_what_xmi_metadata_names_is_not_removed() {
    // #799: libSACM refuses to leave metadata naming nothing (LIB-EDIT-026),
    // so the removal is refused with a code of its own, and the metadata is
    // not changed. The term's definition goes with it, so metadata naming
    // that refuses it too; a category the same.
    for (element, attribute) in [
        ("xmi:Add", "addition"),
        ("xmi:Difference", "container"),
        ("xmi:Replace", "replacement"),
    ] {
        for named in ["term_safety", "d_term_safety"] {
            let mut document =
                sample_with_metadata(&format!(r#"<{element} {attribute}="{named}"/>"#));
            let original = document.clone();
            assert_eq!(
                refusal(remove_term(&mut document, "term_safety")),
                Refusal::NamedByMetadata,
                "{named} named by {element}"
            );
            assert_eq!(document, original);
        }
        let mut document =
            sample_with_metadata(&format!(r#"<{element} {attribute}="cat_scope"/>"#));
        set_term_categories(&mut document, "term_odd", &[]).expect("set");
        let original = document.clone();
        assert_eq!(
            refusal(remove_category(&mut document, "cat_scope")),
            Refusal::NamedByMetadata
        );
        assert_eq!(document, original);
    }
    assert_eq!(Refusal::NamedByMetadata.code(), "AF-TERM-012");
    // Metadata naming another term refuses nothing.
    let mut document = sample_with_metadata(r#"<xmi:Add addition="term_odd"/>"#);
    remove_term(&mut document, "term_safety").expect("removed");
    assert!(!document.contains("term_safety"));
}
