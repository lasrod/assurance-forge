//! A pattern's description (pattern templates plan, T2: TP4; R33, W77, W78
//! and AF-EDIT-090 of `docs/standards/sacm-gsn-mapping.md`).
//!
//! GSN v3 §1:3.4 asks a pattern for a description: its name, intent,
//! motivation, participants and the rest. The name is the root package's
//! `name`, the intent its `description`, every other topic a tagged value
//! `assuranceForge.pattern.<topic>`, and an element's own participant text a
//! tagged value `assuranceForge.pattern.participant` on it. Each is set in a
//! pattern file, reads back as set in English and in Japanese, and is
//! written and read back strictly with no diagnostic; in a case each is
//! refused with AF-EDIT-090, the document left as it was.

use af_gsn::commands::{
    AddError, PatternNamed, Refusal, TextField, TextSet, description_refusal, new_case,
    new_pattern, set_pattern_text, set_text,
};
use af_gsn::pattern::{PATTERN_PARTICIPANT_KEY, PatternTopic, participant, pattern, pattern_text};
use af_gsn::view::view;
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

fn strict(bytes: &[u8]) -> Document {
    match xmi::read(bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => {
            assert!(
                output.diagnostics().is_empty(),
                "the strict read reported {:?}",
                output.diagnostics()
            );
            output.document().clone()
        }
        Err(error) => panic!("a strict read refused the file: {error:?}"),
    }
}

fn sample(name: &str) -> Document {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    strict(&bytes)
}

fn written(document: &Document) -> String {
    xmi::write(document, &WriteOptions::default()).expect("written")
}

/// Written and read back strictly, with no diagnostic from the read or
/// from libSACM's validation.
fn round_trip(document: &Document) -> Document {
    let read = strict(written(document).as_bytes());
    assert!(
        sacm::validation::validate(&read).is_empty(),
        "{:?}",
        sacm::validation::validate(&read)
    );
    read
}

fn new() -> Document {
    new_pattern(
        "Argument over each item",
        "Main argument",
        PatternNamed {
            identifier: "argument-over-each-item",
            version: "0.1",
        },
    )
    .expect("made")
    .document
}

fn changed(result: Result<TextSet, AddError>) {
    assert!(matches!(result, Ok(TextSet::Changed(_))), "{result:?}");
}

/// A text for each topic, in English and Japanese.
fn texts(topic: PatternTopic) -> (&'static str, &'static str) {
    match topic {
        PatternTopic::Name => ("Each item", "項目ごとの論証"),
        PatternTopic::Identifier => ("over-each-item", "over-each-item-ja"),
        PatternTopic::Version => ("1.1", "1.2"),
        PatternTopic::Alias => ("Per-item argument", "項目別論証"),
        PatternTopic::Intent => (
            "Argue over each item of a list.",
            "一覧の各項目について論証する。",
        ),
        PatternTopic::Motivation => ("Many alike claims.", "似た主張が多い。"),
        PatternTopic::Participants => {
            ("G1, the claim; S1, the strategy.", "G1 は主張、S1 は戦略。")
        }
        PatternTopic::Collaboration => ("S1 splits G1 by item.", "S1 が G1 を項目で分ける。"),
        PatternTopic::Applicability => ("A list that is known.", "一覧が分かっていること。"),
        PatternTopic::Consequences => ("The evidence of each item.", "各項目の証拠。"),
        PatternTopic::Implementation => ("Name the list in C1.", "C1 に一覧を書く。"),
        PatternTopic::Examples => ("The 99 commands.", "99 個のコマンド。"),
        PatternTopic::KnownUses => (
            "The security case of Assurance Forge.",
            "Assurance Forge のセキュリティケース。",
        ),
        PatternTopic::RelatedPatterns => ("Hazard avoidance.", "ハザード回避。"),
    }
}

#[test]
fn every_topic_is_set_and_reads_back_after_a_strict_round_trip() {
    for language in ["en", "ja"] {
        let mut document = new();
        for topic in PatternTopic::ALL {
            let (english, japanese) = texts(topic);
            let text = if language == "en" { english } else { japanese };
            changed(set_pattern_text(&mut document, topic, text, language));
            assert_eq!(
                pattern_text(&document, topic, language).as_deref(),
                Some(text),
                "{language} {topic:?}"
            );
        }
        let read = round_trip(&document);
        let file = pattern(&read, language).expect("a pattern");
        for topic in PatternTopic::ALL {
            let (english, japanese) = texts(topic);
            let text = if language == "en" { english } else { japanese };
            assert_eq!(file.text(topic), Some(text), "{language} {topic:?}");
        }
        // Written again, the file is the same: nothing the read adds or drops.
        assert_eq!(written(&read), written(&document));
    }
}

