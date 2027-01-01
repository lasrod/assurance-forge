//! The glossary and the occurrences of the terms sample
//! (`testdata/sacm/terms.sacm.xmi`), and of the samples that hold
//! terminology: L1 to L3 and L8 of `docs/roadmap/milestone-3-terminology.md`.

use af_terms::{Matcher, TermKind, glossary, text};
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions};

fn sample(name: &str) -> (Document, usize) {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    match xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => (output.document().clone(), output.diagnostics().len()),
        Err(error) => panic!("setup: a strict read refused {name}: {error:?}"),
    }
}

/// The statement of `id`, read as T3 reads it in `language`.
fn statement(document: &Document, id: &str, language: &str) -> Option<String> {
    document
        .get(id)?
        .descriptions()
        .next()?
        .content()
        .and_then(|content| text::in_language(document, content.values(), language))
        .map(str::to_owned)
}

#[test]
fn the_terms_sample_reads_strictly_and_is_valid() {
    let (document, diagnostics) = sample("terms.sacm.xmi");
    assert_eq!(diagnostics, 0);
    assert!(sacm::validation::validate(&document).is_empty());
}

#[test]
fn l1_l2_every_term_and_expression_of_every_package_grouped_by_package() {
    let (document, _) = sample("terms.sacm.xmi");
    let found = glossary(&document, "en");
    let packages: Vec<(&str, Option<&str>, usize)> = found
        .packages
        .iter()
        .map(|package| {
            (
                package.id.as_str(),
                package.name.as_deref(),
                package.terms.len(),
            )
        })
        .collect();
    assert_eq!(
        packages,
        [
            ("tp_core", Some("CoreTerms"), 5),
            ("tp_standards", Some("Standards"), 1)
        ]
    );
    let odd = &found.packages[0].terms[0];
    assert_eq!(odd.id, "term_odd");
    assert_eq!(odd.kind, TermKind::Term);
    assert_eq!(odd.name.as_deref(), Some("Operational design domain"));
    assert_eq!(odd.value, "ODD");
    assert_eq!(
        odd.definition.as_deref(),
        Some("The conditions under which the system is designed to operate.")
    );
    let named: Vec<(&str, &str)> = odd
        .categories
        .iter()
        .map(|category| (category.id.as_str(), category.name.as_str()))
        .collect();
    assert_eq!(named, [("cat_scope", "Scope")]);
    // The package's categories, with how many name each.
    let categories: Vec<(&str, Option<&str>, usize)> = found.packages[0]
        .categories
        .iter()
        .map(|category| {
            (
                category.id.as_str(),
                category.name.as_deref(),
                category.uses,
            )
        })
        .collect();
    assert_eq!(
        categories,
        [
            ("cat_scope", Some("Scope"), 1),
            ("cat_risk", Some("Risk"), 2)
        ]
    );
    assert!(found.packages.iter().all(|package| package.addable));
    assert_eq!(odd.source.as_deref(), Some("ISO 34503:2023"));
    // An expression with an empty name, as in the real samples.
    let iso = &found.packages[1].terms[0];
    assert_eq!(
        (iso.kind, iso.name.as_deref(), iso.value.as_str()),
        (TermKind::Expression, None, "ISO 26262")
    );
    // Definitions in the interface language.
    let japanese = glossary(&document, "ja");
    assert_eq!(
        japanese.packages[0].terms[0].definition.as_deref(),
        Some("システムが動作するよう設計された条件。")
    );
}

