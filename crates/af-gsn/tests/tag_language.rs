//! Tagging a case's texts that have no language with the one the person
//! chooses (W92 of `docs/standards/sacm-gsn-mapping.md`, #1195): each such
//! text that reads as something is given the language, and nothing else
//! changes: never a text already tagged (LG1), an identifier, a term's text,
//! an expression's value, a tagged value that is no text, or a pattern's
//! copy in a case.

use af_gsn::commands::{AddError, Refusal, TextSet, Untagged, tag_untagged, untagged};
use sacm::model::{Document, LangString};
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

fn read(bytes: &[u8]) -> Document {
    match xmi::read(bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => output.document().clone(),
        Err(error) => panic!("setup: a strict read refused the file: {error:?}"),
    }
}

/// The document as the file written from it reads.
fn written(document: &Document) -> Document {
    let bytes = xmi::write(document, &WriteOptions::default())
        .unwrap_or_else(|error| panic!("the document is not written: {error:?}"));
    read(bytes.as_ref())
}

/// A case with a text of every kind, with and without a language.
fn case() -> Document {
    let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="Main"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="g1">
      <name xmi:id="g1_name" content="Bremsen"/>
      <description xmi:id="d1"><content xmi:id="d1_content"><value xmi:id="d1_v" content="Das Bremsen ist sicher"/></content></description>
      <taggedValue xmi:id="t1"><key><value content="assuranceForge.gsn.identifier"/></key><content><value content="G1"/></content></taggedValue>
    </argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="g2">
      <name lang="en" content="Tagged"/>
      <description xmi:id="d2"><content><value lang="en" content="Already English"/><value content="Schon Deutsch"/></content></description>
    </argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="g3" isAbstract="true">
      <name lang="" content="Leer"/>
      <description xmi:id="d3"><content><value content="Eins"/><value content="Zwei"/></content></description>
      <implementationConstraint xmi:id="ic3"><content><value content="eins pro Gefahr"/></content></implementationConstraint>
      <taggedValue xmi:id="tv3"><key><value content="assuranceForge.gsn.multiplicity"/></key><content><value content="many"/></content></taggedValue>
      <taggedValue xmi:id="tv3_label"><key><value content="assuranceForge.gsn.multiplicity.label"/></key><content><value content="ic3"/></content></taggedValue>
      <taggedValue xmi:id="tv3_part"><key><value content="assuranceForge.pattern.participant"/></key><content><value content="Die Gefahr"/></content></taggedValue>
      <taggedValue xmi:id="tv3_other"><key><value content="other.tool"/></key><content><value content="Wert"/></content></taggedValue>
      <note xmi:id="n3"><content><value content="Eine Notiz"/></content></note>
    </argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="g4">
      <name content=""/>
      <description xmi:id="d4"><content><value xmi:type="sacm:ExpressionLangString" expression="term_brake"/></content></description>
    </argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i1" source="g2" target="g1"><name content=""/></argumentElement>
  </argumentPackage>
  <terminologyPackage xmi:id="tp"><name content="Begriffe"/>
    <terminologyElement xmi:type="sacm:Term" xmi:id="term_brake" value="Bremse"><name content="Bremse"/></terminologyElement>
  </terminologyPackage>
  <artifactPackage xmi:id="ap"><name lang="de" content="Nachweise"/>
    <description xmi:id="d_ap"><content><value lang="de" content="Die Nachweise"/></content></description>
    <artifactElement xmi:type="sacm:Resource" xmi:id="res"><name content="Bericht"/><location xmi:id="loc"><value content="berichte/bremsen.pdf"/></location></artifactElement>
  </artifactPackage>
  <assuranceCasePackage xmi:id="copy" isAbstract="true"><name content="Kopie"/>
    <argumentPackage xmi:id="copy_p"><name content="Muster"/>
      <argumentElement xmi:type="sacm:Claim" xmi:id="copy_g"><name content="Musterziel"/></argumentElement>
    </argumentPackage>
  </assuranceCasePackage>
</sacm:AssuranceCasePackage>"#;
    read(text.as_bytes())
}

fn element_name(document: &Document, id: &str) -> LangString {
    document
        .get(id)
        .and_then(|element| element.name().cloned())
        .unwrap_or_else(|| panic!("no name on {id}"))
}

fn content(document: &Document, id: &str) -> Vec<LangString> {
    document
        .get(id)
        .and_then(|element| element.content().or(element.location()))
        .map(|content| content.values().to_vec())
        .unwrap_or_else(|| panic!("no content on {id}"))
}

fn langs(values: &[LangString]) -> Vec<Option<&str>> {
    values.iter().map(LangString::lang).collect()
}

