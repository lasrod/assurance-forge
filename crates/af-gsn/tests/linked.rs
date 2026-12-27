//! Away elements read through to a linked file (module files plan SF3,
//! SF-2; R21 of `docs/standards/sacm-gsn-mapping.md` replaced for a linked
//! file): one citing by `href` an element of a file read is read as R19 to
//! R23 and R25 read one of this file, naming that file's module (MX5); one
//! into a file tried and not read, or of an id it does not hold, stays
//! neutral with its own code; one into a file not asked for keeps
//! AF-VIEW-020.

use af_gsn::view::{Away, Code, Linked, NodeKind, View, view, view_linked};
use af_gsn::wellformed::{self, OwnText};
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions};

const STEERING: &str = "linked-steering.sacm.xmi";
const ABSENT: &str = "linked-absent.sacm.xmi";

fn sample(name: &str) -> Document {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    match xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => {
            assert!(output.diagnostics().is_empty(), "setup: {name}");
            output.into_document()
        }
        Err(error) => panic!("setup: {name}: {error:?}"),
    }
}

/// The codes the view sends for `id`.
fn codes(view: &View, id: &str) -> Vec<Code> {
    view.findings
        .iter()
        .filter(|finding| finding.element == id)
        .map(|finding| finding.code)
        .collect()
}

/// Each node's kind, identifier, statement and away mark.
fn node(view: &View, id: &str) -> (NodeKind, String, Option<String>, Option<Away>) {
    let node = view
        .nodes
        .iter()
        .find(|node| node.id == id)
        .unwrap_or_else(|| panic!("no node {id}"));
    (
        node.kind,
        node.identifier.clone(),
        node.statement.clone(),
        node.away.clone(),
    )
}

fn away(cites: &str, module: &str, module_name: &str) -> Option<Away> {
    Some(Away {
        cites: format!("{STEERING}#{cites}"),
        module: format!("{STEERING}#{module}"),
        module_name: module_name.to_owned(),
        package: format!("{STEERING}#pkg_steering"),
        file: Some(STEERING.to_owned()),
        differs: Vec::new(),
        // Its interface publishes SG2 alone (AF-GSN-016).
        unpublished: (cites != "SG2").then(|| "Steering".to_owned()),
    })
}

#[test]
fn sf3_an_away_element_of_a_linked_file_reads_through_to_what_it_cites() {
    let case = sample("linked-case.sacm.xmi");
    let steering = sample(STEERING);
    let steering_view = view(&steering, "en");
    let mut linked = Linked::default();
    linked.read(STEERING, &steering, &steering_view);
    linked.failed(ABSENT);
    let drawn = view_linked(&case, "en", &linked);

    let cited = |id: &str| node(&steering_view, id);
    for (away_id, cited_id, kind, module, module_name) in [
        (
            "away_SG1",
            "SG1",
            NodeKind::Goal,
            "pkg_steering",
            "Steering",
        ),
        // Through the linked file's interface: it names the interface (MX9).
        (
            "away_SG2",
            "SG2",
            NodeKind::Goal,
            "api_steering",
            "SteeringInterface",
        ),
        (
            "away_SA1",
            "SA1",
            NodeKind::Assumption,
            "pkg_steering",
            "Steering",
        ),
        (
            "away_SSn1",
            "SSn1",
            NodeKind::Solution,
            "pkg_steering",
            "Steering",
        ),
        (
            "away_SC1",
            "SC1",
            NodeKind::Context,
            "pkg_steering",
            "Steering",
        ),
    ] {
        let (cited_kind, identifier, statement, _) = cited(cited_id);
        assert_eq!(cited_kind, kind, "setup: {cited_id}");
        assert_eq!(
            node(&drawn, away_id),
            (
                kind,
                identifier,
                statement,
                away(cited_id, module, module_name)
            ),
            "{away_id}"
        );
        assert!(codes(&drawn, away_id).is_empty(), "{away_id}");
    }
    // The cited file holds no SG9; the other file was tried and not read.
    assert_eq!(
        codes(&drawn, "cites_no_element"),
        [Code::LinkedElementMissing]
    );
    assert_eq!(node(&drawn, "cites_no_element").0, NodeKind::Neutral);
    assert_eq!(codes(&drawn, "cites_no_file"), [Code::LinkedFileNotRead]);
    assert_eq!(node(&drawn, "cites_no_file").0, NodeKind::Neutral);
    assert_eq!(Code::LinkedFileNotRead.as_str(), "AF-VIEW-026");
    assert_eq!(Code::LinkedElementMissing.as_str(), "AF-VIEW-027");
}

