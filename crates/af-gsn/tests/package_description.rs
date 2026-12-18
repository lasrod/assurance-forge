//! The description of a module, a contract module and the case set (W102,
//! #1358), as a node's statement is written (W17, LG1): the value in the
//! language chosen, made, written into or added beside the others; an
//! emptied last value removes the description (#1307). Each refusal leaves
//! the document as it was, and every change is written and read back
//! strictly.

use af_gsn::commands::{
    AddError, Refusal, TextSet, describable, package_description_values, set_package_description,
};
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

/// A case of a module with no description, a module of modules holding
/// one, a contract module described in English, an interface, and a
/// pattern's copy holding a module.
const CASE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Brakes"/>
  <description xmi:id="d_case"><content><value lang="en" content="The braking system."/><value lang="ja" content="制動システム。"/></content></description>
  <argumentPackage xmi:id="vehicle"><name content="Vehicle"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    <argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="api_vehicle" implements="vehicle"><name content="VehicleInterface"/></argumentElement>
  </argumentPackage>
  <argumentPackage xmi:id="platform"><name content="Platform"/>
    <argumentElement xmi:type="sacm:ArgumentPackage" xmi:id="sensors"><name content="Sensors"/>
      <argumentElement xmi:type="sacm:Claim" xmi:id="G2"><name content="G2"/></argumentElement>
    </argumentElement>
  </argumentPackage>
  <argumentPackage xmi:type="sacm:ArgumentPackageBinding" xmi:id="contract" participantPackage="api_vehicle">
    <name content="Contract"/>
    <description xmi:id="d_contract"><content><value lang="en" content="How braking supports the vehicle."/></content></description>
  </argumentPackage>
  <assuranceCasePackage xmi:id="copy" isAbstract="true"><name content="Hazard pattern"/>
    <argumentPackage xmi:id="copied"><name content="Copied"/></argumentPackage>
  </assuranceCasePackage>
</sacm:AssuranceCasePackage>"#;

fn strict(text: &str) -> Document {
    let read = xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    )
    .unwrap_or_else(|error| panic!("a strict read refused it: {error:?}"));
    assert!(read.diagnostics().is_empty(), "{:?}", read.diagnostics());
    read.document().clone()
}

fn written(document: &Document) -> String {
    xmi::write(document, &WriteOptions::default()).expect("written")
}

/// Written and read back strictly: what the next session opens.
fn reread(document: &Document) -> Document {
    strict(&written(document))
}

/// The description's values of `id`, each `(lang, text)`.
fn values(document: &Document, id: &str) -> Vec<(Option<String>, String)> {
    package_description_values(document, id)
        .iter()
        .map(|value| {
            (
                value.lang().map(str::to_owned),
                value.content().unwrap_or_default().to_owned(),
            )
        })
        .collect()
}

fn pair(lang: &str, text: &str) -> (Option<String>, String) {
    (Some(lang.to_owned()), text.to_owned())
}

fn refused(result: Result<TextSet, AddError>) -> Refusal {
    match result {
        Err(AddError::Refused(refusal)) => refusal,
        other => panic!("not refused: {other:?}"),
    }
}

/// A module with no description is given one, its value tagged with the
/// language; the second language is then added beside it, the English
/// kept, and both read back.
#[test]
fn w102_a_module_without_a_description_is_given_one_in_each_language() {
    let mut document = strict(CASE);
    assert!(values(&document, "vehicle").is_empty());
    let set =
        set_package_description(&mut document, "vehicle", "The vehicle.", "en").expect("described");
    assert!(matches!(set, TextSet::Changed(_)));
    set_package_description(&mut document, "vehicle", "車両。", "ja").expect("in Japanese");
    let document = reread(&document);
    assert_eq!(
        values(&document, "vehicle"),
        [pair("en", "The vehicle."), pair("ja", "車両。")]
    );
    // One description: the second language written into the same one.
    assert_eq!(
        document
            .get("vehicle")
            .map(|module| module.descriptions().count()),
        Some(1)
    );
}

/// A contract module's and a module of modules' description are set as a
/// module's is, and so is one inside a module of modules.
#[test]
fn w102_a_contract_module_and_a_module_of_modules_are_described() {
    let mut document = strict(CASE);
    set_package_description(
        &mut document,
        "contract",
        "制動が車両を支持する方法。",
        "ja",
    )
    .expect("the contract module");
    set_package_description(&mut document, "platform", "The platform.", "en")
        .expect("the module of modules");
    set_package_description(&mut document, "sensors", "The sensors.", "en")
        .expect("a module inside it");
    let document = reread(&document);
    assert_eq!(
        values(&document, "contract"),
        [
            pair("en", "How braking supports the vehicle."),
            pair("ja", "制動が車両を支持する方法。")
        ]
    );
    assert_eq!(values(&document, "platform"), [pair("en", "The platform.")]);
    assert_eq!(values(&document, "sensors"), [pair("en", "The sensors.")]);
}

/// The case's description: one language's text emptied leaves the
/// other; the last emptied removes the description, leaving no empty one
/// (#1307). Only the description changes.
#[test]
fn w102_the_cases_emptied_last_value_removes_its_description() {
    let mut document = strict(CASE);
    let before = written(&document);
    set_package_description(&mut document, "case", "", "ja").expect("the Japanese emptied");
    assert_eq!(
        values(&document, "case"),
        [pair("en", "The braking system.")]
    );
    set_package_description(&mut document, "case", "", "en").expect("the English emptied");
    let document = reread(&document);
    assert!(values(&document, "case").is_empty());
    assert_eq!(
        document.get("case").map(|case| case.descriptions().count()),
        Some(0)
    );
    // Every other line of the file is as it was.
    let after = written(&document);
    let removed: Vec<&str> = before
        .lines()
        .filter(|line| !after.lines().any(|kept| kept == *line))
        .collect();
    assert!(removed[0].contains("d_case"), "{removed:?}");
    assert!(
        after
            .lines()
            .all(|line| before.lines().any(|was| was == line)),
        "nothing is added"
    );
    assert_eq!(
        before.lines().count() - after.lines().count(),
        removed.len(),
        "only the description's lines go: {removed:?}"
    );
    assert!(removed.iter().all(|line| !line.contains("Brakes")));
}