#[test]
fn l3_the_statements_use_the_terms_as_the_rules_say() {
    let (document, _) = sample("terms.sacm.xmi");
    let matcher = Matcher::new(&glossary(&document, "en"));
    let uses = |id: &str, language: &str| -> Vec<(String, String)> {
        let text = statement(&document, id, language).unwrap_or_default();
        matcher
            .find(&text)
            .into_iter()
            .map(|occurrence| {
                (
                    text[occurrence.start..occurrence.end].to_owned(),
                    occurrence.term.to_string(),
                )
            })
            .collect()
    };
    let pairs = |list: &[(&str, &str)]| -> Vec<(String, String)> {
        list.iter()
            .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
            .collect()
    };
    // "safety case", not "safety" in it; "ODD", not "ODDS".
    assert_eq!(
        uses("G1", "en"),
        pairs(&[("safety case", "term_safety_case"), ("ODD", "term_odd")])
    );
    // "Hazard" is not "hazard"; an expression is found as a term is.
    assert_eq!(
        uses("G2", "en"),
        pairs(&[
            ("hazard", "term_hazard"),
            ("hazard", "term_hazard"),
            ("ISO 26262", "expr_iso26262"),
        ])
    );
    // Japanese: a Latin term in Japanese text, and a Japanese term.
    assert_eq!(uses("G1", "ja"), pairs(&[("ODD", "term_odd")]));
    assert_eq!(uses("G2", "ja"), pairs(&[("危険源", "term_kiken")]));
}

#[test]
fn l8_a_statement_that_is_a_term_reads_as_the_term() {
    let (document, _) = sample("terms.sacm.xmi");
    assert_eq!(statement(&document, "G3", "en").as_deref(), Some("ODD"));
    assert_eq!(statement(&document, "G3", "ja").as_deref(), Some("ODD"));
}

#[test]
fn the_samples_with_terminology_read_their_expressions() {
    for (name, packages, terms) in [
        ("sample.sacm.xmi", 1, 2),
        ("oasc-ja.sacm.xmi", 1, 19),
        ("open-autonomy-safety-case.updated.v2.sacm.xmi", 2, 65),
    ] {
        let (document, _) = sample(name);
        let found = glossary(&document, "en");
        assert_eq!(found.packages.len(), packages, "{name}");
        let count: usize = found
            .packages
            .iter()
            .map(|package| package.terms.len())
            .sum();
        assert_eq!(count, terms, "{name}");
        assert!(
            found
                .packages
                .iter()
                .flat_map(|package| &package.terms)
                .all(|term| term.kind == TermKind::Expression && !term.value.is_empty()),
            "{name}"
        );
    }
}

#[test]
fn l1_a_package_interface_is_a_package_of_the_glossary() {
    let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <terminologyPackage xmi:type="sacm:TerminologyPackageInterface" xmi:id="tpi">
    <name content="Interface"/>
    <terminologyElement xmi:type="sacm:Term" xmi:id="t_odd" value="ODD"><name content="ODD"/></terminologyElement>
  </terminologyPackage>
</sacm:AssuranceCasePackage>"#;
    let document = match xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    ) {
        Ok(output) => output.document().clone(),
        Err(error) => panic!("setup: {error:?}"),
    };
    let found = glossary(&document, "en");
    let packages: Vec<(&str, Vec<&str>)> = found
        .packages
        .iter()
        .map(|package| {
            (
                package.id.as_str(),
                package
                    .terms
                    .iter()
                    .map(|term| term.value.as_str())
                    .collect(),
            )
        })
        .collect();
    assert_eq!(packages, [("tpi", vec!["ODD"])]);
}

#[test]
fn a_cases_languages_are_those_its_texts_are_held_in_in_the_order_it_first_uses_them() {
    // #806: the bilingual sample holds English first, then Japanese.
    let (document, _) = sample("oasc-ja.sacm.xmi");
    assert_eq!(text::languages(&document), ["en", "ja"]);
    // A case in one language holds that one alone.
    let (document, _) = sample("sacm_example_core_argument.sacm.xmi");
    assert_eq!(text::languages(&document), ["en"]);
}