#[test]
fn sf3_with_no_file_read_every_citation_by_href_stays_neutral_as_r21_says() {
    let case = sample("linked-case.sacm.xmi");
    for drawn in [
        view(&case, "en"),
        view_linked(&case, "en", &Linked::default()),
    ] {
        for id in [
            "away_SG1",
            "away_SG2",
            "away_SA1",
            "away_SSn1",
            "away_SC1",
            "cites_no_element",
            "cites_no_file",
        ] {
            assert_eq!(codes(&drawn, id), [Code::CitesAnotherFile], "{id}");
            assert_eq!(node(&drawn, id).0, NodeKind::Neutral, "{id}");
        }
    }
}

#[test]
fn sf3_the_text_is_the_linked_files_in_the_language_shown() {
    let case = sample("linked-case.sacm.xmi");
    let steering = sample(STEERING);
    let steering_view = view(&steering, "ja");
    let mut linked = Linked::default();
    linked.read(STEERING, &steering, &steering_view);
    let drawn = view_linked(&case, "ja", &linked);
    assert_eq!(
        node(&drawn, "away_SG1").2.as_deref(),
        Some("操舵システムは許容できる程度に安全である。")
    );
}

#[test]
fn sf3_an_id_of_the_linked_file_never_names_an_element_of_this_one() {
    // The linked file holds an element whose id this file has too: the away
    // element repeats the linked file's, and its marks name it behind the
    // file, so nothing of this file is taken for it.
    let text = std::fs::read_to_string(format!(
        "{}/../../testdata/sacm/{STEERING}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap_or_default()
    .replace("xmi:id=\"SG1\"", "xmi:id=\"G1\"")
    .replace("target=\"SG1\"", "target=\"G1\"");
    let steering = match xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    ) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {error:?}"),
    };
    let steering_view = view(&steering, "en");
    let mut linked = Linked::default();
    linked.read(STEERING, &steering, &steering_view);
    let case = String::from_utf8(
        std::fs::read(format!(
            "{}/../../testdata/sacm/linked-case.sacm.xmi",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap_or_default(),
    )
    .unwrap_or_default()
    .replace(
        "linked-steering.sacm.xmi#SG1",
        "linked-steering.sacm.xmi#G1",
    );
    let case = match xmi::read(
        case.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    ) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {error:?}"),
    };
    let drawn = view_linked(&case, "en", &linked);
    let (kind, _, statement, away) = node(&drawn, "away_SG1");
    assert_eq!(kind, NodeKind::Goal);
    assert_eq!(
        statement.as_deref(),
        Some("The steering system is acceptably safe.")
    );
    assert_eq!(away.map(|away| away.cites), Some(format!("{STEERING}#G1")));
}

#[test]
fn sf3_an_away_elements_own_text_is_checked_against_the_linked_file() {
    // AF-GSN-015 (MX4): an away element whose own name or statement differs
    // from what it cites in the linked file is said, as one of this file's
    // is; the view draws the cited texts, so it is said nowhere else.
    let steering = sample(STEERING);
    let steering_view = view(&steering, "en");
    let mut linked = Linked::default();
    linked.read(STEERING, &steering, &steering_view);
    let own = |case: &Document| {
        let drawn = view_linked(case, "en", &linked);
        let node = drawn
            .nodes
            .iter()
            .find(|node| node.id == "away_SG1")
            .unwrap_or_else(|| panic!("no away_SG1"))
            .clone();
        let found = wellformed::check(case, &drawn).into_iter().any(|finding| {
            finding.rule == wellformed::Rule::AwayTextDiffers && finding.nodes == ["away_SG1"]
        });
        (wellformed::differing_texts(case, &node), found)
    };
    assert_eq!(own(&sample("linked-case.sacm.xmi")), (Vec::new(), false));

    let text = std::fs::read_to_string(format!(
        "{}/../../testdata/sacm/linked-case.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap_or_default()
    .replace(
        "<name content=\"\" />\n      <citedElement href=\"linked-steering.sacm.xmi#SG1\" />",
        "<name content=\"BrakesSafe\" />\n      <description xmi:id=\"d_away_SG1\"><content><value lang=\"en\" content=\"The brakes are safe.\" /></content></description>\n      <citedElement href=\"linked-steering.sacm.xmi#SG1\" />",
    );
    let case = match xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    ) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {error:?}"),
    };
    assert_eq!(own(&case), (vec![OwnText::Name, OwnText::Statement], true));
}

#[test]
fn af_gsn_016_what_a_linked_files_interface_does_not_publish_is_said() {
    // MX6 (c) holds for a linked file's modules as for this file's (SF4):
    // Steering has an interface, which publishes SG2 alone. SA1 is cited in
    // a second file, whose module is Suspension.
    const SUSPENSION: &str = "linked-suspension.sacm.xmi";
    let changed = |name: &str, from: &str, to: &str| {
        let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
        let text = std::fs::read_to_string(path).unwrap_or_default();
        assert!(text.contains(from), "setup: {name}");
        match xmi::read(
            text.replace(from, to).as_bytes(),
            &ReadOptions::default().with_mode(Mode::Strict),
        ) {
            Ok(output) => output.into_document(),
            Err(error) => panic!("setup: {name}: {error:?}"),
        }
    };
    let case = changed(
        "linked-case.sacm.xmi",
        "linked-steering.sacm.xmi#SA1",
        "linked-suspension.sacm.xmi#SA1",
    );
    let steering = sample(STEERING);
    let steering_view = view(&steering, "en");
    let suspension = changed(
        STEERING,
        r#"<name content="Steering" />"#,
        r#"<name content="Suspension" />"#,
    );
    let suspension_view = view(&suspension, "en");
    let mut linked = Linked::default();
    linked.read(STEERING, &steering, &steering_view);
    linked.read(SUSPENSION, &suspension, &suspension_view);
    linked.failed(ABSENT);
    let drawn = view_linked(&case, "en", &linked);
    let found: Vec<_> = wellformed::check(&case, &drawn)
        .into_iter()
        .filter(|finding| finding.rule == wellformed::Rule::AwayNotPublished)
        .collect();
    // One for each away element, with the module that file names (MX5).
    let named: Vec<(&[String], Option<String>)> = found
        .iter()
        .map(|finding| {
            (
                finding.nodes.as_slice(),
                wellformed::unpublished_module(&case, &drawn, finding),
            )
        })
        .collect();
    let each = |id: &str, module: &str| (vec![id.to_owned()], Some(module.to_owned()));
    let expected = [
        each("away_SG1", "Steering"),
        each("away_SA1", "Suspension"),
        each("away_SSn1", "Steering"),
        each("away_SC1", "Steering"),
    ];
    assert_eq!(
        named,
        expected
            .iter()
            .map(|(nodes, module)| (nodes.as_slice(), module.clone()))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        wellformed::unpublished(&case, &drawn),
        ["away_SG1", "away_SA1", "away_SSn1", "away_SC1"]
    );

    // With no interface, anything of it may be cited (§2:9.2.2).
    let text = std::fs::read_to_string(format!(
        "{}/../../testdata/sacm/{STEERING}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap_or_default();
    let from = text
        .find("    <argumentElement xmi:type=\"sacm:ArgumentPackageInterface\"")
        .expect("setup: the interface");
    let to = text.find("  </argumentPackage>").expect("setup: the end");
    let open = format!("{}{}", &text[..from], &text[to..]);
    let steering = match xmi::read(
        open.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    ) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {error:?}"),
    };
    let steering_view = view(&steering, "en");
    let case = sample("linked-case.sacm.xmi");
    let mut linked = Linked::default();
    linked.read(STEERING, &steering, &steering_view);
    let drawn = view_linked(&case, "en", &linked);
    assert!(node(&drawn, "away_SG1").3.is_some(), "setup: read through");
    assert!(wellformed::unpublished(&case, &drawn).is_empty());
}

#[test]
fn sf3_a_contract_modules_away_element_of_a_linked_file_is_not_said_outside_the_contract() {
    // Whether a module of a linked file takes part in a contract is not
    // decided: an away element of a contract module read through to one
    // names a module no binding of this file can name, so AF-GSN-024 does
    // not count it as citing what no participant publishes.
    let text = std::fs::read_to_string(format!(
        "{}/../../testdata/sacm/contract.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap_or_default()
    .replace(
        "xmi:id=\"away_provided\" isCitation=\"true\" citedElement=\"api_BG1\" assertionDeclaration=\"asCited\">",
        "xmi:id=\"away_provided\" isCitation=\"true\" assertionDeclaration=\"asCited\">\n      <citedElement href=\"linked-steering.sacm.xmi#SG1\" />",
    );
    let case = match xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    ) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {error:?}"),
    };
    let steering = sample(STEERING);
    let steering_view = view(&steering, "en");
    let mut linked = Linked::default();
    linked.read(STEERING, &steering, &steering_view);
    let drawn = view_linked(&case, "en", &linked);
    let (_, _, _, away) = node(&drawn, "away_provided");
    assert_eq!(away.and_then(|away| away.file).as_deref(), Some(STEERING));
    let outside: Vec<Vec<String>> = wellformed::check(&case, &drawn)
        .into_iter()
        .filter(|finding| finding.rule == wellformed::Rule::AwayOutsideContract)
        .map(|finding| finding.nodes)
        .collect();
    assert!(
        !outside
            .iter()
            .any(|nodes| nodes.contains(&"away_provided".to_owned())),
        "{outside:?}"
    );
}

/// SF4: the away dialog lists a linked file's module beside this file's,
/// by that file's own view, with only what its interface publishes (MX6
/// c); an element of it is cited by an `href` relative to the open file,
/// which writes strictly, reads back and reads through.
#[test]
fn sf4_an_element_of_a_linked_file_is_cited_by_href() {
    use af_gsn::ElementKind;
    use af_gsn::commands::{AddError, Refusal, add_away_linked, away_choices_linked};
    use sacm::model::ReferenceEnd;

    let mut case = sample("linked-case.sacm.xmi");
    let steering = sample(STEERING);
    let steering_view = view(&steering, "en");
    let mut linked = Linked::default();
    linked.read(STEERING, &steering, &steering_view);
    let shown = view_linked(&case, "en", &linked);

    let choices = away_choices_linked(&case, &shown, &linked, "G1");
    let module = choices
        .modules
        .iter()
        .find(|module| module.file.as_deref() == Some(STEERING))
        .expect("the linked file's module is offered");
    assert_eq!(module.package, format!("{STEERING}#pkg_steering"));
    assert_eq!(module.identifier, "Steering");
    assert!(module.interface && !module.reference.refusal.is_none());
    // SG1, SA1, SSn1 and SC1 are not published by its interface.
    assert_eq!(module.elements, [format!("{STEERING}#SG2")]);
    // Not offered without the file read, nor of this file's own modules.
    assert!(
        away_choices_linked(&case, &shown, &Linked::default(), "G1")
            .modules
            .iter()
            .all(|module| module.file.is_none())
    );

    // MX6 c: an element its interface does not publish is refused.
    let refused = |cites: &str, kind: ElementKind| {
        let mut copy = case.clone();
        match add_away_linked(&mut copy, &shown, &linked, "G1", kind, cites, false, None) {
            Err(AddError::Refused(refusal)) => {
                assert_eq!(copy, case, "nothing changed for {cites}");
                refusal
            }
            other => panic!("{cites}: {other:?}"),
        }
    };
    assert_eq!(
        refused(&format!("{STEERING}#SG1"), ElementKind::Goal),
        Refusal::AwayNotPublished
    );
    assert_eq!(
        refused(&format!("{STEERING}#SA1"), ElementKind::Goal),
        Refusal::AwayNotOfKind
    );
    assert_eq!(
        refused(&format!("{STEERING}#SG9"), ElementKind::Goal),
        Refusal::AwayNotOfKind
    );

    let added = add_away_linked(
        &mut case,
        &shown,
        &linked,
        "G1",
        ElementKind::Goal,
        &format!("{STEERING}#SG2"),
        false,
        None,
    )
    .expect("added");
    let away = case.get(added.element.as_str()).expect("the away element");
    assert!(away.cited_element().is_none(), "no id of this file");
    let hrefs: Vec<&str> = away
        .hrefs(ReferenceEnd::CitedElement)
        .iter()
        .map(|href| href.as_str())
        .collect();
    assert_eq!(hrefs, [format!("{STEERING}#SG2")]);

    // Written strictly, read back, it still reads through to SG2.
    let written = xmi::write(&case, &xmi::WriteOptions::default().with_mode(Mode::Strict))
        .expect("written strictly");
    let read = xmi::read(
        written.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    )
    .expect("read back")
    .into_document();
    assert_eq!(read, case);
    let drawn = view_linked(&read, "en", &linked);
    let (kind, identifier, _, away) = node(&drawn, &added.element);
    assert_eq!(kind, NodeKind::Goal);
    assert_eq!(identifier, "SG2");
    assert_eq!(away, self::away("SG2", "pkg_steering", "Steering"));
    assert!(codes(&drawn, &added.element).is_empty());
}

#[test]
fn w95_an_away_elements_own_text_is_cleared_against_the_linked_file_and_from_its_record() {
    // #742: AF-GSN-015 of an away element read through to a linked file is
    // repaired as one of this file's is. Made again from its record (an
    // agent's proposal accepted), no linked file is read and the element is
    // drawn neutral (AF-VIEW-020): the recorded command takes it all the same.
    use af_gsn::commands::{
        AddError, Refusal, TextSet, away_text_clearing, clear_away_text, clear_away_text_recorded,
    };
    let text = std::fs::read_to_string(format!(
        "{}/../../testdata/sacm/linked-case.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap_or_default()
    .replace(
        "<name content=\"\" />\n      <citedElement href=\"linked-steering.sacm.xmi#SG1\" />",
        "<name content=\"BrakesSafe\" />\n      <description xmi:id=\"d_away_SG1\"><content><value lang=\"en\" content=\"The brakes are safe.\" /></content></description>\n      <citedElement href=\"linked-steering.sacm.xmi#SG1\" />",
    );
    let case = match xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    ) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {error:?}"),
    };
    let steering = sample(STEERING);
    let steering_view = view(&steering, "en");
    let mut linked = Linked::default();
    linked.read(STEERING, &steering, &steering_view);
    let drawn = view_linked(&case, "en", &linked);
    assert!(away_text_clearing(&case, &drawn, "away_SG1").is_ok_and(|made| made.len() == 2));
    let mut cleared = case.clone();
    assert!(matches!(
        clear_away_text(&mut cleared, &drawn, "away_SG1"),
        Ok(TextSet::Changed(_))
    ));
    let after = view_linked(&cleared, "en", &linked);
    assert!(
        !wellformed::check(&cleared, &after)
            .iter()
            .any(|finding| finding.rule == wellformed::Rule::AwayTextDiffers)
    );

    // With no linked file read: neutral, refused as no away element, but
    // taken from the record, to the same document.
    let unread = view(&case, "en");
    assert_eq!(codes(&unread, "away_SG1"), [Code::CitesAnotherFile]);
    let mut strict = case.clone();
    assert!(matches!(
        clear_away_text(&mut strict, &unread, "away_SG1"),
        Err(AddError::Refused(Refusal::NotANode))
    ));
    let mut recorded = case.clone();
    assert!(matches!(
        clear_away_text_recorded(&mut recorded, &unread, "away_SG1"),
        Ok(TextSet::Changed(_))
    ));
    assert!(recorded == cleared);
    // A node of this file that cites nothing is no away element either way.
    assert!(matches!(
        clear_away_text_recorded(&mut case.clone(), &unread, "G1"),
        Err(AddError::Refused(Refusal::NotANode))
    ));
}