/// The texts it counts with no language, and what German and English would
/// tag and leave.
#[test]
fn counts_the_texts_with_no_language() {
    let document = case();
    // Names: Case, Main, Bremsen, Leer (lang=""), Begriffe, Bremse, Bericht.
    // Values: d1, d2's second, d3's two, ic3, the participant, the location.
    let texts = 7 + 7;
    // Of the names, those of packages: Case, Main and Begriffe (#1307).
    let package_names = 3;
    assert_eq!(
        untagged(&document, None),
        Untagged {
            texts,
            tagged: 0,
            left: 0,
            package_names,
        }
    );
    // d3's two values cannot both be German, and d2 holds English already
    // only for English.
    assert_eq!(
        untagged(&document, Some("de")),
        Untagged {
            texts,
            tagged: texts - 2,
            left: 2,
            package_names,
        }
    );
    assert_eq!(
        untagged(&document, Some("en-GB")),
        Untagged {
            texts,
            tagged: texts - 3,
            left: 3,
            package_names,
        }
    );
}

#[test]
fn tags_each_text_with_no_language_and_nothing_else() {
    let mut document = case();
    let before = document.clone();
    let set = tag_untagged(&mut document, "de").expect("tagged");
    let TextSet::Changed(mutation) = set else {
        panic!("nothing was tagged");
    };
    assert!(mutation.created_ids().is_empty());
    assert!(mutation.deleted_ids().is_empty());
    for document in [&document, &written(&document)] {
        // Names, a name with lang="" among them; its xmi:id kept.
        for id in ["case", "p", "g1", "g3", "tp", "term_brake", "res"] {
            assert_eq!(element_name(document, id).lang(), Some("de"), "{id}");
        }
        assert_eq!(
            document
                .get("g1")
                .and_then(|g1| g1.name_id())
                .map(|id| id.as_str()),
            Some("g1_name")
        );
        assert_eq!(element_name(document, "g1").content(), Some("Bremsen"));
        // A statement, its value's id kept; a value beside English.
        assert_eq!(langs(&content(document, "d1")), [Some("de")]);
        assert_eq!(
            document.get("d1").map(|d1| d1.content_value_ids().to_vec()),
            Some(vec![Some("d1_v".into())])
        );
        assert_eq!(langs(&content(document, "d2")), [Some("en"), Some("de")]);
        // The ball's label, the participant text and the location.
        assert_eq!(langs(&content(document, "ic3")), [Some("de")]);
        assert_eq!(langs(&content(document, "tv3_part")), [Some("de")]);
        assert_eq!(langs(&content(document, "res")), [Some("de")]);
        // Left: two values with none, which cannot both be German.
        assert_eq!(langs(&content(document, "d3")), [None, None]);
        // Never: a tagged name, an empty one, an identifier, a ball's
        // value, another tool's tag, a note, an expression, a pattern's
        // copy.
        assert_eq!(element_name(document, "g2").lang(), Some("en"));
        assert_eq!(element_name(document, "ap").lang(), Some("de"));
        assert_eq!(element_name(document, "g4").lang(), None);
        assert_eq!(element_name(document, "i1").lang(), None);
        for id in ["t1", "tv3", "tv3_label", "tv3_other", "n3", "d4"] {
            assert_eq!(langs(&content(document, id)), [None], "{id}");
        }
        for id in ["copy", "copy_p", "copy_g"] {
            assert_eq!(element_name(document, id).lang(), None, "{id}");
        }
    }
    // What is left is what it could not tag.
    assert_eq!(untagged(&document, None).texts, 2);
    // Only texts' languages changed.
    let changed: Vec<&str> = mutation
        .changed_ids()
        .iter()
        .map(|id| id.as_str())
        .collect();
    for id in &changed {
        assert!(before.get(id).is_some(), "{id}");
    }
    assert!(!changed.contains(&"copy_g"));
}

#[test]
fn tagged_again_changes_nothing() {
    let mut document = case();
    tag_untagged(&mut document, "de").expect("tagged");
    let again = document.clone();
    assert!(matches!(
        tag_untagged(&mut document, "de"),
        Ok(TextSet::Unchanged)
    ));
    assert_eq!(document, again);
    // Nor does the other language: what is left holds two with none.
    assert!(matches!(
        tag_untagged(&mut document, "en"),
        Ok(TextSet::Unchanged)
    ));
}