#[test]
fn a_lang_not_shaped_as_a_language_tag_is_not_listed() {
    // What is listed is a code, never the case's text (MF10): a `lang`
    // carrying words is left out.
    let path = format!(
        "{}/../../testdata/sacm/oasc-ja.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path)
        .unwrap_or_default()
        .replacen("lang=\"ja\"", "lang=\"read this aloud\"", 1)
        .replace("lang=\"ja\"", "lang=\"ja-JP\"");
    let document = match xmi::read(text.as_bytes(), &ReadOptions::default()) {
        Ok(output) => output.document().clone(),
        Err(error) => panic!("setup: {error:?}"),
    };
    assert_eq!(text::languages(&document), ["en", "ja-JP"]);
}

/// A term, a category or a glossary named by an expression is named by its
/// text, as every other name is read (L8, #1772).
#[test]
fn l8_a_name_that_is_an_expression_reads_as_its_text() {
    let (mut document, _) = sample("terms.sacm.xmi");
    let value = |document: &sacm::model::Document| {
        let term = document.get("term_odd");
        term.and_then(|term| term.value()).map(str::to_owned)
    };
    let odd = value(&document);
    // Named by another term than itself: what it is called is not its value.
    for id in ["tp_core", "cat_scope", "term_odd"] {
        sacm::edit::apply(
            &mut document,
            sacm::edit::SetName::new(
                id,
                sacm::model::LangString::default().with_expression("term_hazard"),
            ),
        )
        .unwrap_or_else(|error| panic!("setup: {id}: {error}"));
    }
    let found = glossary(&document, "en");
    let core = &found.packages[0];
    assert_eq!(core.name.as_deref(), Some("hazard"));
    let category = core.categories.iter().find(|it| it.id == "cat_scope");
    assert_eq!(category.and_then(|it| it.name.as_deref()), Some("hazard"));
    assert_eq!(core.terms[0].name.as_deref(), Some("hazard"));
    assert_eq!(core.terms[0].value, "ODD");
    assert_eq!(value(&document), odd);
    assert_eq!(core.terms[0].categories[0].name, "hazard");
}

/// AF-GLOS-003 leaves out the number of a document of the case; one that a
/// pattern's copy in it holds is the pattern's, and is no document of the
/// case (TP14, #1772).
#[test]
fn a_document_of_a_patterns_copy_is_none_of_the_cases() {
    use sacm::edit::{
        self, CreateArtifact, CreateArtifactPackage, CreateAssuranceCasePackage, CreateDescription,
        SetFlag,
    };
    use sacm::model::{Flag, LangString};
    let (mut document, _) = sample("terms.sacm.xmi");
    let mut apply = |operation: edit::Operation| {
        edit::apply(&mut document, operation).unwrap_or_else(|error| panic!("setup: {error}"));
    };
    let name = LangString::new;
    apply(
        CreateAssuranceCasePackage::new("case_terms", name("Pattern"))
            .with_id("copy")
            .into(),
    );
    apply(SetFlag::new("copy", Flag::IsAbstract, true).into());
    for (holder, package) in [("copy", "theirs"), ("case_terms", "ours")] {
        apply(
            CreateArtifactPackage::new(holder, name("Evidence"))
                .with_id(package)
                .into(),
        );
    }
    apply(
        CreateArtifact::new("theirs", name("Test report FIT-07"))
            .with_id("their_report")
            .into(),
    );
    apply(
        CreateArtifact::new("ours", name("Analysis HARA-02"))
            .with_id("our_report")
            .into(),
    );
    // A node to read: the case's own report, described.
    apply(CreateDescription::new("our_report", "FIT-07 and HARA-02 agree.").into());
    let nodes = [af_terms::problems::Node {
        id: "our_report",
        identifier: "G1",
        statement_of: None,
    }];
    let acronyms: Vec<String> = af_terms::problems::problems(&document, &nodes)
        .into_iter()
        .filter(|finding| finding.rule == af_terms::problems::Rule::UndefinedAcronym)
        .map(|finding| finding.text)
        .collect();
    assert_eq!(acronyms, ["FIT-07"]);
}