#[test]
fn a_topic_in_two_languages_keeps_each_and_one_in_one_takes_lg1s_rule() {
    // The fixture's intent and applicability are in English and Japanese:
    // each language's value is set alone.
    let mut document = sample("pattern-file.sacm.xmi");
    for topic in [PatternTopic::Intent, PatternTopic::Applicability] {
        let (english, japanese) = texts(topic);
        changed(set_pattern_text(&mut document, topic, japanese, "ja"));
        changed(set_pattern_text(&mut document, topic, english, "en"));
        let read = round_trip(&document);
        assert_eq!(
            pattern_text(&read, topic, "en").as_deref(),
            Some(english),
            "{topic:?}"
        );
        assert_eq!(
            pattern_text(&read, topic, "ja").as_deref(),
            Some(japanese),
            "{topic:?}"
        );
    }
    // A topic held in one language is set as a statement is (W17, LG1 of
    // the languages plan, #837): a text written in another is added beside
    // it, tagged with its own language, and the English is kept.
    let mut document = new();
    changed(set_pattern_text(
        &mut document,
        PatternTopic::Motivation,
        "Many alike claims.",
        "en",
    ));
    changed(set_pattern_text(
        &mut document,
        PatternTopic::Motivation,
        "似た主張が多い。",
        "ja",
    ));
    assert_eq!(
        pattern_text(&document, PatternTopic::Motivation, "en").as_deref(),
        Some("Many alike claims.")
    );
    assert_eq!(
        pattern_text(&document, PatternTopic::Motivation, "ja").as_deref(),
        Some("似た主張が多い。")
    );
    let xmi = written(&document);
    assert!(
        xmi.contains(r#"lang="en" content="Many alike claims.""#),
        "{xmi}"
    );
    assert!(
        xmi.contains(r#"lang="ja" content="似た主張が多い。""#),
        "{xmi}"
    );
    assert!(
        !xmi.contains(r#"lang="en" content="似た主張が多い。""#),
        "{xmi}"
    );
}

#[test]
fn each_topic_is_held_where_tp4_says() {
    let mut document = new();
    for topic in PatternTopic::ALL {
        changed(set_pattern_text(&mut document, topic, texts(topic).0, "en"));
    }
    let root = document.roots().next().expect("a root");
    // The name is the root package's name, the intent its description.
    assert_eq!(
        root.name().and_then(|name| name.content()),
        Some("Each item")
    );
    let intent = root.descriptions().next().expect("a description");
    let intent = intent.content().expect("content").values().to_vec();
    assert_eq!(intent.len(), 1);
    assert_eq!(intent[0].lang(), Some("en"));
    assert_eq!(intent[0].content(), Some("Argue over each item of a list."));
    let text = written(&document);
    for (key, value) in [
        ("assuranceForge.pattern.identifier", "over-each-item"),
        ("assuranceForge.pattern.version", "1.1"),
        ("assuranceForge.pattern.alias", "Per-item argument"),
        ("assuranceForge.pattern.motivation", "Many alike claims."),
        (
            "assuranceForge.pattern.participants",
            "G1, the claim; S1, the strategy.",
        ),
        (
            "assuranceForge.pattern.collaboration",
            "S1 splits G1 by item.",
        ),
        (
            "assuranceForge.pattern.applicability",
            "A list that is known.",
        ),
        (
            "assuranceForge.pattern.consequences",
            "The evidence of each item.",
        ),
        (
            "assuranceForge.pattern.implementation",
            "Name the list in C1.",
        ),
        ("assuranceForge.pattern.examples", "The 99 commands."),
        (
            "assuranceForge.pattern.knownUses",
            "The security case of Assurance Forge.",
        ),
        (
            "assuranceForge.pattern.relatedPatterns",
            "Hazard avoidance.",
        ),
    ] {
        assert!(text.contains(key), "{key}");
        assert!(text.contains(value), "{key}: {value}\n{text}");
    }
    // One tag per key, each on the root package.
    let tags: Vec<String> = root
        .tagged_values()
        .filter_map(|tag| tag.key()?.values().first()?.content().map(str::to_owned))
        .collect();
    let mut unique = tags.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), tags.len(), "{tags:?}");
    assert_eq!(tags.len(), 12, "{tags:?}");
}

#[test]
fn an_emptied_topic_leaves_nothing_behind_and_the_same_text_changes_nothing() {
    let mut document = new();
    let before = written(&document);
    for topic in PatternTopic::ALL {
        if matches!(topic, PatternTopic::Name | PatternTopic::Intent) {
            continue;
        }
        changed(set_pattern_text(&mut document, topic, "Something", "en"));
        assert!(matches!(
            set_pattern_text(&mut document, topic, "Something", "en"),
            Ok(TextSet::Unchanged)
        ));
        changed(set_pattern_text(&mut document, topic, "", "en"));
        assert_eq!(pattern_text(&document, topic, "en"), None, "{topic:?}");
    }
    // The identifier and version the new pattern had are gone too, as W64
    // writes none for a blank one; set again, the file is as made.
    changed(set_pattern_text(
        &mut document,
        PatternTopic::Identifier,
        " argument-over-each-item ",
        "en",
    ));
    changed(set_pattern_text(
        &mut document,
        PatternTopic::Version,
        "0.1",
        "en",
    ));
    assert_eq!(
        pattern_text(&document, PatternTopic::Identifier, "en").as_deref(),
        Some("argument-over-each-item")
    );
    let after = written(&document);
    assert!(!after.contains("assuranceForge.pattern.motivation"));
    assert!(!after.contains("assuranceForge.pattern.alias"));
    // The tags were made again, so their ids differ: the rest is the same.
    // libSACM writes a tag made later after the package it holds, so the
    // lines are compared as a set.
    let shape = |text: &str| {
        let mut lines: Vec<String> = text
            .lines()
            .filter(|line| !line.contains("taggedValue"))
            .map(str::to_owned)
            .collect();
        lines.sort_unstable();
        lines
    };
    assert_eq!(shape(&after), shape(&before));
    round_trip(&document);
}

#[test]
fn the_fixtures_description_reads_in_both_languages_and_takes_each_edit() {
    let mut document = sample("pattern-file.sacm.xmi");
    assert_eq!(
        pattern_text(&document, PatternTopic::Intent, "ja").as_deref(),
        Some("シェルの各コマンドが安全であることを、コマンドごとに 1 つの枝で論証する。")
    );
    assert_eq!(
        participant(&document, "G2", "en").as_deref(),
        Some("The claim made once for each command C1 lists.")
    );
    assert_eq!(
        participant(&document, "G2", "ja").as_deref(),
        Some("C1 が挙げるコマンドごとに 1 度ずつ立てる主張。")
    );
    assert_eq!(participant(&document, "G1", "en"), None);
    // The Japanese intent changed, the English kept.
    changed(set_pattern_text(
        &mut document,
        PatternTopic::Intent,
        "各コマンドの枝で論証する。",
        "ja",
    ));
    assert_eq!(
        pattern_text(&document, PatternTopic::Intent, "en").as_deref(),
        Some("Argue that each command of a shell is safe by one branch per command.")
    );
    let read = round_trip(&document);
    assert_eq!(
        pattern_text(&read, PatternTopic::Intent, "ja").as_deref(),
        Some("各コマンドの枝で論証する。")
    );
}

#[test]
fn an_elements_participant_text_is_set_in_both_languages_and_emptied() {
    let mut document = sample("pattern-file.sacm.xmi");
    // Nodes with none, set in English, then each in Japanese as a document
    // of its own: the first text is tagged `en` (W17), whatever the
    // language shown.
    for (id, english, japanese) in [
        (
            "G1",
            "The top claim of the shell.",
            "シェルの最上位の主張。",
        ),
        ("S1", "The split over commands.", "コマンドによる分割。"),
        ("Sn1", "The tests of one command.", "1 つのコマンドの試験。"),
    ] {
        for (text, language) in [(japanese, "ja"), (english, "en")] {
            let mut alone = sample("pattern-file.sacm.xmi");
            let shown = view(&alone, language);
            changed(set_text(
                &mut alone,
                &shown,
                id,
                TextField::Participant,
                text,
                language,
            ));
            let read = round_trip(&alone);
            assert_eq!(
                participant(&read, id, language).as_deref(),
                Some(text),
                "{id}"
            );
        }
        let shown = view(&document, "en");
        changed(set_text(
            &mut document,
            &shown,
            id,
            TextField::Participant,
            english,
            "en",
        ));
    }
    // G2 holds both languages: each is set alone.
    for (text, language) in [
        ("One claim per command.", "en"),
        ("コマンドごとの主張。", "ja"),
    ] {
        let shown = view(&document, language);
        changed(set_text(
            &mut document,
            &shown,
            "G2",
            TextField::Participant,
            text,
            language,
        ));
    }
    let read = round_trip(&document);
    assert_eq!(
        participant(&read, "G2", "en").as_deref(),
        Some("One claim per command.")
    );
    assert_eq!(
        participant(&read, "G2", "ja").as_deref(),
        Some("コマンドごとの主張。")
    );
    assert_eq!(
        participant(&read, "S1", "en").as_deref(),
        Some("The split over commands.")
    );
    // Setting the same again changes nothing.
    let shown = view(&document, "en");
    assert!(matches!(
        set_text(
            &mut document,
            &shown,
            "G1",
            TextField::Participant,
            "The top claim of the shell.",
            "en"
        ),
        Ok(TextSet::Unchanged)
    ));
    // Emptied in each language it holds, the tag goes: G1's in English,
    // G2's in English and then Japanese, the English value left empty
    // between them.
    for (id, language) in [("G1", "en"), ("G2", "en"), ("G2", "ja")] {
        let shown = view(&document, language);
        changed(set_text(
            &mut document,
            &shown,
            id,
            TextField::Participant,
            "",
            language,
        ));
        if (id, language) == ("G2", "en") {
            assert_eq!(
                participant(&document, "G2", "ja").as_deref(),
                Some("コマンドごとの主張。")
            );
        }
    }
    for id in ["G1", "G2"] {
        assert_eq!(participant(&document, id, "en"), None);
        let element = document.get(id).expect("the node");
        assert!(
            element.tagged_values().all(|tag| {
                tag.key()
                    .and_then(|key| key.values().first())
                    .and_then(|key| key.content())
                    != Some(PATTERN_PARTICIPANT_KEY)
            }),
            "{id}: the tag is gone"
        );
    }
    // The view draws the same nodes and lines: the text is not drawn.
    let before = view(&sample("pattern-file.sacm.xmi"), "en");
    let after = view(&round_trip(&document), "en");
    assert_eq!(after.edges, before.edges);
    assert_eq!(after.nodes.len(), before.nodes.len());
    // Something the diagram does not draw as a node takes none.
    let shown = view(&document, "en");
    assert!(matches!(
        set_text(
            &mut document,
            &shown,
            "I1",
            TextField::Participant,
            "x",
            "en"
        ),
        Err(AddError::Refused(Refusal::NotANode))
    ));
}

#[test]
fn a_case_refuses_every_description_edit_and_is_left_byte_identical() {
    // A new case, and the fixture's argument with its root made concrete:
    // a case holding pattern tags another tool wrote.
    let fixture = std::fs::read_to_string(format!(
        "{}/../../testdata/sacm/pattern-file.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("the fixture");
    let concrete = fixture.replacen(r#" isAbstract="true">"#, ">", 1);
    assert_ne!(concrete, fixture);
    for mut document in [
        new_case("Case", "Main argument").expect("made").document,
        strict(concrete.as_bytes()),
    ] {
        assert_eq!(
            description_refusal(&document),
            Some(Refusal::DescriptionPatternOnly)
        );
        assert_eq!(Refusal::DescriptionPatternOnly.code(), "AF-EDIT-090");
        let before = written(&document);
        for topic in PatternTopic::ALL {
            for text in ["Something", ""] {
                let result = set_pattern_text(&mut document, topic, text, "en");
                assert!(
                    matches!(
                        result,
                        Err(AddError::Refused(Refusal::DescriptionPatternOnly))
                    ),
                    "{topic:?}: {result:?}"
                );
                assert_eq!(written(&document), before, "{topic:?}");
            }
        }
        let shown = view(&document, "en");
        for node in &shown.nodes {
            for text in ["Something", ""] {
                let result = set_text(
                    &mut document,
                    &shown,
                    &node.id,
                    TextField::Participant,
                    text,
                    "en",
                );
                assert!(
                    matches!(
                        result,
                        Err(AddError::Refused(Refusal::DescriptionPatternOnly))
                    ),
                    "{}: {result:?}",
                    node.id
                );
                assert_eq!(written(&document), before, "{}", node.id);
            }
        }
        // The case still reads its pattern tags as they are.
        assert_eq!(pattern(&document, "en"), None);
    }
    let in_case = strict(concrete.as_bytes());
    assert!(participant(&in_case, "G2", "en").is_some());
}

#[test]
fn a_pattern_file_offers_its_description() {
    assert_eq!(description_refusal(&new()), None);
    assert_eq!(description_refusal(&sample("pattern-file.sacm.xmi")), None);
}

/// Two abstract roots: the first holds an empty motivation and a blank
/// identifier, the second the texts shown.
const TWO_ROOTS: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<xmi:XMI xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001">
  <sacm:AssuranceCasePackage xmi:id="a" isAbstract="true">
    <name content="First"/>
    <taggedValue xmi:id="a_mot"><key><value content="assuranceForge.pattern.motivation"/></key><content><value lang="en" content=""/></content></taggedValue>
    <taggedValue xmi:id="a_id"><key><value content="assuranceForge.pattern.identifier"/></key><content><value content=" "/></content></taggedValue>
    <argumentPackage xmi:id="pa"><name content="A"/></argumentPackage>
  </sacm:AssuranceCasePackage>
  <sacm:AssuranceCasePackage xmi:id="b" isAbstract="true">
    <name content="Second"/>
    <taggedValue xmi:id="b_mot"><key><value content="assuranceForge.pattern.motivation"/></key><content><value lang="en" content="Shown from the second."/></content></taggedValue>
    <taggedValue xmi:id="b_id"><key><value content="assuranceForge.pattern.identifier"/></key><content><value content="second-id"/></content></taggedValue>
    <argumentPackage xmi:id="pb"><name content="B"/></argumentPackage>
  </sacm:AssuranceCasePackage>
</xmi:XMI>"#;

#[test]
fn with_two_roots_a_topic_is_set_on_the_root_it_is_read_from() {
    let mut document = strict(TWO_ROOTS.as_bytes());
    assert_eq!(
        pattern_text(&document, PatternTopic::Motivation, "en").as_deref(),
        Some("Shown from the second.")
    );
    assert_eq!(
        pattern_text(&document, PatternTopic::Identifier, "en").as_deref(),
        Some("second-id")
    );
    // Emptied, the topic shown goes: not the first root's empty one.
    changed(set_pattern_text(
        &mut document,
        PatternTopic::Motivation,
        "",
        "en",
    ));
    assert_eq!(
        pattern_text(&document, PatternTopic::Motivation, "en"),
        None
    );
    assert!(document.get("b_mot").is_none());
    assert!(
        document.get("a_mot").is_some(),
        "the first root's is not the one shown"
    );
    // Set, the identifier shown changes, on the second root.
    changed(set_pattern_text(
        &mut document,
        PatternTopic::Identifier,
        "third-id",
        "en",
    ));
    assert_eq!(
        pattern_text(&document, PatternTopic::Identifier, "en").as_deref(),
        Some("third-id")
    );
    assert!(document.get("a_id").is_some());
    // A name is the first root's, without the space around it.
    changed(set_pattern_text(
        &mut document,
        PatternTopic::Name,
        "  Renamed  ",
        "en",
    ));
    assert_eq!(
        pattern_text(&document, PatternTopic::Name, "en").as_deref(),
        Some("Renamed")
    );
    // It takes the language it is written in (LG6): the file's name had
    // none.
    assert!(
        written(&document).contains(r#"<name lang="en" content="Renamed""#),
        "{}",
        written(&document)
    );
    assert!(matches!(
        set_pattern_text(&mut document, PatternTopic::Name, "Renamed", "en"),
        Ok(TextSet::Unchanged)
    ));
    round_trip(&document);
}

/// A root holding a second description: its intent cleared keeps the
/// first description, emptied, so the second is not read as the intent
/// (W77; review of #1376), and nothing is refused, as a node's statement
/// is (AF-EDIT-138), since no edit removes a package's further ones.
#[test]
fn issue_1364_an_intent_cleared_before_a_second_description_keeps_its_place() {
    use sacm::edit::{self, BatchError, CreateDescription};
    use sacm::model::LangString;
    let mut document = new();
    changed(set_pattern_text(
        &mut document,
        PatternTopic::Intent,
        "The intent",
        "en",
    ));
    let root = document.roots().next().expect("a root").id().clone();
    edit::batch(&mut document, |tx| -> Result<(), BatchError> {
        let operation: edit::Operation =
            CreateDescription::new(root.clone(), LangString::new("A second").with_lang("en"))
                .into();
        tx.apply(operation)?;
        Ok(())
    })
    .expect("added");
    changed(set_pattern_text(
        &mut document,
        PatternTopic::Intent,
        "",
        "en",
    ));
    assert_eq!(
        pattern_text(&document, PatternTopic::Intent, "en").as_deref(),
        None
    );
    let texts: Vec<String> = document
        .get(root.as_str())
        .expect("the root")
        .descriptions()
        .map(|description| {
            description
                .content()
                .and_then(|content| content.values().first().and_then(|value| value.content()))
                .unwrap_or_default()
                .to_owned()
        })
        .collect();
    assert_eq!(texts, ["", "A second"]);
    let read = strict(written(&document).as_bytes());
    assert_eq!(
        pattern_text(&read, PatternTopic::Intent, "en").as_deref(),
        None
    );
}