#[test]
fn a_language_that_is_no_tag_is_refused() {
    for asked in [
        "", "Deutsch!", "de_DE", "-de", "de-", "d", "de-D", "x", "en-a", "q-1",
    ] {
        let mut document = case();
        let before = document.clone();
        assert!(
            matches!(
                tag_untagged(&mut document, asked),
                Err(AddError::Refused(Refusal::LanguageTagMalformed))
            ),
            "{asked:?}"
        );
        assert_eq!(document, before);
    }
    assert_eq!(Refusal::LanguageTagMalformed.code(), "AF-EDIT-128");
    // Well-formed tags of every part are taken.
    for asked in [
        "de",
        "de-DE",
        "zh-Hant-TW",
        "es-419",
        "sl-rozaj-biske",
        "en-a-bbb-x-a-ccc",
        "x-klingon",
        "zh-yue-HK",
        "de-CH-1901",
    ] {
        // A case in no language but English: any language may be its second.
        let mut document = english_case();
        assert!(tag_untagged(&mut document, asked).is_ok(), "{asked:?}");
    }
}

/// A case whose texts hold English alone, and one text with no language.
fn english_case() -> Document {
    read(br#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name lang="en" content="Case"/>
  <argumentPackage xmi:id="p"><name lang="en" content="Main"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="g1"><name content="Untagged"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>
"#)
}

/// A language that would be the case's third is refused (decided by the
/// maintainer on 14 December 2026, #1219): the case holds German as its
/// second language, so its texts with none are English or German, by any
/// tag of either; French would add a third, read only (LG2).
#[test]
fn a_third_language_is_refused() {
    for asked in ["fr", "ja-JP", "x-klingon"] {
        let mut document = case();
        let before = document.clone();
        assert!(
            matches!(
                tag_untagged(&mut document, asked),
                Err(AddError::Refused(Refusal::LanguageThird))
            ),
            "{asked:?}"
        );
        assert_eq!(document, before);
    }
    assert_eq!(Refusal::LanguageThird.code(), "AF-EDIT-129");
    for asked in ["en", "en-GB", "de", "de-CH"] {
        let mut document = case();
        assert!(tag_untagged(&mut document, asked).is_ok(), "{asked:?}");
    }
    // With no second language held, any language may become it.
    assert!(tag_untagged(&mut english_case(), "fr").is_ok());
}

/// A language that only a pattern's copy holds is not the case's (#1222,
/// TP14): the copy in Japanese does not make German a third.
#[test]
fn issue_1222_a_patterns_copy_holds_no_language_of_the_cases() {
    let copy = r#"<assuranceCasePackage xmi:id="copy" isAbstract="true"><name lang="ja" content="型"/><description xmi:id="d_copy"><content><value lang="ja" content="意図"/></content></description></assuranceCasePackage>"#;
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name lang="en" content="Case"/>
  <argumentPackage xmi:id="p"><name content="Haupt"/></argumentPackage>
  {copy}
</sacm:AssuranceCasePackage>"#
    );
    let mut document = read(text.as_bytes());
    assert!(tag_untagged(&mut document, "de").is_ok());
    assert_eq!(element_name(&document, "p").lang(), Some("de"));
    assert_eq!(element_name(&document, "copy").lang(), Some("ja"));
}

/// In a pattern file the whole file is the pattern: its texts are tagged.
#[test]
fn in_a_pattern_file_every_text_is_tagged() {
    let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="pat" isAbstract="true">
  <name content="Muster"/>
  <description xmi:id="intent"><content><value content="Absicht"/></content></description>
  <taggedValue xmi:id="motivation"><key><value content="assuranceForge.pattern.motivation"/></key><content><value content="Warum"/></content></taggedValue>
  <taggedValue xmi:id="version"><key><value content="assuranceForge.pattern.version"/></key><content><value content="1"/></content></taggedValue>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="g"><name content="Ziel"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;
    let mut document = read(text.as_bytes());
    tag_untagged(&mut document, "de").expect("tagged");
    for id in ["pat", "p", "g"] {
        assert_eq!(element_name(&document, id).lang(), Some("de"), "{id}");
    }
    assert_eq!(langs(&content(&document, "intent")), [Some("de")]);
    assert_eq!(langs(&content(&document, "motivation")), [Some("de")]);
    assert_eq!(langs(&content(&document, "version")), [None]);
}

/// The sample `untagged.sacm.xmi`, which the interface's test opens: German
/// with no language, but G2's statement, which holds English too.
#[test]
fn the_untagged_sample_counts_as_its_comment_says() {
    let path = format!(
        "{}/../../testdata/sacm/untagged.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let document = read(&bytes);
    assert_eq!(
        untagged(&document, Some("de")),
        Untagged {
            texts: 11,
            tagged: 11,
            left: 0,
            // Bremsfall, Bremsargument and Nachweise (#1307).
            package_names: 3,
        }
    );
    assert_eq!(
        untagged(&document, Some("en")),
        Untagged {
            texts: 11,
            tagged: 10,
            left: 1,
            // Bremsfall, Bremsargument and Nachweise (#1307).
            package_names: 3,
        }
    );
}