/// The same text changes nothing, and an empty text over no description
/// makes none.
#[test]
fn w102_the_same_text_and_an_empty_one_over_none_change_nothing() {
    let mut document = strict(CASE);
    let before = written(&document);
    let same = set_package_description(&mut document, "case", "The braking system.", "en")
        .expect("the same");
    assert!(matches!(same, TextSet::Unchanged));
    let empty = set_package_description(&mut document, "vehicle", "", "en").expect("empty");
    assert!(matches!(empty, TextSet::Unchanged));
    assert_eq!(written(&document), before);
}

/// A value with no language is read as English (#1307): English is written
/// into it and tags it, never added beside it.
#[test]
fn w102_a_value_with_no_language_is_written_as_the_english() {
    let mut document = strict(&CASE.replace(
        r#"<value lang="en" content="How braking"#,
        r#"<value content="How braking"#,
    ));
    set_package_description(&mut document, "contract", "Braking, by contract.", "en")
        .expect("written");
    assert_eq!(
        values(&reread(&document), "contract"),
        [pair("en", "Braking, by contract.")]
    );
}

/// The description read first is the one written; its last text is not
/// emptied while a further description follows it, which would then be
/// read as the description (AF-EDIT-138).
#[test]
fn w102_a_last_text_is_not_emptied_while_a_further_description_follows() {
    let mut document = strict(&CASE.replace(
        r#"<value lang="ja" content="制動システム。"/></content></description>"#,
        r#"<value lang="ja" content="制動システム。"/></content></description>
  <description xmi:id="d_case2"><content><value lang="en" content="A second."/></content></description>"#,
    ));
    set_package_description(&mut document, "case", "Brakes.", "en").expect("the first written");
    assert_eq!(
        values(&document, "case"),
        [pair("en", "Brakes."), pair("ja", "制動システム。")]
    );
    set_package_description(&mut document, "case", "", "ja").expect("one of two emptied");
    let before = written(&document);
    assert_eq!(
        refused(set_package_description(&mut document, "case", "", "en")),
        Refusal::DescriptionsFollow
    );
    assert_eq!(written(&document), before);
}

/// Only a module, a contract module or the case: an interface, a pattern's
/// copy and what it holds, a node and an id of nothing are refused with
/// AF-EDIT-139, and nothing changes.
#[test]
fn w102_anything_else_is_refused_and_nothing_changes() {
    let mut document = strict(CASE);
    let before = written(&document);
    for id in ["api_vehicle", "copy", "copied", "G1", "nothing"] {
        let refusal = refused(set_package_description(&mut document, id, "Text.", "en"));
        assert_eq!(refusal, Refusal::NotDescribable, "{id}");
        assert_eq!(refusal.code(), "AF-EDIT-139");
        assert_eq!(written(&document), before, "{id}");
    }
    for id in ["vehicle", "platform", "sensors", "contract", "case"] {
        assert!(describable(&document, document.get(id).expect(id)), "{id}");
    }
}

/// A pattern file's root is the pattern's, whose description is set with
/// its other topics (W77), and so is every package of it: refused here.
#[test]
fn w102_a_pattern_files_packages_are_refused() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/sacm/pattern-file.sacm.xmi"
    ))
    .expect("the pattern file");
    let mut document = strict(&text);
    let before = written(&document);
    for id in ["pattern_commands", "argpkg_pattern"] {
        assert_eq!(
            refused(set_package_description(&mut document, id, "Text.", "en")),
            Refusal::NotDescribable,
            "{id}"
        );
    }
    assert_eq!(written(&document), before);
}

/// R15: an argument package inside an assurance case package's interface or
/// binding is kept out of the view, so it is no module to describe: refused
/// with AF-EDIT-139, and nothing changes.
#[test]
fn w102_a_package_inside_a_case_packages_interface_or_binding_is_refused() {
    let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Brakes"/>
  <argumentPackage xmi:id="vehicle"><name content="Vehicle"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
  </argumentPackage>
  <assuranceCasePackage xmi:type="sacm:AssuranceCasePackageInterface" xmi:id="aci" implements="other"><name content="CaseInterface"/>
    <argumentPackage xmi:id="published"><name content="Published"/></argumentPackage>
  </assuranceCasePackage>
  <assuranceCasePackage xmi:id="other"><name content="Other"/></assuranceCasePackage>
  <assuranceCasePackage xmi:type="sacm:AssuranceCasePackageBinding" xmi:id="acb" participantPackage="case other"><name content="ACB"/>
    <argumentPackage xmi:id="bound"><name content="Bound"/></argumentPackage>
  </assuranceCasePackage>
</sacm:AssuranceCasePackage>"#;
    let mut document = strict(text);
    let before = written(&document);
    for id in ["published", "bound"] {
        let refusal = refused(set_package_description(&mut document, id, "Text.", "en"));
        assert_eq!(refusal, Refusal::NotDescribable, "{id}");
        assert_eq!(refusal.code(), "AF-EDIT-139");
        assert_eq!(written(&document), before, "{id}");
    }
    assert!(describable(
        &document,
        document.get("vehicle").expect("vehicle")
    ));
}
