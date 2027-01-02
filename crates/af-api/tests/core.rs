//! `af-api` against goal G4 of the diagram plan: `open` answers with a
//! revision and diagnostic counts or a refusal with its code, template,
//! arguments and location; `diagram` gives the render model at the revision;
//! `element` gives the details panel's content.

use af_api::Core;
use af_api::contract::{
    AcpGoal, AcpKind, ArgumentValue, EdgeKind, EditResult, ElementKind, NodeKind, OpenResult,
    ProblemRepair, ProblemSeverity, ProblemSource, RemovalCiter, Shape, TextRole,
};
use af_layout::{Fonts, Style};

fn testdata(path: &str) -> Vec<u8> {
    let path = format!("{}/../../testdata/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

/// `bytes` as a pattern file (TP2): its root `AssuranceCasePackage`
/// abstract, so the pattern editor's commands are taken (W65).
fn as_pattern(bytes: &[u8]) -> Vec<u8> {
    let text = String::from_utf8(bytes.to_vec()).unwrap_or_default();
    let root = "<sacm:AssuranceCasePackage ";
    assert!(text.contains(root), "setup: a root case package");
    text.replacen(root, &format!("{root}isAbstract=\"true\" "), 1)
        .into_bytes()
}

fn fonts() -> Fonts {
    Fonts::new(
        testdata("fonts/IBMPlexSans-Regular.ttf"),
        testdata("fonts/IBMPlexSans-SemiBold.ttf"),
        testdata("fonts/AFTestSansJP-Regular.ttf"),
        testdata("fonts/AFTestSansJP-SemiBold.ttf"),
        testdata("fonts/IBMPlexMono-Regular.ttf"),
    )
    .unwrap_or_else(|error| panic!("setup: {error:?}"))
}

fn core(language: &str) -> Core {
    Core::new(fonts(), Style::default(), language)
}

#[test]
fn a_file_opens_before_the_fonts_arrive_and_is_drawn_once_they_have() {
    // The desktop shell opens a file named on the command line before its
    // page has loaded the fonts.
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(!core.has_fonts());
    let opened = core.open(&testdata("sacm/sacm_example_core_argument.sacm.xmi"));
    assert!(
        matches!(
            opened,
            OpenResult::Opened {
                revision: 1,
                nodes: 8,
                edges: 7,
                ..
            }
        ),
        "{opened:?}"
    );
    assert!(core.element("cl_top").is_some());
    assert!(core.diagram().is_none(), "no layout without fonts");

    // A text size set meanwhile is the one the layout uses.
    let larger = Style {
        text_size: 17.5,
        text_line_height: 25.0,
        identifier_size: 15.0,
        identifier_line_height: 20.0,
    };
    core.set_style(larger);
    core.set_fonts(fonts());
    assert!(core.has_fonts());
    let Some(at) = core.diagram() else {
        panic!("no diagram once the fonts are in");
    };
    assert_eq!(at.revision, 1);
    assert_eq!(at.diagram.nodes.len(), 8);
    let statement = at.diagram.nodes[0]
        .text
        .iter()
        .find(|line| line.role == af_api::contract::TextRole::Statement)
        .map(|line| line.size);
    assert_eq!(statement, Some(17.5));
}

#[test]
fn opening_the_core_sample_gives_its_counts_and_diagram() {
    let mut core = core("en");
    let opened = core.open(&testdata("sacm/sacm_example_core_argument.sacm.xmi"));
    let OpenResult::Opened {
        revision,
        nodes,
        edges,
        view_codes,
        pattern,
        read_only,
    } = opened
    else {
        panic!("refused: {opened:?}");
    };
    assert_eq!(revision, 1);
    assert_eq!(pattern, None, "a case, not a pattern file");
    assert_eq!(read_only, None, "a SACM file, opened to be edited");
    // The problem list's counts (P8), read after the open (RS7): an
    // Assumption as an inference's premise (AF-GSN-004) and an undeveloped
    // Goal that is supported (AF-GSN-010); and, as information, its two
    // pieces of evidence with no location (AF-REG-002) and its texts with
    // no language (AF-LANG-001, #1307). The two cite nothing, which SCCG
    // 0.12.0 takes to name an artifact with nothing precise (EV.4) and
    // nothing controlled (EV.7): four more (#1397).
    let diagnostics = core
        .problems()
        .map(|problems| problems.counts)
        .unwrap_or_default();
    assert_eq!(
        (diagnostics.errors, diagnostics.warnings, diagnostics.infos),
        (1, 1, 7)
    );
    assert_eq!((nodes, edges, view_codes), (8, 7, 0));

    let Some(at) = core.diagram() else {
        panic!("no diagram");
    };
    assert_eq!(at.revision, 1);
    assert_eq!(at.diagram.nodes.len(), 8);
    assert_eq!(at.diagram.edges.len(), 7);
    let strategy = at.diagram.nodes.iter().find(|node| node.id == "ar_1");
    assert!(matches!(
        strategy.map(|node| node.shape),
        Some(Shape::Parallelogram { .. })
    ));
}

#[test]
fn the_large_case_counts_its_warnings_and_view_codes() {
    let mut core = core("en");
    let opened = core.open(&testdata("sacm/safety-case-sanitized-strict.sacm.xmi"));
    let OpenResult::Opened { view_codes, .. } = opened else {
        panic!("refused: {opened:?}");
    };
    let diagnostics = core
        .problems()
        .map(|problems| problems.counts)
        .unwrap_or_default();
    // SACM-MULT-001 for each Claim with two descriptions, and three
    // Strategies that support nothing (AF-GSN-008).
    assert_eq!((diagnostics.errors, diagnostics.warnings), (0, 165));
    // The 20 ArtifactReferences nothing reaches (R11).
    assert_eq!(view_codes, 20);
}

#[test]
fn a_refused_file_gives_its_code_template_arguments_and_location_and_no_diagram() {
    let mut core = core("en");
    core.open(&testdata("sacm/sacm_example_core_argument.sacm.xmi"));
    let refused = core.open(b"<?xml version=\"1.0\"?>\n<sacm:AssuranceCasePackage\n  oops");
    let OpenResult::Refused(refusal) = refused else {
        panic!("opened: {refused:?}");
    };
    assert!(refusal.code.starts_with("SACM-"), "{refusal:?}");
    assert!(refusal.template.starts_with(&refusal.code), "{refusal:?}");
    assert!(
        refusal.line.is_some() && refusal.column.is_some(),
        "{refusal:?}"
    );
    assert!(
        core.diagram().is_none(),
        "a refused file leaves nothing open"
    );
    assert!(core.element("cl_top").is_none());
    assert_eq!(core.revision(), 2);
}

#[test]
fn a_refusal_carries_its_arguments() {
    // A repeated xmi:id: the id is an argument.
    let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="C"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="twice"><name content="a"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="twice"><name content="b"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;
    let OpenResult::Refused(refusal) = core("en").open(text.as_bytes()) else {
        panic!("a repeated id was read");
    };
    assert!(
        refusal
            .arguments
            .iter()
            .any(|argument| argument.value == ArgumentValue::Text("twice".to_owned())),
        "{refusal:?}"
    );
    assert_eq!(refusal.line, Some(6), "{refusal:?}");
}

#[test]
fn a_refusal_leaves_out_libsacms_english_prose() {
    // libSACM gives the encoding of a UTF-32 file, and what a malformed
    // declaration expected, as English prose; the core sends no sentences.
    for bytes in [
        &b"<?xml version=\"1.0\" encoding=\"UTF-8\" ?x?>\n<a/>"[..],
        &b"\x00\x00\xFE\xFF\x00\x00\x00<"[..],
    ] {
        let OpenResult::Refused(refusal) = core("ja").open(bytes) else {
            panic!("read: {bytes:?}");
        };
        assert!(
            refusal
                .arguments
                .iter()
                .all(|argument| argument.name != "encoding" && argument.name != "expected"),
            "{refusal:?}"
        );
    }
}

#[test]
fn a_file_in_an_older_sacm_revision_is_refused_not_read_as_sacm_2_3() {
    // A strict read refuses SACM 2.2's namespace (SACM-XMI-008) rather than
    // reading it as SACM 2.3, which only a tolerant read does.
    let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/2.2" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="C"/>
</sacm:AssuranceCasePackage>"#;
    let OpenResult::Refused(refusal) = core("en").open(text.as_bytes()) else {
        panic!("a SACM 2.2 file was read");
    };
    assert_eq!(refusal.code, "SACM-XMI-008", "{refusal:?}");
}

#[test]
fn a_file_past_the_read_limits_is_refused() {
    // Nested deeper than libSACM's default limit of 256 (SACM-SEC-003).
    let mut text = String::from(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">"#,
    );
    text.push_str(&"<x>".repeat(300));
    text.push_str(&"</x>".repeat(300));
    text.push_str("</sacm:AssuranceCasePackage>");
    let OpenResult::Refused(refusal) = core("en").open(text.as_bytes()) else {
        panic!("a file nested 300 deep was read");
    };
    assert_eq!(refusal.code, "SACM-SEC-003", "{refusal:?}");
}

/// A case's opening tags, for the refusals below.
const CASE_OPEN: &str = r#"<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">"#;

#[test]
fn a_case_with_a_doctype_or_an_entity_is_refused() {
    // FL1, GP1: a DOCTYPE, an entity declared and used, an external entity
    // naming another file (XXE), and one that expands without end. The
    // strict read refuses each at its DOCTYPE, before any is expanded.
    let entities = [
        "<!DOCTYPE sacm:AssuranceCasePackage>",
        r#"<!DOCTYPE sacm:AssuranceCasePackage [<!ENTITY name "Expanded">]>"#,
        r#"<!DOCTYPE sacm:AssuranceCasePackage [<!ENTITY name SYSTEM "file:///etc/passwd">]>"#,
        r#"<!DOCTYPE sacm:AssuranceCasePackage [<!ENTITY a "aaaaaaaa"><!ENTITY b "&a;&a;&a;&a;&a;&a;&a;&a;"><!ENTITY name "&b;&b;&b;&b;&b;&b;&b;&b;">]>"#,
    ];
    for doctype in entities {
        let text = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n{doctype}\n{CASE_OPEN}<name content=\"&name;\"/></sacm:AssuranceCasePackage>"
        );
        let mut core = core("en");
        let OpenResult::Refused(refusal) = core.open(text.as_bytes()) else {
            panic!("read: {doctype}");
        };
        assert_eq!(refusal.code, "SACM-SEC-001", "{doctype}: {refusal:?}");
        assert!(core.counts().is_none(), "nothing open");
    }
}

/// XML allows any white space after `<?xml`; until sacm 0.7.4 a tab or a line
/// break there had a valid case refused.
#[test]
fn a_case_with_any_white_space_after_its_xml_declaration_starts_opens() {
    for space in [" ", "\t", "\n", "\r\n"] {
        let text = format!(
            "<?xml{space}version=\"1.0\" encoding=\"UTF-8\"?>\n{CASE_OPEN}</sacm:AssuranceCasePackage>"
        );
        let opened = core("en").open(text.as_bytes());
        assert!(
            matches!(opened, OpenResult::Opened { .. }),
            "{space:?}: {opened:?}"
        );
    }
}

#[test]
fn a_case_over_the_size_limit_is_refused_as_a_shell_refuses_it() {
    // SD14, GP2: libSACM refuses an input of its cap and one byte more,
    // and the refusal a shell gives for a file it found too large before
    // or while reading is that refusal.
    let max = af_api::case_bytes_max();
    assert_eq!(max, 32 * 1024 * 1024);
    let mut text = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n{CASE_OPEN}</sacm:AssuranceCasePackage>"
    )
    .into_bytes();
    let cap = usize::try_from(max).unwrap_or(usize::MAX);
    text.resize(cap + 1, b' ');
    let mut core = core("en");
    let read = core.open(&text);
    let OpenResult::Refused(refusal) = &read else {
        panic!("a file over 32 MiB was read");
    };
    assert_eq!(refusal.template, "SACM-SEC-003/input-bytes", "{refusal:?}");
    assert!(matches!(
        core.open(&testdata("sacm/sacm_example_core_argument.sacm.xmi")),
        OpenResult::Opened { .. }
    ));
    let revision = core.revision();
    assert_eq!(core.open_too_large(max + 1), read);
    assert!(core.counts().is_none(), "nothing open after it");
    assert!(core.revision() > revision);
}

#[test]
fn a_case_over_the_node_limit_is_refused() {
    // GP2: more than libSACM's million nodes.
    let mut text = format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n{CASE_OPEN}");
    text.push_str(&"<x/>".repeat(1_000_001));
    text.push_str("</sacm:AssuranceCasePackage>");
    let OpenResult::Refused(refusal) = core("en").open(text.as_bytes()) else {
        panic!("a file of a million and one nodes was read");
    };
    assert_eq!(refusal.code, "SACM-SEC-003", "{refusal:?}");
    assert_eq!(refusal.template, "SACM-SEC-003/nodes", "{refusal:?}");
}

#[test]
fn a_case_whose_read_keeps_too_many_diagnostics_is_refused() {
    // GP2, sacm 0.6.0 (LIB-SEC-022): a read counts 160 bytes and its text
    // for each diagnostic it keeps, against the same 32 MiB as the file, so
    // it keeps at most 209,715. A file far under the size cap whose read
    // would keep more is refused, and nothing is open after it. Each
    // argument package without an `xmi:id` keeps one diagnostic, of the id
    // libSACM gives it (SACM-XMI-004), and no preserved content, which
    // counts too since sacm 0.7.0 (`kept-content`, the test below).
    let case = |count: usize| {
        let mut text = format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n{CASE_OPEN}");
        text.push_str(&"<argumentPackage/>".repeat(count));
        text.push_str("</sacm:AssuranceCasePackage>");
        assert!(text.len() < 8 * 1024 * 1024, "far under the size cap");
        text
    };
    let mut core = core("en");
    let read = core.open(case(1_000).as_bytes());
    assert!(matches!(read, OpenResult::Opened { .. }), "{read:?}");
    assert!(core.counts().is_some(), "setup: a case is open");
    let read = core.open(case(220_000).as_bytes());
    let OpenResult::Refused(refusal) = &read else {
        panic!("a file whose read keeps 220,000 diagnostics was read");
    };
    assert_eq!(refusal.code, "SACM-SEC-003", "{refusal:?}");
    assert_eq!(refusal.template, "SACM-SEC-003/kept-text", "{refusal:?}");
    assert!(core.counts().is_none(), "nothing open after it");
}

#[test]
fn a_case_whose_read_keeps_too_much_preserved_content_is_refused() {
    // GP2, sacm 0.7.0 (LIB-SEC-023): a read counts 240 bytes for each
    // element preserved content keeps and 96 for each attribute, against
    // the same 32 MiB as the file, so it keeps at most 139,810 elements. One
    // preserved `<x>` keeps one diagnostic (SACM-XMI-003, read strictly)
    // and every `<y/>` in it, with none of their own, so the budget is
    // passed at an element: 150,000, which sacm 0.6.0 read, are refused,
    // and nothing is open after it.
    let case = |count: usize| {
        let mut text = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>
{CASE_OPEN}<x>"
        );
        text.push_str(&"<y/>".repeat(count));
        text.push_str("</x></sacm:AssuranceCasePackage>");
        assert!(text.len() < 1024 * 1024, "far under the size cap");
        text
    };
    let mut core = core("en");
    let read = core.open(case(1_000).as_bytes());
    assert!(matches!(read, OpenResult::Opened { .. }), "{read:?}");
    assert!(core.counts().is_some(), "setup: a case is open");
    let read = core.open(case(150_000).as_bytes());
    let OpenResult::Refused(refusal) = &read else {
        panic!("a file whose read keeps 150,000 preserved elements was read");
    };
    assert_eq!(refusal.code, "SACM-SEC-003", "{refusal:?}");
    assert_eq!(refusal.template, "SACM-SEC-003/kept-content", "{refusal:?}");
    assert!(core.counts().is_none(), "nothing open after it");
}

#[test]
fn a_file_rooted_in_emfs_xmi_namespace_is_refused_as_holding_no_package() {
    // sacm 0.6.0 (SACM23-XMI-033): a document element in EMF's XMI
    // namespace other than `XMI` holds no SACM package, which libSACM now
    // says in a template of its own. The code is the same, so the
    // interface and an agent word it as before.
    let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<xmi:Documentation xmlns:xmi="http://www.omg.org/XMI" xmlns:sacm="http://www.omg.org/spec/SACM/20220301"/>"#;
    let OpenResult::Refused(refusal) = core("en").open(text.as_bytes()) else {
        panic!("a file rooted in EMF's XMI namespace was read");
    };
    assert_eq!(refusal.code, "SACM-XMI-001", "{refusal:?}");
    assert_eq!(
        refusal.template, "SACM-XMI-001/emf-xmi-namespace-root",
        "{refusal:?}"
    );
    assert!(af_agent::meanings::meaning(&refusal.code).is_some());
}

#[test]
fn element_gives_the_details_panel_content() {
    let mut core = core("en");
    core.open(&testdata("sacm/sacm_example_core_argument.sacm.xmi"));
    let Some(details) = core.element("cl_sub_2") else {
        panic!("no cl_sub_2");
    };
    assert_eq!(details.kind, NodeKind::Goal);
    assert!(details.undeveloped);
    assert_eq!(details.identifier, "cl_sub_2");
    assert_eq!(details.name.as_deref(), Some("SubClaim_Verification"));
    assert_eq!(
        details.statement.as_deref(),
        Some("Verification activities demonstrate braking requirements are satisfied.")
    );
    assert!(details.codes.is_empty());
    assert!(
        core.element("inf_1").is_none(),
        "a relationship has no node details"
    );
    assert!(core.element("nothing").is_none());

    core.open(&testdata("sacm/safety-case-sanitized-strict.sacm.xmi"));
    let Some(reference) = core.element("REF_003") else {
        panic!("no REF_003");
    };
    assert_eq!(reference.kind, NodeKind::Neutral);
    let codes: Vec<&str> = reference
        .codes
        .iter()
        .map(|code| code.code.as_str())
        .collect();
    assert_eq!(codes, ["AF-VIEW-003"]);
}

#[test]
fn changing_the_language_changes_the_text_and_keeps_the_revision() {
    let mut core = core("en");
    core.open(&testdata("sacm/oasc-ja.sacm.xmi"));
    let statement = |core: &Core| core.element("G1").and_then(|details| details.statement);
    assert_eq!(
        statement(&core).as_deref(),
        Some("The autonomous vehicle is safe enough to deploy.")
    );
    let before = core.diagram().map(|at| at.diagram);
    core.set_language("ja");
    assert_eq!(
        statement(&core).as_deref(),
        Some("自動運転車は導入するのに十分安全である。")
    );
    let after = core.diagram();
    assert_eq!(after.as_ref().map(|at| at.revision), Some(1));
    assert_ne!(
        after.map(|at| at.diagram),
        before,
        "the diagram was not laid out again"
    );
}

#[test]
fn the_contract_serializes_in_camel_case_with_tags() {
    let mut core = core("en");
    let opened = core.open(&testdata("sacm/sacm_example_core_argument.sacm.xmi"));
    let json = serde_json::to_value(&opened).unwrap_or_default();
    assert_eq!(json["result"], "opened");
    assert_eq!(json["viewCodes"], 0);
    // The problem list is read after the open, its counts with it (RS7).
    assert_eq!(json.get("diagnostics"), None);
    let diagram = serde_json::to_value(core.diagram()).unwrap_or_default();
    let node = &diagram["diagram"]["nodes"][0];
    assert_eq!(node["kind"], "goal");
    assert_eq!(node["shape"]["type"], "rectangle");
    assert_eq!(diagram["diagram"]["edges"][0]["kind"], "supportedBy");
    assert_eq!(diagram["diagram"]["edges"][0]["arrowhead"], "filled");
}

#[test]
fn the_borrowed_diagram_serializes_exactly_as_the_contract_type() {
    let mut core = core("en");
    core.open(&testdata("sacm/sacm_example_core_argument.sacm.xmi"));
    let owned = serde_json::to_value(core.diagram()).unwrap_or_default();
    let borrowed = serde_json::to_value(core.diagram_ref()).unwrap_or_default();
    assert!(owned.is_object());
    assert_eq!(owned, borrowed);
}

#[test]
fn the_layout_number_changes_with_the_language_and_text_size_but_not_otherwise() {
    let mut core = core("en");
    core.open(&testdata("sacm/sacm_example_core_argument.sacm.xmi"));
    let layout = |core: &mut Core| core.diagram().map(|at| (at.revision, at.layout));
    let first = layout(&mut core);
    assert_eq!(layout(&mut core), first, "asking again is the same layout");
    core.set_language("ja");
    let second = layout(&mut core);
    assert_eq!(
        second.map(|(revision, _)| revision),
        first.map(|(revision, _)| revision)
    );
    assert_ne!(second, first);
    core.set_style(Style::default());
    assert_eq!(
        layout(&mut core),
        second,
        "an unchanged style lays nothing out again"
    );
    core.set_style(Style {
        text_size: 16.0,
        ..Style::default()
    });
    assert_ne!(layout(&mut core), second);
}

#[test]
fn the_outline_is_the_diagrams_tree_with_context_before_what_supports() {
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(core.outline().is_none(), "nothing is open");
    assert!(core.packages().is_empty());
    core.open(&testdata("sacm/sacm_example_core_argument.sacm.xmi"));
    let Some(outline) = core.outline() else {
        panic!("no outline");
    };
    assert_eq!(outline.revision, 1);
    let rows: Vec<(&str, u32)> = outline
        .rows
        .iter()
        .map(|row| (row.id.as_str(), row.level))
        .collect();
    assert_eq!(
        rows,
        [
            ("cl_top", 1),
            ("ctx_1", 2),
            ("ar_1", 2),
            ("cl_sub_1", 3),
            ("cl_assumption_1", 4),
            ("ev_1", 4),
            ("cl_sub_2", 3),
            ("ev_2", 4),
        ]
    );
    assert_eq!(outline.rows[2].kind, NodeKind::Strategy);
    assert_eq!(outline.rows[0].name.as_deref(), Some("TopClaim"));
}

#[test]
fn every_node_of_every_sample_has_one_row_of_its_own_in_the_outline() {
    for name in [
        "sample.sacm.xmi",
        "open-autonomy-safety-case.updated.v2.sacm.xmi",
        "oasc-ja.sacm.xmi",
        "safety-case-sanitized-strict.sacm.xmi",
    ] {
        let mut core = Core::without_fonts(Style::default(), "en");
        let OpenResult::Opened { nodes, .. } = core.open(&testdata(&format!("sacm/{name}"))) else {
            panic!("{name}: refused");
        };
        let rows = core
            .outline()
            .map(|outline| outline.rows)
            .unwrap_or_default();
        // A node under several parents is listed again under the others, as
        // a reference (SP8): each node has one row of its own.
        let own: Vec<_> = rows.iter().filter(|row| !row.reference).collect();
        assert_eq!(own.len(), nodes as usize, "{name}");
        let mut ids: Vec<&str> = own.iter().map(|row| row.id.as_str()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), nodes as usize, "{name}: a node twice");
        // A reference repeats a node that has a row of its own.
        assert!(
            rows.iter()
                .filter(|row| row.reference)
                .all(|row| ids.contains(&row.id.as_str())),
            "{name}"
        );
        // A row is a root, or at most one level under the row before it.
        assert_eq!(rows.first().map(|row| row.level), Some(1), "{name}");
        for pair in rows.windows(2) {
            assert!(
                pair[1].level >= 1 && pair[1].level <= pair[0].level + 1,
                "{name}"
            );
        }
    }
}

#[test]
fn the_packages_of_the_core_sample_are_listed_with_what_they_hold() {
    let mut core = Core::without_fonts(Style::default(), "en");
    core.open(&testdata("sacm/sacm_example_core_argument.sacm.xmi"));
    let packages = core.packages();
    assert!(!packages.is_empty());
    assert_eq!(packages[0].level, 1);
    assert!(
        packages
            .iter()
            .any(|package| package.kind == "ArgumentPackage" && package.elements > 0)
    );
    for pair in packages.windows(2) {
        assert!(pair[1].level <= pair[0].level + 1);
    }
    core.close();
    assert!(core.packages().is_empty());
    assert!(core.outline().is_none());
}

#[test]
fn relationship_gives_the_details_panel_content() {
    let mut core = core("en");
    core.open(&testdata("sacm/challenges.sacm.xmi"));

    // An inference with a Strategy: its ends as SACM names them.
    let Some(inference) = core.relationship("i_hazards") else {
        panic!("no i_hazards");
    };
    assert_eq!(inference.class, "AssertedInference");
    assert_eq!(inference.kind, EdgeKind::SupportedBy);
    assert_eq!(
        inference.target.as_ref().map(|end| end.id.as_str()),
        Some("g_top")
    );
    assert_eq!(
        inference.target.as_ref().and_then(|end| end.node),
        Some(NodeKind::Goal)
    );
    let sources: Vec<&str> = inference
        .sources
        .iter()
        .map(|end| end.id.as_str())
        .collect();
    assert_eq!(sources, ["g_trap", "g_moving"]);
    let reasoning = inference.reasoning.as_ref();
    assert_eq!(reasoning.and_then(|end| end.node), Some(NodeKind::Strategy));
    assert!(inference.codes.is_empty());

    // A challenge of a relationship: its target is that relationship.
    let Some(challenge) = core.relationship("k_sample") else {
        panic!("no k_sample");
    };
    assert_eq!(challenge.kind, EdgeKind::Challenge);
    let Some(target) = challenge.target else {
        panic!("k_sample has no target");
    };
    assert_eq!(target.id, "e_trials");
    assert!(target.relationship);
    assert_eq!(target.node, None);
    assert_eq!(target.identifier, None);

    assert!(
        core.relationship("g_top").is_none(),
        "a node is no relationship"
    );
    assert!(core.relationship("nothing").is_none());

    let diagram = serde_json::to_value(core.diagram()).unwrap_or_default();
    let edges = diagram["diagram"]["edges"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let Some(edge) = edges.iter().find(|edge| edge["relationship"] == "k_sample") else {
        panic!("no edge of k_sample");
    };
    assert_eq!(edge["kind"], "challenge");
    assert_eq!(edge["line"], "dashed");
    assert_eq!(edge["arrowhead"], "open");
    assert_eq!(edge["toRelationship"], true);
}

#[test]
fn an_add_from_the_menu_is_drawn_at_a_new_revision_and_undo_takes_it_back() {
    use af_api::contract::{EditResult, ElementKind, History};
    let mut core = core("en");
    assert!(core.add_choices(None).is_none(), "nothing open");
    assert!(matches!(core.undo(), EditResult::Refused { ref code } if code == "AF-EDIT-007"));
    core.open(&testdata("sacm/sacm_example_core_argument.sacm.xmi"));
    assert_eq!(
        core.history(),
        History {
            revision: 1,
            can_undo: false,
            can_redo: false,
            undoes: None,
            modified: false,
            proposal: None,
            review_modified: false,
            review_revision: 0,
            pattern: None,
            rebasing: 0,
            read_only: None,
            takes_back: None,
            takes_back_at: None,
        }
    );

    // A Solution is a leaf; the top claim takes any of the six.
    let leaf = core
        .add_choices(Some("ev_1"))
        .unwrap_or_else(|| panic!("open"));
    assert_eq!(leaf.revision, 1);
    assert!(
        leaf.choices
            .iter()
            .all(|choice| choice.refusal.as_deref() == Some("AF-EDIT-001"))
    );
    let top = core
        .add_choices(Some("cl_top"))
        .unwrap_or_else(|| panic!("open"));
    let kinds: Vec<ElementKind> = top.choices.iter().map(|choice| choice.kind).collect();
    assert_eq!(
        kinds,
        [
            ElementKind::Goal,
            ElementKind::Strategy,
            ElementKind::Solution,
            ElementKind::Context,
            ElementKind::Assumption,
            ElementKind::Justification
        ]
    );
    assert!(top.choices.iter().all(|choice| choice.refusal.is_none()));
    assert!(matches!(
        core.add(Some("ev_1"), ElementKind::Goal, 1),
        EditResult::Refused { ref code } if code == "AF-EDIT-001"
    ));
    assert_eq!(core.revision(), 1, "a refused add makes no revision");
    // An add chosen from a menu of another revision is refused, and changes nothing.
    assert!(matches!(
        core.add(Some("cl_top"), ElementKind::Context, 0),
        EditResult::Refused { ref code } if code == "AF-EDIT-009"
    ));
    assert_eq!(core.revision(), 1);

    let before = core.diagram().unwrap_or_else(|| panic!("diagram"));
    let EditResult::Applied {
        revision, element, ..
    } = core.add(Some("cl_top"), ElementKind::Context, 1)
    else {
        panic!("not added");
    };
    let element = element.unwrap_or_default();
    assert_eq!(revision, 2);
    let after = core.diagram().unwrap_or_else(|| panic!("diagram"));
    assert_eq!(after.revision, 2);
    assert!(after.layout > before.layout);
    assert_eq!(after.diagram.nodes.len(), before.diagram.nodes.len() + 1);
    assert!(after.diagram.edges.iter().any(|edge| edge.from == "cl_top"
        && edge.to == element
        && edge.kind == EdgeKind::InContextOf));
    let details = core.element(&element).unwrap_or_else(|| panic!("details"));
    assert_eq!(details.kind, NodeKind::Context);
    assert_eq!(details.identifier, "C1");
    assert_eq!(core.outline().map(|outline| outline.revision), Some(2));
    assert_eq!(
        core.history(),
        History {
            revision: 2,
            can_undo: true,
            can_redo: false,
            undoes: Some(2),
            modified: true,
            proposal: None,
            review_modified: false,
            review_revision: 0,
            pattern: None,
            rebasing: 0,
            read_only: None,
            takes_back: None,
            takes_back_at: None,
        }
    );

    // Undo and redo are revisions of their own.
    assert!(matches!(
        core.undo(),
        EditResult::Applied {
            revision: 3,
            element: None,
            ..
        }
    ));
    assert!(core.element(&element).is_none());
    assert_eq!(
        core.diagram().map(|at| at.diagram.nodes.len()),
        Some(before.diagram.nodes.len())
    );
    assert!(matches!(
        core.redo(),
        EditResult::Applied { revision: 4, .. }
    ));
    assert!(core.element(&element).is_some());
    assert!(matches!(core.redo(), EditResult::Refused { ref code } if code == "AF-EDIT-008"));

    // A file opened after is at a later revision still.
    let reopened = core.open(&testdata("sacm/sample.sacm.xmi"));
    assert!(
        matches!(reopened, OpenResult::Opened { revision: 5, .. }),
        "{reopened:?}"
    );
    assert!(!core.history().can_undo, "the history is the file's");
}

#[test]
fn a_removal_lists_what_goes_and_undo_brings_it_back() {
    use af_api::contract::EditResult;
    let mut core = core("en");
    assert!(core.removal("cl_top").is_none(), "nothing open");
    assert!(matches!(
        core.remove("cl_top", 0),
        EditResult::Refused { ref code } if code == "AF-EDIT-007"
    ));
    core.open(&testdata("sacm/sacm_example_core_argument.sacm.xmi"));
    let before = core.diagram().unwrap_or_else(|| panic!("diagram"));

    let removal = core.removal("cl_sub_1").unwrap_or_else(|| panic!("open"));
    assert_eq!(removal.revision, 1);
    assert_eq!(removal.refusal, None);
    assert_eq!(removal.nodes[0].id, "cl_sub_1");
    assert!(removal.nodes.len() > 1, "{:?}", removal.nodes);
    let unknown = core.removal("nothing").unwrap_or_else(|| panic!("open"));
    assert_eq!(unknown.refusal.as_deref(), Some("AF-EDIT-011"));
    assert!(unknown.nodes.is_empty());

    // A removal shown at another revision is refused.
    assert!(matches!(
        core.remove("cl_sub_1", 0),
        EditResult::Refused { ref code } if code == "AF-EDIT-009"
    ));
    let EditResult::Applied {
        revision,
        element,
        deleted,
        ..
    } = core.remove("cl_sub_1", 1)
    else {
        panic!("not removed");
    };
    assert_eq!(revision, 2);
    // The node it was drawn under is selected.
    assert!(element.is_some());
    assert!(deleted.iter().any(|id| id == "cl_sub_1"));
    let after = core.diagram().unwrap_or_else(|| panic!("diagram"));
    assert_eq!(
        after.diagram.nodes.len(),
        before.diagram.nodes.len() - removal.nodes.len()
    );
    for node in &removal.nodes {
        assert!(core.element(&node.id).is_none(), "{}", node.id);
    }
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert_eq!(
        core.diagram().map(|at| at.diagram.nodes.len()),
        Some(before.diagram.nodes.len())
    );
}

#[test]
fn a_text_set_in_element_properties_is_drawn_at_a_new_revision_and_undo_takes_it_back() {
    use af_api::contract::{EditResult, TextField};
    let mut core = core("en");
    assert!(matches!(
        core.set_text("cl_top", TextField::Name, "x"),
        EditResult::Refused { ref code } if code == "AF-EDIT-007"
    ));
    core.open(&testdata("sacm/sacm_example_core_argument.sacm.xmi"));
    let was = core.element("cl_top").unwrap_or_else(|| panic!("cl_top"));

    for (field, text) in [
        (TextField::Identifier, "G1"),
        (TextField::Name, "Braking is safe"),
        (
            TextField::Statement,
            "The braking function is acceptably safe.",
        ),
    ] {
        assert!(
            matches!(
                core.set_text("cl_top", field, text),
                EditResult::Applied { element: None, .. }
            ),
            "{field:?}"
        );
    }
    assert_eq!(core.history().revision, 4);
    let now = core.element("cl_top").unwrap_or_else(|| panic!("cl_top"));
    assert_eq!(now.identifier, "G1");
    assert_eq!(now.name.as_deref(), Some("Braking is safe"));
    assert_eq!(
        now.statement.as_deref(),
        Some("The braking function is acceptably safe.")
    );
    // The diagram and the outline are of the new text.
    let diagram = core.diagram().unwrap_or_else(|| panic!("open"));
    let drawn = diagram
        .diagram
        .nodes
        .iter()
        .find(|node| node.id == "cl_top")
        .unwrap_or_else(|| panic!("cl_top is drawn"));
    assert!(drawn.text.iter().any(|line| line.text == "G1"));
    let outline = core.outline().unwrap_or_else(|| panic!("open"));
    assert!(outline.rows.iter().any(|row| row.identifier == "G1"));

    // The same text again is no command; a refusal is none either.
    assert_eq!(
        core.set_text("cl_top", TextField::Name, "Braking is safe"),
        EditResult::Unchanged
    );
    assert!(matches!(
        core.set_text("cl_top", TextField::Identifier, ""),
        EditResult::Refused { ref code } if code == "AF-EDIT-012"
    ));
    assert!(matches!(
        core.set_text("cl_top", TextField::Identifier, "cl_sub_2"),
        EditResult::Refused { ref code } if code == "AF-EDIT-013"
    ));
    assert_eq!(core.history().revision, 4);

    // Each text is one undo step.
    for _ in 0..3 {
        assert!(matches!(core.undo(), EditResult::Applied { .. }));
    }
    assert!(!core.history().can_undo);
    assert_eq!(core.element("cl_top"), Some(was));
}

#[test]
fn the_problem_list_names_its_elements_follows_an_edit_and_its_undo() {
    let mut core = core("en");
    let opened = core.open(&testdata("sacm/sacm_example_core_argument.sacm.xmi"));
    assert!(
        matches!(opened, OpenResult::Opened { .. }),
        "refused: {opened:?}"
    );
    let Some(before) = core.problems() else {
        panic!("no problems list");
    };
    assert_eq!(before.revision, 1);
    assert_eq!((before.counts.errors, before.counts.warnings), (1, 1));
    let first = &before.problems[0];
    assert_eq!(first.code, "AF-GSN-004");
    assert_eq!(first.source, ProblemSource::Gsn);
    assert_eq!(first.severity, ProblemSeverity::Error);
    assert_eq!(first.requirement.as_deref(), Some("GSN3-CORE-015"));
    let named: Vec<(&str, Option<&str>, Option<NodeKind>)> = first
        .elements
        .iter()
        .map(|element| {
            (
                element.id.as_str(),
                element.identifier.as_deref(),
                element.kind,
            )
        })
        .collect();
    assert_eq!(
        named,
        [
            ("cl_sub_1", Some("cl_sub_1"), Some(NodeKind::Goal)),
            (
                "cl_assumption_1",
                Some("cl_assumption_1"),
                Some(NodeKind::Assumption)
            ),
        ]
    );

    // A Strategy added alone supports nothing yet: a warning, at the new
    // revision. Undo takes it back.
    let revision = core.revision();
    let EditResult::Applied {
        element: Some(strategy),
        ..
    } = core.add(Some("cl_top"), ElementKind::Strategy, revision)
    else {
        panic!("not added");
    };
    let Some(after) = core.problems() else {
        panic!("no problems list");
    };
    assert_eq!(after.revision, revision + 1);
    assert_eq!(after.counts.warnings, 2);
    assert!(
        after
            .problems
            .iter()
            .any(|problem| problem.code == "AF-GSN-008"
                && problem.elements.first().map(|element| element.id.as_str())
                    == Some(strategy.as_str()))
    );
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    let Some(undone) = core.problems() else {
        panic!("no problems list");
    };
    assert_eq!(undone.problems, before.problems);

    core.close();
    assert!(core.problems().is_none());
}

#[test]
fn a_move_says_where_a_node_may_go_and_undo_takes_it_back() {
    use af_api::contract::EditResult;
    let mut core = core("en");
    assert!(core.move_targets("ev_2").is_none(), "nothing open");
    assert!(matches!(
        core.move_node("ev_2", Some("cl_sub_1"), 0),
        EditResult::Refused { ref code } if code == "AF-EDIT-007"
    ));
    core.open(&testdata("sacm/sacm_example_core_argument.sacm.xmi"));
    let under = |core: &mut Core, parent: &str| {
        let diagram = core.diagram().unwrap_or_else(|| panic!("diagram")).diagram;
        diagram
            .edges
            .iter()
            .any(|edge| edge.from == parent && edge.to == "ev_2")
    };
    assert!(under(&mut core, "cl_sub_2"));

    let targets = core.move_targets("ev_2").unwrap_or_else(|| panic!("open"));
    assert_eq!((targets.revision, targets.refusal.as_deref()), (1, None));
    // Evidence is not a top-level element.
    assert_eq!(targets.canvas.as_deref(), Some("AF-EDIT-006"));
    let refusal = |id: &str| {
        targets
            .nodes
            .iter()
            .find(|target| target.id == id)
            .unwrap_or_else(|| panic!("{id}"))
            .refusal
            .as_deref()
    };
    assert_eq!(refusal("cl_sub_1"), None);
    assert_eq!(refusal("cl_sub_2"), Some("AF-EDIT-019"));
    assert_eq!(refusal("ev_2"), Some("AF-EDIT-018"));
    assert_eq!(refusal("ar_1"), Some("AF-EDIT-003"));
    assert_eq!(refusal("ev_1"), Some("AF-EDIT-001"));
    let unknown = core
        .move_targets("nothing")
        .unwrap_or_else(|| panic!("open"));
    assert_eq!(unknown.refusal.as_deref(), Some("AF-EDIT-011"));
    assert!(unknown.nodes.is_empty());

    // Targets shown at another revision, and a place that was refused.
    assert!(matches!(
        core.move_node("ev_2", Some("cl_sub_1"), 0),
        EditResult::Refused { ref code } if code == "AF-EDIT-009"
    ));
    assert!(matches!(
        core.move_node("ev_2", Some("ar_1"), 1),
        EditResult::Refused { ref code } if code == "AF-EDIT-003"
    ));
    let EditResult::Applied {
        revision,
        element,
        created,
        deleted,
        ..
    } = core.move_node("ev_2", Some("cl_sub_1"), 1)
    else {
        panic!("not moved");
    };
    assert_eq!(revision, 2);
    // The node moved stays selected, and its line was given a new end.
    assert_eq!(element.as_deref(), Some("ev_2"));
    assert!(created.is_empty() && deleted.is_empty());
    assert!(under(&mut core, "cl_sub_1") && !under(&mut core, "cl_sub_2"));

    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert!(under(&mut core, "cl_sub_2") && !under(&mut core, "cl_sub_1"));
}

#[test]
fn a_connection_says_where_a_node_may_go_and_undo_takes_it_back() {
    use af_api::contract::EditResult;
    let mut core = core("en");
    assert!(core.connect_targets("ev_2").is_none(), "nothing open");
    assert!(matches!(
        core.connect_node("ev_2", "cl_sub_1", None, 0),
        EditResult::Refused { ref code } if code == "AF-EDIT-007"
    ));
    core.open(&testdata("sacm/sacm_example_core_argument.sacm.xmi"));
    let under = |core: &mut Core, parent: &str| {
        let diagram = core.diagram().unwrap_or_else(|| panic!("diagram")).diagram;
        diagram
            .edges
            .iter()
            .any(|edge| edge.from == parent && edge.to == "ev_2")
    };
    assert!(under(&mut core, "cl_sub_2"));

    let targets = core
        .connect_targets("ev_2")
        .unwrap_or_else(|| panic!("open"));
    assert_eq!((targets.revision, targets.refusal.as_deref()), (1, None));
    let refusal = |id: &str| {
        targets
            .nodes
            .iter()
            .find(|target| target.id == id)
            .unwrap_or_else(|| panic!("{id}"))
            .refusal
            .as_deref()
    };
    assert_eq!(refusal("cl_sub_1"), None);
    assert_eq!(refusal("cl_sub_2"), Some("AF-EDIT-019"));
    assert_eq!(refusal("ev_2"), Some("AF-EDIT-018"));
    assert_eq!(refusal("ar_1"), Some("AF-EDIT-003"));
    assert_eq!(refusal("ev_1"), Some("AF-EDIT-001"));
    // A Strategy is not connected. The top claim, under nothing, may be
    // given its first parent (#1324): here every node is under it.
    let strategy = core
        .connect_targets("ar_1")
        .unwrap_or_else(|| panic!("open"));
    assert_eq!(strategy.refusal.as_deref(), Some("AF-EDIT-048"));
    assert!(strategy.nodes.is_empty());
    let top = core
        .connect_targets("cl_top")
        .unwrap_or_else(|| panic!("open"));
    assert_eq!(top.refusal, None);
    assert!(top.nodes.iter().all(|target| target.refusal.is_some()));
    // A node of this case's own module takes the line its kind takes.
    let place = targets
        .nodes
        .iter()
        .find(|target| target.id == "cl_sub_1")
        .unwrap_or_else(|| panic!("cl_sub_1"));
    assert!(place.support && !place.context && !place.cites && place.reuses.is_none());

    assert!(matches!(
        core.connect_node("ev_2", "cl_sub_1", None, 0),
        EditResult::Refused { ref code } if code == "AF-EDIT-009"
    ));
    assert!(matches!(
        core.connect_node("ev_2", "ar_1", None, 1),
        EditResult::Refused { ref code } if code == "AF-EDIT-003"
    ));
    let EditResult::Applied {
        revision,
        element,
        created,
        deleted,
        ..
    } = core.connect_node("ev_2", "cl_sub_1", None, 1)
    else {
        panic!("not connected");
    };
    assert_eq!(revision, 2);
    // The node connected is selected; one relationship made, nothing gone.
    assert_eq!(element.as_deref(), Some("ev_2"));
    assert_eq!(created.len(), 1);
    assert!(deleted.is_empty());
    assert!(under(&mut core, "cl_sub_1") && under(&mut core, "cl_sub_2"));

    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert!(under(&mut core, "cl_sub_2") && !under(&mut core, "cl_sub_1"));
}

#[test]
fn a_child_is_connected_from_its_parent_citing_another_module_and_undo_takes_it_back() {
    use af_api::contract::EditResult;
    let mut core = core("en");
    assert!(core.connect_children("G1").is_none(), "nothing open");
    assert!(matches!(
        core.connect_child("G1", "SSn1", None, 0),
        EditResult::Refused { ref code } if code == "AF-EDIT-007"
    ));
    core.open(&testdata("sacm/modular-public.sacm.xmi"));
    // away_steering, under G1, cites SG1: SG1 is there already.
    let first = core
        .connect_children("G1")
        .unwrap_or_else(|| panic!("open"));
    assert_eq!(
        first
            .nodes
            .iter()
            .find(|target| target.id == "SG1")
            .and_then(|target| target.refusal.as_deref()),
        Some("AF-EDIT-019")
    );
    // Removed, SG1 is cited by a new away goal.
    assert!(matches!(
        core.remove("away_steering", 1),
        EditResult::Applied { .. }
    ));
    let children = core
        .connect_children("G1")
        .unwrap_or_else(|| panic!("open"));
    assert_eq!((children.revision, children.refusal.as_deref()), (2, None));
    let target = |id: &str| {
        children
            .nodes
            .iter()
            .find(|target| target.id == id)
            .unwrap_or_else(|| panic!("{id}"))
            .clone()
    };
    // Another module's solution: cited by a new away solution, in support.
    let solution = target("SSn1");
    assert_eq!(solution.refusal, None);
    assert!(solution.cites && solution.support && !solution.context);
    // Another module's goal: either line, asked.
    let goal = target("SG1");
    assert!(goal.cites && goal.support && goal.context);
    // Unpublished by its module's interface (MX6).
    assert_eq!(target("BC1").refusal.as_deref(), Some("AF-EDIT-073"));
    // A leaf takes nothing under it.
    let leaf = core
        .connect_children("SSn1")
        .unwrap_or_else(|| panic!("open"));
    assert!(leaf.refusal.is_some() && leaf.nodes.is_empty());

    assert!(matches!(
        core.connect_child("G1", "SSn1", None, 0),
        EditResult::Refused { ref code } if code == "AF-EDIT-009"
    ));
    // The goal's line is not said: refused, nothing made.
    assert!(matches!(
        core.connect_child("G1", "SG1", None, 2),
        EditResult::Refused { ref code } if code == "AF-EDIT-049"
    ));
    let EditResult::Applied {
        revision, element, ..
    } = core.connect_child("G1", "SG1", Some(true), 2)
    else {
        panic!("not connected");
    };
    assert_eq!(revision, 3);
    // The away goal made is selected, as context of G1.
    let made = element.unwrap_or_else(|| panic!("an element"));
    let diagram = core.diagram().unwrap_or_else(|| panic!("diagram")).diagram;
    assert!(
        diagram
            .nodes
            .iter()
            .any(|node| node.id == made && node.away.is_some())
    );
    assert!(diagram.edges.iter().any(|edge| edge.from == "G1"
        && edge.to == made
        && edge.kind == af_api::contract::EdgeKind::InContextOf));

    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    let diagram = core.diagram().unwrap_or_else(|| panic!("diagram")).diagram;
    assert!(!diagram.nodes.iter().any(|node| node.id == made));
}

#[test]
fn the_uninstantiated_mark_is_set_and_drawn_and_undo_takes_it_back() {
    use af_api::contract::{Decorator, EditResult};
    let mut core = core("en");
    assert!(matches!(
        core.set_uninstantiated("cl_top", true, 0),
        EditResult::Refused { ref code } if code == "AF-EDIT-007"
    ));
    core.open(&as_pattern(&testdata(
        "sacm/sacm_example_core_argument.sacm.xmi",
    )));
    let triangles = |core: &mut Core, id: &str| {
        core.diagram()
            .and_then(|at| at.diagram.nodes.into_iter().find(|node| node.id == id))
            .map(|node| {
                node.decorators
                    .iter()
                    .filter(|decorator| matches!(decorator, Decorator::Uninstantiated { .. }))
                    .count()
            })
    };
    // Any GSN element; cl_sub_2 is undeveloped, so the marks are overlaid.
    for id in ["cl_top", "ar_1", "ev_1", "ctx_1", "cl_sub_2"] {
        let details = core.element(id).unwrap_or_else(|| panic!("{id}"));
        assert!(!details.uninstantiated, "{id}");
        assert_eq!(details.uninstantiated_refusal, None, "{id}");
        assert_eq!(triangles(&mut core, id), Some(0), "{id}");
    }
    // Asked at another revision, it is refused.
    assert!(matches!(
        core.set_uninstantiated("cl_top", true, 0),
        EditResult::Refused { ref code } if code == "AF-EDIT-009"
    ));
    let EditResult::Applied {
        revision,
        created,
        deleted,
        ..
    } = core.set_uninstantiated("cl_top", true, 1)
    else {
        panic!("not marked");
    };
    assert_eq!(revision, 2);
    assert!(created.is_empty() && deleted.is_empty());
    assert!(
        core.element("cl_top")
            .is_some_and(|details| details.uninstantiated)
    );
    assert_eq!(triangles(&mut core, "cl_top"), Some(1));
    assert!(matches!(
        core.set_uninstantiated("cl_top", true, 2),
        EditResult::Unchanged
    ));
    assert!(matches!(
        core.set_uninstantiated("cl_sub_2", true, 2),
        EditResult::Applied { revision: 3, .. }
    ));
    let diagram = core.diagram().map(|at| at.diagram);
    let sub = diagram
        .as_ref()
        .and_then(|diagram| diagram.nodes.iter().find(|node| node.id == "cl_sub_2"));
    let centres: Vec<_> = sub
        .map(|node| {
            node.decorators
                .iter()
                .filter_map(|decorator| match decorator {
                    Decorator::Undeveloped { centre, .. }
                    | Decorator::Uninstantiated { centre, .. } => Some((centre.x, centre.y)),
                    Decorator::Letter { .. }
                    | Decorator::Defeated { .. }
                    | Decorator::Public { .. }
                    | Decorator::Contract { .. }
                    | Decorator::Connector { .. }
                    | Decorator::ChoiceLabel { .. } => None,
                })
                .collect()
        })
        .unwrap_or_default();
    assert_eq!(centres.len(), 2, "the diamond and the triangle");
    assert_eq!(centres[0], centres[1], "about one centre");
    // The view no longer codes a node's mark.
    let codes = core
        .element("cl_top")
        .map(|details| details.codes)
        .unwrap_or_default();
    assert!(codes.is_empty(), "{codes:?}");
    // Undo takes each back, one step each.
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert_eq!(triangles(&mut core, "cl_sub_2"), Some(0));
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert_eq!(triangles(&mut core, "cl_top"), Some(0));
    assert!(
        core.element("cl_top")
            .is_some_and(|details| !details.uninstantiated)
    );
    assert!(matches!(core.redo(), EditResult::Applied { .. }));
    assert_eq!(triangles(&mut core, "cl_top"), Some(1));
    assert!(matches!(
        core.set_uninstantiated("cl_top", false, core.revision()),
        EditResult::Applied { .. }
    ));
    assert_eq!(triangles(&mut core, "cl_top"), Some(0));
    assert!(matches!(
        core.set_uninstantiated("nothing", true, core.revision()),
        EditResult::Refused { ref code } if code == "AF-EDIT-011"
    ));
}

#[test]
fn the_undeveloped_mark_is_set_where_it_can_be_and_a_wrong_join_is_repaired() {
    use af_api::contract::EditResult;
    let mut core = core("en");
    assert!(matches!(
        core.set_undeveloped("cl_sub_2", false, 0),
        EditResult::Refused { ref code } if code == "AF-EDIT-007"
    ));
    core.open(&testdata("sacm/sacm_example_core_argument.sacm.xmi"));
    let refusal = |core: &Core, id: &str| {
        core.element(id)
            .unwrap_or_else(|| panic!("{id}"))
            .undeveloped_refusal
    };
    // A stale mark is cleared; a supported Goal is not marked again.
    assert_eq!(refusal(&core, "cl_sub_2"), None);
    assert_eq!(refusal(&core, "cl_top").as_deref(), Some("AF-EDIT-022"));
    assert_eq!(refusal(&core, "ev_1").as_deref(), Some("AF-EDIT-021"));
    assert!(matches!(
        core.set_undeveloped("cl_top", true, 1),
        EditResult::Refused { ref code } if code == "AF-EDIT-022"
    ));
    assert!(matches!(
        core.set_undeveloped("cl_sub_2", true, 1),
        EditResult::Unchanged
    ));
    // Asked at another revision, it is refused.
    assert!(matches!(
        core.set_undeveloped("cl_sub_2", false, 0),
        EditResult::Refused { ref code } if code == "AF-EDIT-009"
    ));
    assert!(matches!(
        core.set_undeveloped("cl_sub_2", false, 1),
        EditResult::Applied { revision: 2, .. }
    ));
    assert_eq!(
        core.element("cl_sub_2").map(|details| details.undeveloped),
        Some(false)
    );
    assert_eq!(refusal(&core, "cl_sub_2").as_deref(), Some("AF-EDIT-022"));

    // The example's Assumption is joined by a support line: the problem
    // that reports it offers the repair.
    let problems = core.problems().unwrap_or_else(|| panic!("open"));
    let wrong: Vec<_> = problems
        .problems
        .iter()
        .filter(|problem| problem.code == "AF-GSN-004")
        .collect();
    assert_eq!(wrong.len(), 1);
    let (element, relationship) = match wrong[0].repairs.as_slice() {
        [
            ProblemRepair::MakeContext {
                element,
                relationship,
                ..
            },
        ] => (element.clone(), relationship.clone()),
        other => panic!("repairs: {other:?}"),
    };
    assert_eq!(
        (element.as_str(), relationship.as_str()),
        ("cl_assumption_1", "inf_2")
    );
    assert!(
        problems
            .problems
            .iter()
            // AF-LANG-001's repair opens the dialog that tags the texts with no language (#1307).
            .all(|problem| problem.code == "AF-GSN-004"
                || problem.code == "AF-LANG-001"
                || problem.repairs.is_empty())
    );
    assert!(matches!(
        core.repair_join(&element, &relationship, 1),
        EditResult::Refused { ref code } if code == "AF-EDIT-009"
    ));
    let EditResult::Applied { element, .. } = core.repair_join(&element, &relationship, 2) else {
        panic!("not repaired");
    };
    assert_eq!(element.as_deref(), Some("cl_assumption_1"));
    let after = core.problems().unwrap_or_else(|| panic!("open"));
    assert!(
        after
            .problems
            .iter()
            .all(|problem| problem.code != "AF-GSN-004")
    );
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    let back = core.problems().unwrap_or_else(|| panic!("open"));
    assert!(
        back.problems
            .iter()
            .any(|problem| problem.code == "AF-GSN-004")
    );
}

#[test]
fn a_node_and_a_line_are_challenged_each_in_one_undo_step() {
    let mut core = core("en");
    assert!(core.challenge_choices("cl_top", None).is_none());
    core.open(&testdata("sacm/sacm_example_core_argument.sacm.xmi"));
    let challenges = |core: &mut Core| {
        core.diagram()
            .unwrap_or_else(|| panic!("open"))
            .diagram
            .edges
            .iter()
            .filter(|edge| edge.kind == EdgeKind::Challenge)
            .count()
    };
    let choices = core
        .challenge_choices("cl_sub_1", None)
        .unwrap_or_else(|| panic!("open"));
    let kinds: Vec<_> = choices.choices.iter().map(|choice| choice.kind).collect();
    assert_eq!(kinds, [ElementKind::Goal, ElementKind::Solution]);
    assert!(
        choices
            .choices
            .iter()
            .all(|choice| choice.refusal.is_none())
    );
    // A menu of another revision is out of date.
    assert!(matches!(
        core.challenge("cl_sub_1", None, ElementKind::Goal, 0),
        EditResult::Refused { ref code } if code == "AF-EDIT-009"
    ));
    let EditResult::Applied {
        revision, element, ..
    } = core.challenge("cl_sub_1", None, ElementKind::Goal, 1)
    else {
        panic!("not challenged");
    };
    assert_eq!(revision, 2);
    let challenger = element.unwrap_or_else(|| panic!("no challenger"));
    assert_eq!(
        core.element(&challenger).map(|details| details.kind),
        Some(NodeKind::Goal)
    );
    assert_eq!(challenges(&mut core), 1);
    // The line the challenger is drawn by is challenged with evidence.
    let line = core
        .diagram()
        .unwrap_or_else(|| panic!("open"))
        .diagram
        .edges
        .iter()
        .find(|edge| edge.from == challenger)
        .map(|edge| {
            (
                edge.relationship.clone(),
                edge.from.clone(),
                edge.to.clone(),
            )
        })
        .unwrap_or_else(|| panic!("no line"));
    let EditResult::Applied { element, .. } =
        core.challenge(&line.0, Some((&line.1, &line.2)), ElementKind::Solution, 2)
    else {
        panic!("the line is not challenged");
    };
    let evidence = element.unwrap_or_else(|| panic!("no challenger"));
    assert_eq!(
        core.element(&evidence).map(|details| details.kind),
        Some(NodeKind::Solution)
    );
    assert_eq!(challenges(&mut core), 2);
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert_eq!(challenges(&mut core), 1);
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert_eq!(challenges(&mut core), 0);
}

#[test]
fn a_package_is_shown_as_its_own_diagram_and_the_whole_case_again_without_one() {
    let mut core = core("en");
    core.open(&testdata("sacm/oasc-ja.sacm.xmi"));
    let whole = core.diagram().unwrap_or_else(|| panic!("no diagram"));
    assert_eq!(whole.package, None);

    assert!(core.show_package(Some("ARG_VehicleSafety")));
    let vehicle = core.diagram().unwrap_or_else(|| panic!("no diagram"));
    // A new layout of the same revision, of the package.
    assert_eq!(vehicle.revision, whole.revision);
    assert!(vehicle.layout > whole.layout);
    assert_eq!(vehicle.package.as_deref(), Some("ARG_VehicleSafety"));
    assert!(vehicle.diagram.nodes.len() < whole.diagram.nodes.len());
    // G4 of the main argument is drawn, marked with its package.
    let g4 = vehicle
        .diagram
        .nodes
        .iter()
        .find(|node| node.id == "G4")
        .unwrap_or_else(|| panic!("no G4"));
    // The package it belongs to, which a click on the mark opens.
    assert_eq!(g4.package.as_deref(), Some("ARG_Main"));
    // Wrapped as any text is: the lines, read together, are the name.
    let package: Vec<&str> = g4
        .text
        .iter()
        .filter(|line| line.role == TextRole::Package)
        .map(|line| line.text.trim())
        .collect();
    assert_eq!(
        package.join(" "),
        "[Open Autonomy Safety Case - Main Argument]"
    );

    // Not a package: the diagram stays as it was.
    assert!(!core.show_package(Some("G4")));
    assert_eq!(core.diagram().map(|at| at.layout), Some(vehicle.layout));

    assert!(core.show_package(None));
    let again = core.diagram().unwrap_or_else(|| panic!("no diagram"));
    assert_eq!(again.package, None);
    assert_eq!(again.diagram.nodes.len(), whole.diagram.nodes.len());
}

#[test]
fn an_acp_is_added_in_one_undo_step_and_its_package_shown_until_undone() {
    let mut core = core("en");
    core.open(&testdata("sacm/acps.sacm.xmi"));
    let choices = core
        .acp_choices("E2", "G3", "Sn2")
        .unwrap_or_else(|| panic!("nothing open"));
    assert_eq!(choices.identifier, "ACP5");
    assert!(
        choices
            .choices
            .iter()
            .all(|choice| choice.refusal.is_none())
    );
    assert_eq!(core.acp_node_refusal("Sn1").as_deref(), Some("AF-EDIT-030"));

    // A description: the Claim is answered, and shown in the details panel.
    let EditResult::Applied {
        element: Some(claim),
        ..
    } = core.add_acp("E2", "G3", "Sn2", AcpKind::Description, "x", 1)
    else {
        panic!("not added");
    };
    let details = core.element(&claim).unwrap_or_else(|| panic!("no details"));
    assert!(details.acp_description);
    assert_eq!(details.identifier, "ACP5");
    assert_eq!(details.package.as_deref(), Some("argpkg_main"));
    let drawn = core.diagram().unwrap_or_else(|| panic!("no diagram"));
    let on = drawn
        .diagram
        .edges
        .iter()
        .find(|edge| edge.relationship == "E2")
        .unwrap_or_else(|| panic!("no E2"));
    assert_eq!(on.acps.len(), 1);
    assert_eq!(on.acps[0].label.text, "ACP5");

    // A confidence argument, at a later revision: a stale menu is refused.
    assert!(matches!(
        core.add_acp("X1", "G1", "C1", AcpKind::Argument, "Confidence ACP6", 1),
        EditResult::Refused { ref code } if code == "AF-EDIT-009"
    ));
    let EditResult::Applied {
        element: Some(goal),
        revision,
        ..
    } = core.add_acp("X1", "G1", "C1", AcpKind::Argument, "Confidence ACP6", 2)
    else {
        panic!("not added");
    };
    assert_eq!(revision, 3);
    let package = core
        .element(&goal)
        .and_then(|details| details.package)
        .unwrap_or_else(|| panic!("no package"));
    assert!(core.show_package(Some(&package)));
    assert_eq!(
        core.diagram().map(|at| at.diagram.nodes.len()),
        Some(1),
        "the confidence argument's diagram holds its goal"
    );
    // Undone in one step: the package goes, and the whole case is shown.
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert!(core.element(&goal).is_none());
    assert_eq!(core.diagram().map(|at| at.package), Some(None));
}

#[test]
fn an_acp_is_removed_with_or_without_its_confidence_argument_in_one_undo_step() {
    let mut core = core("en");
    core.open(&testdata("sacm/acps.sacm.xmi"));
    let acps = |core: &mut Core| -> Vec<String> {
        core.diagram()
            .map(|at| {
                at.diagram
                    .edges
                    .iter()
                    .flat_map(|edge| edge.acps.iter().map(|acp| acp.label.text.clone()))
                    .collect()
            })
            .unwrap_or_default()
    };
    assert_eq!(acps(&mut core), ["ACP1", "ACP2[Confidence]", "ACP4"]);

    // A description is listed, and goes with its ACP.
    let removal = core
        .acp_removal("I1", "ACP1")
        .unwrap_or_else(|| panic!("nothing open"));
    assert_eq!(removal.label, "ACP1");
    assert_eq!(removal.refusal, None);
    assert!(
        removal
            .description
            .as_ref()
            .is_some_and(|node| node.acp_description)
    );
    assert_eq!(removal.argument, None);

    // A confidence argument is listed with its package and nodes.
    let removal = core
        .acp_removal("E1", "ACP2")
        .unwrap_or_else(|| panic!("nothing open"));
    assert_eq!(removal.label, "ACP2[Confidence]");
    assert_eq!(removal.description, None);
    let argument = removal.argument.unwrap_or_else(|| panic!("no argument"));
    assert_eq!(argument.name.as_deref(), Some("Confidence"));
    let identifiers: Vec<&str> = argument
        .nodes
        .iter()
        .map(|node| node.identifier.as_str())
        .collect();
    assert_eq!(identifiers.first().copied(), Some("ACP2"));
    assert_eq!(argument.nodes.len(), 2);
    assert_eq!(argument.refusal, None);

    // No such ACP: a code, not a sentence.
    assert_eq!(
        core.acp_removal("E2", "ACP1")
            .and_then(|removal| removal.refusal)
            .as_deref(),
        Some("AF-EDIT-031")
    );

    // Deleted with its argument, in one undo step.
    assert!(matches!(
        core.remove_acp("E1", "ACP2", true, 0),
        EditResult::Refused { ref code } if code == "AF-EDIT-009"
    ));
    assert!(matches!(
        core.remove_acp("E1", "ACP2", true, 1),
        EditResult::Applied { revision: 2, .. }
    ));
    assert_eq!(acps(&mut core), ["ACP1", "ACP4"]);
    assert!(core.element("ACP2").is_none());
    assert!(
        core.packages()
            .iter()
            .all(|package| package.id != "argpkg_confidence")
    );
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert_eq!(acps(&mut core), ["ACP1", "ACP2[Confidence]", "ACP4"]);

    // Kept: the package stays, and only the ACP goes.
    assert!(matches!(
        core.remove_acp("E1", "ACP2", false, 3),
        EditResult::Applied { .. }
    ));
    assert_eq!(acps(&mut core), ["ACP1", "ACP4"]);
    assert!(core.element("ACP2").is_some());
    assert!(
        core.packages()
            .iter()
            .any(|package| package.id == "argpkg_confidence")
    );
}

#[test]
fn a_kept_confidence_argument_is_linked_back_in_one_undo_step() {
    let mut core = core("en");
    core.open(&testdata("sacm/acps.sacm.xmi"));
    let acps = |core: &mut Core| -> Vec<String> {
        core.diagram()
            .map(|at| {
                at.diagram
                    .edges
                    .iter()
                    .flat_map(|edge| edge.acps.iter().map(|acp| acp.label.text.clone()))
                    .collect()
            })
            .unwrap_or_default()
    };
    // Its ACP removed, the argument kept.
    assert!(matches!(
        core.remove_acp("E1", "ACP2", false, 1),
        EditResult::Applied { revision: 2, .. }
    ));
    assert_eq!(acps(&mut core), ["ACP1", "ACP4"]);

    // The line's menu offers its top goal, labelled as the ACP would be,
    // after those of the line's own package (A9).
    let choices = core
        .acp_choices("E1", "G2", "Sn1")
        .unwrap_or_else(|| panic!("nothing open"));
    assert_eq!(choices.revision, 2);
    assert_eq!(
        choices.goals.last(),
        Some(&AcpGoal {
            claim: "ACP2".to_owned(),
            label: "ACP2[Confidence]".to_owned(),
            refusal: None,
            references: Vec::new(),
        })
    );

    // Linked as the menu of its revision offered, in one undo step.
    assert!(matches!(
        core.link_acp("E1", "G2", "Sn1", "ACP2", 1),
        EditResult::Refused { ref code } if code == "AF-EDIT-009"
    ));
    assert!(matches!(
        core.link_acp("E1", "G2", "Sn1", "ACP2", 2),
        EditResult::Applied {
            revision: 3,
            element: None,
            ..
        }
    ));
    assert_eq!(acps(&mut core), ["ACP1", "ACP2[Confidence]", "ACP4"]);
    // Now this line's: refused, with a code.
    let again = core
        .acp_choices("E1", "G2", "Sn1")
        .unwrap_or_else(|| panic!("nothing open"));
    assert_eq!(
        again.goals.last().and_then(|goal| goal.refusal.as_deref()),
        Some("AF-EDIT-033")
    );
    assert!(matches!(
        core.link_acp("E1", "G2", "Sn1", "ACP2", 3),
        EditResult::Refused { ref code } if code == "AF-EDIT-033"
    ));
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert_eq!(acps(&mut core), ["ACP1", "ACP4"]);
}

#[test]
fn a_top_level_goal_goes_into_the_package_shown() {
    let mut core = core("en");
    core.open(&testdata("sacm/acps.sacm.xmi"));
    assert!(core.show_package(Some("argpkg_confidence")));
    let EditResult::Applied {
        element: Some(goal),
        ..
    } = core.add(None, ElementKind::Goal, 1)
    else {
        panic!("not added");
    };
    assert_eq!(
        core.element(&goal)
            .and_then(|details| details.package)
            .as_deref(),
        Some("argpkg_confidence")
    );
    assert!(
        core.diagram()
            .is_some_and(|at| at.diagram.nodes.iter().any(|node| node.id == goal)),
        "drawn in the diagram shown"
    );
}

#[test]
fn a_goal_in_this_module_is_added_and_removed_in_one_undo_step_each() {
    let mut core = core("en");
    core.open(&testdata("sacm/acps.sacm.xmi"));
    let choices = core
        .acp_choices("E2", "G3", "Sn2")
        .unwrap_or_else(|| panic!("nothing open"));
    let kinds: Vec<AcpKind> = choices.choices.iter().map(|choice| choice.kind).collect();
    assert_eq!(
        kinds,
        [AcpKind::Description, AcpKind::LocalGoal, AcpKind::Argument]
    );
    // The line's own package's top goals are offered (A9): not G1, whose
    // argument holds the line.
    let offered: Vec<(&str, &str, Option<&str>)> = choices
        .goals
        .iter()
        .map(|goal| {
            (
                goal.claim.as_str(),
                goal.label.as_str(),
                goal.refusal.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        offered,
        [
            ("G1", "G1", Some("AF-EDIT-034")),
            ("ACP4", "ACP4", None),
            ("ACP2", "ACP2[Confidence]", None)
        ]
    );
    let nodes = |core: &mut Core| core.diagram().map(|at| at.diagram.nodes.len());
    let before = nodes(&mut core);
    let EditResult::Applied {
        element: Some(goal),
        revision: 2,
        ..
    } = core.add_acp("E2", "G3", "Sn2", AcpKind::LocalGoal, "unused", 1)
    else {
        panic!("not added");
    };
    // A goal of the line's package, drawn in the diagram shown, and the ACP
    // labelled with its identifier alone.
    let details = core.element(&goal).unwrap_or_else(|| panic!("no details"));
    assert!(!details.acp_description);
    assert_eq!(details.identifier, "ACP5");
    assert_eq!(details.package.as_deref(), Some("argpkg_main"));
    assert_eq!(nodes(&mut core), before.map(|count| count + 1));
    let drawn = core.diagram().unwrap_or_else(|| panic!("no diagram"));
    let on = drawn
        .diagram
        .edges
        .iter()
        .find(|edge| edge.relationship == "E2")
        .unwrap_or_else(|| panic!("no E2"));
    assert_eq!(on.acps[0].label.text, "ACP5");
    assert_eq!(on.acps[0].package, None);

    // Its removal offers to delete it, in the line's own package.
    let removal = core
        .acp_removal("E2", &goal)
        .unwrap_or_else(|| panic!("nothing open"));
    assert_eq!(removal.refusal, None);
    let argument = removal.argument.unwrap_or_else(|| panic!("no argument"));
    assert_eq!(argument.package, None);
    assert_eq!(argument.name, None);
    assert_eq!(argument.nodes.len(), 1);
    assert_eq!(argument.refusal, None);
    assert!(matches!(
        core.remove_acp("E2", &goal, true, 2),
        EditResult::Applied { revision: 3, .. }
    ));
    assert!(core.element(&goal).is_none());
    assert_eq!(nodes(&mut core), before);
    // Undone in one step each: the goal and its ACP are back, then gone.
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert!(core.element(&goal).is_some());
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert!(core.element(&goal).is_none());
    assert_eq!(nodes(&mut core), before);
}

#[test]
fn a_confidence_argument_is_told_apart_in_its_details_and_its_module_in_the_case_explorer() {
    let mut core = core("en");
    core.open(&testdata("sacm/acps.sacm.xmi"));
    let confidence_for = |core: &Core, id: &str| {
        core.element(id)
            .map(|details| details.confidence_for)
            .unwrap_or_else(|| panic!("no {id}"))
    };
    let modules = |core: &Core| -> Vec<String> {
        core.packages()
            .into_iter()
            .filter(|package| package.confidence)
            .map(|package| package.id)
            .collect()
    };
    // Labelled as the ACP is drawn: the claim and what is under it.
    assert_eq!(confidence_for(&core, "ACP2"), ["ACP2[Confidence]"]);
    assert_eq!(confidence_for(&core, "Sn3"), ["ACP2[Confidence]"]);
    assert_eq!(confidence_for(&core, "Sn4"), ["ACP4"]);
    // The risk argument, and a description, which is text.
    assert!(confidence_for(&core, "G1").is_empty());
    assert!(confidence_for(&core, "ACP1").is_empty());
    assert_eq!(modules(&core), ["argpkg_confidence"]);

    // Derived: its ACP removed, it is a goal of its own; Undo makes it one.
    assert!(matches!(
        core.remove_acp("E1", "ACP2", false, 1),
        EditResult::Applied { .. }
    ));
    assert!(confidence_for(&core, "Sn3").is_empty());
    assert!(modules(&core).is_empty());
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert_eq!(modules(&core), ["argpkg_confidence"]);
}

#[test]
fn a_removal_lists_an_acp_description_as_one() {
    let mut core = core("en");
    core.open(&testdata("sacm/acps.sacm.xmi"));
    let EditResult::Applied {
        element: Some(claim),
        ..
    } = core.add_acp("E2", "G3", "Sn2", AcpKind::Description, "x", 1)
    else {
        panic!("not added");
    };
    let removal = core
        .removal("Sn2")
        .unwrap_or_else(|| panic!("nothing open"));
    let listed: Vec<(String, bool)> = removal
        .nodes
        .iter()
        .map(|node| (node.id.clone(), node.acp_description))
        .collect();
    assert_eq!(listed, [("Sn2".to_owned(), false), (claim, true)]);
}

#[test]
fn an_acp_label_on_a_line_that_runs_across_is_clear_of_its_nodes() {
    let mut core = core("en");
    core.open(&testdata("sacm/acps.sacm.xmi"));
    // A long label, on the short context line from G1 to C1.
    assert!(matches!(
        core.add_acp("X1", "G1", "C1", AcpKind::Argument, "Confidence ACP5", 1),
        EditResult::Applied { .. }
    ));
    let at = core.diagram().unwrap_or_else(|| panic!("no diagram"));
    let x1 = at
        .diagram
        .edges
        .iter()
        .find(|edge| edge.relationship == "X1")
        .unwrap_or_else(|| panic!("no X1"));
    assert_eq!(x1.acps.len(), 2);
    for acp in &x1.acps {
        let label = &acp.label;
        let (left, right) = (label.x, label.x + label.width);
        let (top, bottom) = (
            label.baseline - label.size,
            label.baseline + label.size * 0.3,
        );
        for node in &at.diagram.nodes {
            let shape = node.bounds;
            let apart = right <= shape.x
                || left >= shape.x + shape.width
                || bottom <= shape.y
                || top >= shape.y + shape.height;
            assert!(apart, "{} lies on {}", label.text, node.id);
        }
    }
}

#[test]
fn an_acp_label_on_a_line_that_runs_down_is_beside_its_square() {
    let mut core = core("en");
    core.open(&testdata("sacm/acps.sacm.xmi"));
    let at = core.diagram().unwrap_or_else(|| panic!("no diagram"));
    let e1 = at
        .diagram
        .edges
        .iter()
        .find(|edge| edge.relationship == "E1")
        .unwrap_or_else(|| panic!("no E1"));
    let acp = &e1.acps[0];
    assert!(acp.label.x > acp.square.x + acp.square.width);
    let middle = acp.square.y + acp.square.height / 2.0;
    assert!((acp.label.baseline - acp.label.size / 2.0 - middle).abs() < acp.label.size);
}

#[test]
fn every_acp_square_is_on_its_line_however_many_it_carries() {
    let mut core = core("en");
    core.open(&testdata("sacm/acps.sacm.xmi"));
    // Three on the line G2 to Sn1: ACP2, and two more.
    for (kind, revision) in [(AcpKind::Description, 1), (AcpKind::Description, 2)] {
        assert!(matches!(
            core.add_acp("E1", "G2", "Sn1", kind, "x", revision),
            EditResult::Applied { .. }
        ));
    }
    let at = core.diagram().unwrap_or_else(|| panic!("no diagram"));
    let distance = |p: (f32, f32), a: (f32, f32), b: (f32, f32)| {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let length = dx * dx + dy * dy;
        let t = if length == 0.0 {
            0.0
        } else {
            (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / length).clamp(0.0, 1.0)
        };
        (p.0 - (a.0 + t * dx)).hypot(p.1 - (a.1 + t * dy))
    };
    let mut seen = 0;
    for edge in &at.diagram.edges {
        for acp in &edge.acps {
            seen += 1;
            let centre = (
                acp.square.x + acp.square.width / 2.0,
                acp.square.y + acp.square.height / 2.0,
            );
            let nearest = edge
                .points
                .windows(2)
                .map(|pair| distance(centre, (pair[0].x, pair[0].y), (pair[1].x, pair[1].y)))
                .fold(f32::MAX, f32::min);
            assert!(
                nearest < 0.5,
                "{} is {nearest} px off its line",
                acp.label.text
            );
        }
    }
    assert_eq!(seen, 5);
}

#[test]
fn a_removal_names_the_acps_it_takes() {
    let mut core = core("en");
    core.open(&testdata("sacm/acps.sacm.xmi"));
    let removal = core
        .removal("Sn1")
        .unwrap_or_else(|| panic!("nothing open"));
    assert_eq!(removal.acps, ["ACP2[Confidence]".to_owned()]);
    // G2 is a premise of I1, which carries ACP1: taking it out would change
    // what ACP1 is about, so the removal is refused (W25).
    let removal = core.removal("G2").unwrap_or_else(|| panic!("nothing open"));
    assert_eq!(removal.refusal.as_deref(), Some("AF-EDIT-015"));
}

#[test]
fn each_way_a_goal_stops_being_an_acps_own_names_the_references_it_changes() {
    // #1827 (V16): `a` is inside `sys`, and `b` refers to both. The goal is
    // made for the ACP of `ia`, in a module of its own beside `a`.
    let case = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
<argumentPackage xmi:id="sys"><name content="System"/><argumentElement xmi:type="sacm:ArgumentPackage" xmi:id="a"><name content="A"/>
<argumentElement xmi:type="sacm:Claim" xmi:id="ga"/><argumentElement xmi:type="sacm:Claim" xmi:id="sa"/>
<argumentElement xmi:type="sacm:AssertedInference" xmi:id="ia" source="sa" target="ga"/></argumentElement></argumentPackage>
<argumentPackage xmi:id="b"><name content="B"/><argumentElement xmi:type="sacm:Claim" xmi:id="gb"/><argumentElement xmi:type="sacm:Claim" xmi:id="sb"/>
<argumentElement xmi:type="sacm:AssertedInference" xmi:id="ib" source="sb" target="gb"/>
<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="r_sys" referencedArtifactElement="sys"/>
<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="r_a" referencedArtifactElement="a"/></argumentPackage></sacm:AssuranceCasePackage>"#;
    let mut core = core("en");
    core.open(case.as_bytes());
    let EditResult::Applied {
        element: Some(claim),
        ..
    } = core.add_acp("ia", "ga", "sa", AcpKind::Argument, "Confidence ACP1", 1)
    else {
        panic!("not added");
    };
    let named = |citers: &[RemovalCiter]| -> Vec<(String, String)> {
        citers
            .iter()
            .map(|citer| (citer.id.clone(), citer.module.clone()))
            .collect()
    };
    let system = [("r_sys".to_owned(), "B".to_owned())];
    let acp = core
        .acp_removal("ia", &claim)
        .unwrap_or_else(|| panic!("nothing open"));
    assert_eq!(named(&acp.references), system);
    let line = core
        .line_removal("ia", "ga", "sa")
        .unwrap_or_else(|| panic!("nothing open"));
    assert_eq!(named(&line.references), system);
    let node = core.removal("sa").unwrap_or_else(|| panic!("nothing open"));
    assert_eq!(named(&node.references), system);
    let link = core
        .acp_choices("ib", "gb", "sb")
        .unwrap_or_else(|| panic!("nothing open"));
    let goals: Vec<(&str, usize)> = link
        .goals
        .iter()
        .map(|goal| (goal.claim.as_str(), goal.references.len()))
        .collect();
    assert_eq!(goals, [("ga", 0), (claim.as_str(), 1), ("gb", 0)]);
}

#[test]
fn a_line_is_removed_as_its_removal_said_and_undo_brings_it_back() {
    let mut core = core("en");
    core.open(&testdata("sacm/sacm_example_core_argument.sacm.xmi"));
    let lines = |core: &mut Core| -> usize {
        core.diagram()
            .map(|at| at.diagram.edges.len())
            .unwrap_or_default()
    };
    let before = lines(&mut core);
    let refusal = |core: &Core, relationship: &str, from: &str, to: &str| {
        core.line_removal(relationship, from, to)
            .and_then(|removal| removal.refusal)
    };
    // Codes, not sentences: the Strategy's first line, and a Solution known
    // only by its line.
    assert_eq!(
        refusal(&core, "inf_1", "cl_top", "ar_1").as_deref(),
        Some("AF-EDIT-036")
    );
    assert_eq!(
        refusal(&core, "ae_1", "cl_sub_1", "ev_1").as_deref(),
        Some("AF-EDIT-037")
    );
    // The assumption a support line joins (AF-GSN-004): it goes, and the
    // assumption stays.
    let removal = core
        .line_removal("inf_2", "cl_sub_1", "cl_assumption_1")
        .unwrap_or_else(|| panic!("nothing open"));
    assert_eq!((removal.refusal, removal.acps.len()), (None, 0));
    assert!(matches!(
        core.remove_line("inf_2", "cl_sub_1", "cl_assumption_1", 0),
        EditResult::Refused { ref code } if code == "AF-EDIT-009"
    ));
    let made = core.remove_line("inf_2", "cl_sub_1", "cl_assumption_1", removal.revision);
    assert!(
        matches!(made, EditResult::Applied { ref element, .. } if element.as_deref() == Some("cl_sub_1")),
        "{made:?}"
    );
    assert_eq!(lines(&mut core), before - 1);
    assert!(core.element("cl_assumption_1").is_some());
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert_eq!(lines(&mut core), before);
}

#[test]
fn a_cycle_offers_its_lines_and_one_removed_breaks_it() {
    let mut core = core("en");
    core.open(&testdata("sacm/gallery-roots-and-cycle.sacm.xmi"));
    let cycles = |core: &mut Core| -> Vec<af_api::contract::Problem> {
        core.problems()
            .map(|problems| problems.problems)
            .unwrap_or_default()
            .into_iter()
            .filter(|problem| problem.code == "AF-GSN-001")
            .collect()
    };
    let found = cycles(&mut core);
    assert_eq!(found.len(), 2, "setup: {found:?}");
    // Each cycle offers its support lines, as codes and ids, not sentences.
    let offered: Vec<(String, String, String)> = found[0]
        .repairs
        .iter()
        .filter_map(|repair| match repair {
            ProblemRepair::RemoveLine {
                relationship,
                from,
                to,
                refusal: None,
                ..
            } => Some((relationship.clone(), from.clone(), to.clone())),
            _ => None,
        })
        .collect();
    assert!(!offered.is_empty(), "{:?}", found[0].repairs);
    let (relationship, from, to) = &offered[0];
    let removal = core
        .line_removal(relationship, from, to)
        .unwrap_or_else(|| panic!("nothing open"));
    assert_eq!(removal.refusal, None);
    assert!(matches!(
        core.remove_line(relationship, from, to, removal.revision),
        EditResult::Applied { .. }
    ));
    assert_eq!(cycles(&mut core).len(), 1);
}

#[test]
fn a_shared_identifier_is_renumbered_as_its_problem_offered_and_undo_takes_it_back() {
    let mut core = core("en");
    let tagged = |id: &str| {
        format!(
            r#"<argumentElement xmi:type="sacm:Claim" xmi:id="{id}"><name content="{id}"/><taggedValue xmi:id="t{id}"><key><value content="assuranceForge.gsn.identifier"/></key><content><value content="G1"/></content></taggedValue></argumentElement>"#
        )
    };
    let xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>{}{}</argumentPackage>
</sacm:AssuranceCasePackage>"#,
        tagged("a"),
        tagged("b")
    );
    assert!(matches!(
        core.open(xml.as_bytes()),
        OpenResult::Opened { .. }
    ));
    let shared = |core: &mut Core| -> Vec<af_api::contract::Problem> {
        core.problems()
            .map(|problems| problems.problems)
            .unwrap_or_default()
            .into_iter()
            .filter(|problem| problem.code == "AF-GSN-009")
            .collect()
    };
    let found = shared(&mut core);
    let nodes = match found.as_slice() {
        [problem] => match problem.repairs.as_slice() {
            [
                ProblemRepair::Renumber {
                    nodes,
                    given,
                    refusal: None,
                },
            ] => {
                let given: Vec<(&str, &str)> = given
                    .iter()
                    .map(|node| (node.element.as_str(), node.identifier.as_str()))
                    .collect();
                assert_eq!(given, [("b", "G2")]);
                nodes.clone()
            }
            other => panic!("repairs: {other:?}"),
        },
        other => panic!("problems: {other:?}"),
    };
    assert!(matches!(
        core.renumber(&nodes, 0),
        EditResult::Refused { ref code } if code == "AF-EDIT-009"
    ));
    let made = core.renumber(&nodes, 1);
    assert!(
        matches!(made, EditResult::Applied { ref element, .. } if element.as_deref() == Some("b")),
        "{made:?}"
    );
    assert!(shared(&mut core).is_empty());
    assert_eq!(
        core.element("b").map(|details| details.identifier),
        Some("G2".to_owned())
    );
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert_eq!(shared(&mut core).len(), 1);
}

#[test]
fn a_strategy_at_an_end_is_made_the_reasoning_as_its_problem_offered() {
    let mut core = core("en");
    let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="g"><name content="g"/><taggedValue xmi:id="tv_g"><key><value content="assuranceForge.gsn.identifier"/></key><content><value content="G1"/></content></taggedValue></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="g2"><name content="g2"/></argumentElement>
    <argumentElement xmi:type="sacm:ArgumentReasoning" xmi:id="s"><name content="s"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="up" source="s" target="g"><name content="up"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="down" source="g2" target="s"><name content="down"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;
    assert!(matches!(
        core.open(xml.as_bytes()),
        OpenResult::Opened { .. }
    ));
    let at_end = |core: &mut Core| -> Vec<af_api::contract::Problem> {
        core.problems()
            .map(|problems| problems.problems)
            .unwrap_or_default()
            .into_iter()
            .filter(|problem| problem.code == "AF-GSN-007")
            .collect()
    };
    let found = at_end(&mut core);
    assert_eq!(found.len(), 2, "setup: {found:?}");
    for problem in &found {
        assert_eq!(
            problem.repairs,
            [ProblemRepair::FoldStrategy {
                strategy: "s".to_owned(),
                goal: Some("g".to_owned()),
                // Named by its identifier, which the problem does not carry.
                goal_identifier: Some("G1".to_owned()),
                refusal: None,
            }]
        );
    }
    assert!(matches!(
        core.fold_strategy("s", 0),
        EditResult::Refused { ref code } if code == "AF-EDIT-009"
    ));
    let made = core.fold_strategy("s", 1);
    assert!(
        matches!(made, EditResult::Applied { ref element, .. } if element.as_deref() == Some("s")),
        "{made:?}"
    );
    assert!(at_end(&mut core).is_empty());
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert_eq!(at_end(&mut core).len(), 2);
}

#[test]
fn the_glossary_and_where_statements_use_its_terms() {
    let mut core = core("ja");
    assert!(core.glossary().is_none() && core.term_uses().is_none());
    core.open(&testdata("sacm/terms.sacm.xmi"));
    let glossary = core.glossary().unwrap_or_else(|| panic!("nothing open"));
    assert_eq!(glossary.revision, 1);
    let names: Vec<Option<&str>> = glossary
        .packages
        .iter()
        .map(|package| package.name.as_deref())
        .collect();
    assert_eq!(names, [Some("CoreTerms"), Some("Standards")]);
    // Definitions in the interface language.
    assert_eq!(
        glossary.packages[0].terms[0].definition.as_deref(),
        Some("システムが動作するよう設計された条件。")
    );

    let uses = core.term_uses().unwrap_or_else(|| panic!("nothing open"));
    let of = |node: &str| -> Vec<(String, u32, u32)> {
        uses.nodes
            .iter()
            .find(|each| each.node == node)
            .map(|each| {
                each.uses
                    .iter()
                    .map(|one| (one.term.clone(), one.start, one.end))
                    .collect()
            })
            .unwrap_or_default()
    };
    // "この論証は、ODD において…": ODD at UTF-16 code unit 6, which is
    // byte 18.
    assert_eq!(of("G1"), [("term_odd".to_owned(), 6, 9)]);
    assert_eq!(of("G2"), [("term_kiken".to_owned(), 4, 7)]);
    // G3's statement is the term ODD itself (L8).
    assert_eq!(of("G3"), [("term_odd".to_owned(), 0, 3)]);
    // The answers say the language they are in: a change of it changes them.
    assert_eq!(
        (glossary.language.as_str(), uses.language.as_str()),
        ("ja", "ja")
    );
    // An ACP's description, whose text is edited as a node's is: "Every
    // hazard is in the hazard log…", read in English, as it has no Japanese.
    assert_eq!(
        of("ACP1"),
        [
            ("term_hazard".to_owned(), 6, 12),
            ("term_hazard".to_owned(), 23, 29),
        ]
    );
}

#[test]
fn the_diagram_marks_where_statements_use_terms_in_the_language_shown() {
    use af_api::contract::TermField;
    let mut core = core("en");
    core.open(&testdata("sacm/terms.sacm.xmi"));
    let marks = |core: &mut Core, id: &str| -> Vec<(String, u32)> {
        let diagram = core.diagram().unwrap_or_else(|| panic!("no diagram"));
        diagram
            .diagram
            .nodes
            .iter()
            .find(|node| node.id == id)
            .unwrap_or_else(|| panic!("no node {id}"))
            .terms
            .iter()
            .map(|mark| (mark.term.clone(), mark.occurrence))
            .collect()
    };
    // "This safety case shows … in its ODD, whatever the ODDS of failure.":
    // the longer term first, and not ODD in ODDS (L3).
    assert_eq!(
        marks(&mut core, "G1"),
        [
            ("term_safety_case".to_owned(), 0),
            ("term_odd".to_owned(), 1)
        ]
    );
    // Every mark lies on a statement line of its node.
    let diagram = core.diagram().unwrap_or_else(|| panic!("no diagram"));
    for node in &diagram.diagram.nodes {
        for mark in &node.terms {
            assert!(
                node.text.iter().any(|line| line.baseline == mark.baseline
                    && mark.x >= line.x - 0.01
                    && mark.x + mark.width <= line.x + line.width + 0.01),
                "{mark:?} is on no line of {}",
                node.id
            );
        }
    }
    // In Japanese the statement is another text, with other uses.
    core.set_language("ja");
    assert_eq!(marks(&mut core, "G2"), [("term_kiken".to_owned(), 0)]);
    // A term's text changed: the diagram is marked again.
    core.set_language("en");
    assert!(matches!(
        core.set_term_text("term_odd", TermField::Text, "ODDS"),
        EditResult::Applied { .. }
    ));
    assert_eq!(
        marks(&mut core, "G1"),
        [
            ("term_safety_case".to_owned(), 0),
            ("term_odd".to_owned(), 1)
        ]
    );
    let diagram = core.diagram().unwrap_or_else(|| panic!("no diagram"));
    let odd = diagram
        .diagram
        .nodes
        .iter()
        .find(|node| node.id == "G1")
        .and_then(|node| node.terms.get(1))
        .cloned();
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    let diagram = core.diagram().unwrap_or_else(|| panic!("no diagram"));
    let before = diagram
        .diagram
        .nodes
        .iter()
        .find(|node| node.id == "G1")
        .and_then(|node| node.terms.get(1))
        .cloned();
    assert_ne!(
        odd.map(|mark| mark.width),
        before.map(|mark| mark.width),
        "ODDS is wider than ODD"
    );
}

#[test]
fn the_glossary_is_changed_as_one_undo_step_each_and_says_what_uses_a_term() {
    use af_api::contract::{GlossaryUseKind, TermField};
    let mut core = core("en");
    core.open(&testdata("sacm/terms.sacm.xmi"));
    let term = |core: &Core, id: &str| {
        core.glossary().and_then(|glossary| {
            glossary
                .packages
                .into_iter()
                .flat_map(|package| package.terms)
                .find(|term| term.id == id)
        })
    };
    // Added to the package chosen; the term is the element answered.
    let EditResult::Applied {
        element: Some(added),
        revision,
        ..
    } = core.add_term(Some("tp_core"), "Glossary", "fault", "", "en", &[])
    else {
        panic!("not added");
    };
    assert_eq!(revision, 2);
    assert_eq!(
        term(&core, &added).map(|t| t.value),
        Some("fault".to_owned())
    );
    // Several packages and none chosen: asked for.
    assert_eq!(
        core.add_term(None, "Glossary", "x", "", "en", &[]),
        EditResult::Refused {
            code: "AF-TERM-008".to_owned()
        }
    );
    assert!(matches!(
        core.set_term_text(&added, TermField::Definition, "An abnormal condition."),
        EditResult::Applied { .. }
    ));
    assert_eq!(
        core.set_term_text(&added, TermField::Definition, "An abnormal condition."),
        EditResult::Unchanged
    );
    assert!(matches!(
        core.set_term_categories(&added, &["cat_risk".to_owned()]),
        EditResult::Applied { .. }
    ));
    let risk = core
        .glossary()
        .map(|glossary| glossary.packages[0].categories[1].uses);
    assert_eq!(risk, Some(3));
    // Undo takes back one change at a time.
    core.undo();
    assert!(term(&core, &added).is_some_and(|t| t.categories.is_empty()));
    core.undo();
    assert!(term(&core, &added).is_some_and(|t| t.definition.is_none()));
    core.undo();
    assert!(term(&core, &added).is_none());

    // Added in a category: one step, taken back and made again whole (#1657).
    let risk = ["cat_risk".to_owned()];
    let EditResult::Applied {
        element: Some(within),
        ..
    } = core.add_term(Some("tp_core"), "Glossary", "fault", "x", "en", &risk)
    else {
        panic!("not added");
    };
    let in_risk = |core: &Core| {
        term(core, &within).is_some_and(|t| t.categories.iter().any(|c| c.id == "cat_risk"))
    };
    assert!(in_risk(&core));
    core.undo();
    assert!(term(&core, &within).is_none());
    core.redo();
    assert!(in_risk(&core));
    core.undo();
    assert_eq!(
        core.add_term(
            Some("tp_core"),
            "Glossary",
            "fault",
            "",
            "en",
            &["term_odd".to_owned()]
        ),
        EditResult::Refused {
            code: "AF-TERM-006".to_owned()
        }
    );

    // What uses a term, as the interface words it.
    let uses = core
        .glossary_uses("term_odd")
        .unwrap_or_else(|| panic!("nothing open"));
    let found: Vec<(GlossaryUseKind, &str, bool)> = uses
        .uses
        .iter()
        .map(|one| (one.kind, one.label.as_str(), one.in_text))
        .collect();
    assert_eq!(found, [(GlossaryUseKind::Node, "G3", true)]);
    let risk = core
        .glossary_uses("cat_risk")
        .unwrap_or_else(|| panic!("nothing open"));
    let found: Vec<(GlossaryUseKind, &str)> = risk
        .uses
        .iter()
        .map(|one| (one.kind, one.label.as_str()))
        .collect();
    assert_eq!(
        found,
        [
            (GlossaryUseKind::Term, "Hazard"),
            (GlossaryUseKind::Term, "危険源")
        ]
    );
    assert_eq!(
        core.remove_term("term_odd"),
        EditResult::Refused {
            code: "AF-TERM-009".to_owned()
        }
    );
    assert!(matches!(
        core.remove_term("term_safety"),
        EditResult::Applied { .. }
    ));
    assert!(term(&core, "term_safety").is_none());

    // Categories: added, renamed, removed once nothing names them.
    let EditResult::Applied {
        element: Some(method),
        ..
    } = core.add_category(Some("tp_standards"), "Glossary", "Method", None)
    else {
        panic!("not added");
    };
    assert!(matches!(
        core.set_category_name(&method, "Methods"),
        EditResult::Applied { .. }
    ));
    assert!(matches!(
        core.remove_category(&method),
        EditResult::Applied { .. }
    ));
}

#[test]
fn a_text_a_file_cannot_hold_is_refused_and_the_case_still_saves() {
    use af_api::contract::{TermField, TextField, WriteResult};
    let mut core = core("en");
    core.open(&testdata("sacm/terms.sacm.xmi"));
    let revision = core.revision();
    // U+0001 and U+FFFF: XML 1.0 cannot represent them, so libSACM refuses
    // the edit (SACM-XML-003), where 0.4.0 made it and every save then failed.
    for text in ["Braking\u{1}", "Braking\u{FFFF}"] {
        for result in [
            core.set_text("G1", TextField::Identifier, text),
            core.set_text("G1", TextField::Name, text),
            core.set_text("G1", TextField::Statement, text),
            core.add_term(Some("tp_core"), "Glossary", text, "", "en", &[]),
            core.add_term(Some("tp_core"), "Glossary", "fault", text, "en", &[]),
            core.set_term_text("term_odd", TermField::Name, text),
            core.set_term_text("term_odd", TermField::Text, text),
            core.set_term_text("term_odd", TermField::Definition, text),
            core.set_term_text("term_odd", TermField::Source, text),
            core.add_category(Some("tp_core"), "Glossary", text, None),
            core.set_category_name("cat_scope", text),
        ] {
            assert_eq!(
                result,
                EditResult::Refused {
                    code: "AF-EDIT-045".to_owned()
                },
                "{text:?}"
            );
        }
    }
    assert_eq!(core.revision(), revision);
    assert!(matches!(core.write(), WriteResult::Written { .. }));
}

#[test]
fn a_term_is_added_as_context_as_one_undo_step_and_drawn_with_the_term() {
    use af_api::contract::{ElementTerm, TermContextOf, TermField, WriteResult};
    let mut core = core("en");
    assert_eq!(
        core.add_term_context("G1", "term_odd", 0),
        EditResult::Refused {
            code: "AF-EDIT-007".to_owned()
        }
    );
    core.open(&testdata("sacm/terms.sacm.xmi"));
    // The sample's own: C1, of the hazard, on G2.
    let g2 = core.element("G2").unwrap_or_else(|| panic!("G2"));
    assert_eq!(
        g2.term_contexts,
        [TermContextOf {
            term: "term_hazard".to_owned(),
            context: "C1".to_owned(),
            identifier: "C1".to_owned(),
        }]
    );
    assert_eq!(g2.term_context_refusal, None);
    let c1 = core.element("C1").unwrap_or_else(|| panic!("C1"));
    // Its own texts are empty; it is drawn with the term's.
    assert_eq!((c1.name, c1.statement), (None, None));
    assert_eq!(
        c1.term,
        Some(ElementTerm {
            id: "term_hazard".to_owned(),
            name: "Hazard".to_owned(),
            name_language: None,
            definition: Some("A potential source of harm.".to_owned()),
            definition_texts: af_api::contract::LangText {
                values: vec![
                    af_api::contract::LangValue {
                        lang: Some("en".to_owned()),
                        text: "A potential source of harm.".to_owned(),
                    },
                    af_api::contract::LangValue {
                        lang: Some("ja".to_owned()),
                        text: "危害の潜在的な源。".to_owned(),
                    },
                ],
                shown: Some(0),
                english: None,
            },
        })
    );
    assert_eq!(c1.term_context_refusal.as_deref(), Some("AF-EDIT-001"));

    // Asked at another revision, refused.
    assert_eq!(
        core.add_term_context("G1", "term_odd", 0),
        EditResult::Refused {
            code: "AF-EDIT-009".to_owned()
        }
    );
    let EditResult::Applied {
        element: Some(context),
        revision,
        ..
    } = core.add_term_context("G1", "term_odd", 1)
    else {
        panic!("not added");
    };
    assert_eq!(revision, 2);
    let lines = |core: &mut Core| -> Vec<String> {
        let diagram = core.diagram().unwrap_or_else(|| panic!("open"));
        diagram
            .diagram
            .nodes
            .iter()
            .find(|node| node.id == context)
            .unwrap_or_else(|| panic!("the context is drawn"))
            .text
            .iter()
            .map(|line| line.text.clone())
            .collect()
    };
    let drawn = lines(&mut core).join(" ");
    assert!(drawn.starts_with("C2 Operational design domain"), "{drawn}");
    assert!(drawn.contains("designed to operate"), "{drawn}");
    let g1 = core.element("G1").unwrap_or_else(|| panic!("G1"));
    assert_eq!(g1.term_contexts.len(), 1);
    assert_eq!(g1.term_contexts[0].identifier, "C2");
    // Once is enough.
    assert_eq!(
        core.add_term_context("G1", "term_odd", 2),
        EditResult::Refused {
            code: "AF-EDIT-047".to_owned()
        }
    );

    // The term redefined, and in Japanese: the context shows it as it is.
    assert!(matches!(
        core.set_term_text("term_odd", TermField::Definition, "Where it runs."),
        EditResult::Applied { .. }
    ));
    assert!(lines(&mut core).join(" ").contains("Where it runs."));
    core.set_language("ja");
    assert!(lines(&mut core).join(" ").contains("システムが動作"));
    core.set_language("en");

    // L9: the term is used by the context, and not removed while it is.
    let uses = core
        .glossary_uses("term_odd")
        .unwrap_or_else(|| panic!("open"));
    assert!(
        uses.uses
            .iter()
            .any(|one| one.element == context && one.label == "C2")
    );
    assert!(matches!(
        core.remove_term("term_odd"),
        EditResult::Refused { ref code } if code == "AF-TERM-009"
    ));

    // Saved and opened again, it is a term context still.
    let WriteResult::Written { xmi, .. } = core.write() else {
        panic!("not written");
    };
    let mut again = self::core("en");
    again.open(xmi.as_bytes());
    assert_eq!(
        again
            .element(&context)
            .and_then(|details| details.term)
            .map(|term| term.id),
        Some("term_odd".to_owned())
    );

    // One undo step each: the definition, then the context.
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert!(core.element(&context).is_none());
    assert!(
        core.element("G1")
            .is_some_and(|g1| g1.term_contexts.is_empty())
    );
    assert!(matches!(core.redo(), EditResult::Applied { .. }));
    assert!(core.element(&context).is_some());
}

#[test]
fn the_evidence_register_lists_each_solution_with_what_it_cites_and_where_it_is() {
    use af_api::contract::{EvidenceLocation, EvidenceNode, EvidenceTarget};
    let mut core = core("en");
    assert!(core.evidence().is_none());
    core.open(&testdata("sacm/evidence.sacm.xmi"));
    let register = core.evidence().unwrap_or_else(|| panic!("open"));
    assert_eq!((register.revision, register.language.as_str()), (1, "en"));
    let ids: Vec<&str> = register.rows.iter().map(|row| row.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "Sn1", "Sn2", "Sn3", "Sn4", "Sn5", "Sn6", "Sn7", "Sn8", "CE1", "CE2", "CE3", "Sn9"
        ]
    );
    let row = |register: &af_api::contract::EvidenceRegister, id: &str| {
        register
            .rows
            .iter()
            .find(|row| row.id == id)
            .cloned()
            .unwrap_or_else(|| panic!("{id}"))
    };
    let sn4 = row(&register, "Sn4");
    assert_eq!(
        sn4.locations,
        [EvidenceLocation {
            resource: "RES_shared".to_owned(),
            text: "field/2026/braking-events.csv".to_owned(),
            texts: af_api::contract::LangText {
                values: vec![af_api::contract::LangValue {
                    lang: Some("en".to_owned()),
                    text: "field/2026/braking-events.csv".to_owned(),
                }],
                shown: Some(0),
                english: None,
            },
            shared_with: vec!["Sn5".to_owned()],
        }]
    );
    assert_eq!(
        row(&register, "CE2").challenges,
        [EvidenceTarget::Line {
            relationship: "AE2".to_owned(),
            from: EvidenceNode {
                id: "G2".to_owned(),
                identifier: "G2".to_owned(),
            },
            to: Box::new(EvidenceTarget::Node {
                id: "Sn2".to_owned(),
                identifier: "Sn2".to_owned(),
            }),
        }]
    );
    // A challenge of a line, as JSON: the line's arrow points at a line.
    let json =
        serde_json::to_value(row(&register, "CE3")).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(json["challenges"][0]["type"], "line");
    assert_eq!(json["challenges"][0]["from"]["identifier"], "CE2");
    assert_eq!(json["challenges"][0]["to"]["type"], "line");
    assert_eq!(json["challenges"][0]["to"]["to"]["id"], "Sn2");
    assert_eq!(
        row(&register, "Sn1").cites[1].class.as_deref(),
        Some("Resource")
    );
    // The JSON the interface reads.
    let json =
        serde_json::to_value(row(&register, "CE1")).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(json["challenges"][0]["type"], "node");
    assert_eq!(json["counter"], true);

    // Another language reads the locations in it, at the same revision.
    core.set_language("ja");
    let japanese = core.evidence().unwrap_or_else(|| panic!("open"));
    assert_eq!((japanese.revision, japanese.language.as_str()), (1, "ja"));
    assert_eq!(
        row(&japanese, "Sn3").locations[0].text,
        "manuals/ja/esc-controller.pdf"
    );

    // An edit is read at its revision: a removed Solution is no row.
    let EditResult::Applied { revision, .. } = core.remove("Sn7", 1) else {
        panic!("not removed");
    };
    let after = core.evidence().unwrap_or_else(|| panic!("open"));
    assert_eq!(after.revision, revision);
    assert!(after.rows.iter().all(|row| row.id != "Sn7"));
}

#[test]
fn a_location_is_given_changed_and_cleared_each_one_undo_step_and_a_refusal_is_a_code() {
    use af_api::contract::WriteResult;
    let mut core = core("en");
    assert!(matches!(
        core.set_evidence_location("Sn7", None, "Evidence", "a.md"),
        EditResult::Refused { ref code } if code == "AF-EDIT-007"
    ));
    core.open(&testdata("sacm/evidence.sacm.xmi"));
    let location = |core: &Core, id: &str| -> Vec<String> {
        core.evidence()
            .and_then(|register| register.rows.into_iter().find(|row| row.id == id))
            .map(|row| {
                row.locations
                    .into_iter()
                    .map(|location| location.text)
                    .collect()
            })
            .unwrap_or_default()
    };

    // Given: a new Resource, which nothing selects.
    let EditResult::Applied {
        revision,
        element,
        created,
        ..
    } = core.set_evidence_location("Sn7", None, "Evidence", "reviews/judgement.md")
    else {
        panic!("not given");
    };
    assert_eq!((revision, element, created.len()), (2, None, 1));
    assert_eq!(location(&core, "Sn7"), ["reviews/judgement.md"]);
    // Changed, in the Resource it now cites, and the same again is Unchanged.
    let resource = created[0].clone();
    assert!(matches!(
        core.set_evidence_location("Sn7", Some(&resource), "Evidence", "reviews/judgement-2.md"),
        EditResult::Applied { revision: 3, .. }
    ));
    assert!(matches!(
        core.set_evidence_location("Sn7", Some(&resource), "Evidence", "reviews/judgement-2.md"),
        EditResult::Unchanged
    ));
    // Cleared.
    assert!(matches!(
        core.set_evidence_location("Sn7", Some(&resource), "Evidence", ""),
        EditResult::Applied { revision: 4, .. }
    ));
    assert!(location(&core, "Sn7").is_empty());

    // Each refusal is its code; a character a file cannot hold is AF-EDIT-045.
    for (evidence, resource, text, code) in [
        ("G1", None, "a.md", "AF-EVID-001"),
        ("Sn1", Some("RES_shared"), "a.md", "AF-EVID-002"),
        ("Sn8", Some("RES_rig"), "a.md", "AF-EVID-003"),
        ("Sn6", None, "a.md", "AF-EVID-004"),
        ("Sn1", Some("RES_report"), "a\u{FFFF}", "AF-EDIT-045"),
    ] {
        let result = core.set_evidence_location(evidence, resource, "Evidence", text);
        assert!(
            matches!(result, EditResult::Refused { code: ref got } if got == code),
            "{evidence}: {result:?}"
        );
    }

    // Saved and opened again, the change is there.
    assert!(matches!(
        core.set_evidence_location("Sn1", Some("RES_report"), "Evidence", "reports/b.pdf"),
        EditResult::Applied { revision: 5, .. }
    ));
    let WriteResult::Written { xmi, .. } = core.write() else {
        panic!("not written");
    };
    let mut again = self::core("en");
    again.open(xmi.as_bytes());
    assert_eq!(location(&again, "Sn1"), ["reports/b.pdf"]);

    // One undo step each, back to the file as opened.
    for _ in 0..4 {
        assert!(matches!(core.undo(), EditResult::Applied { .. }));
    }
    assert_eq!(
        location(&core, "Sn1"),
        ["https://example.org/reports/brake-0412.pdf"]
    );
    assert!(location(&core, "Sn7").is_empty());
    let sn7 = core
        .evidence()
        .and_then(|register| register.rows.into_iter().find(|row| row.id == "Sn7"));
    assert!(sn7.is_some_and(|row| row.cites.is_empty()));
}

/// A claim's row: its identifier, and each piece as evidence, relationship and stance.
type ClaimRow<'a> = (&'a str, Vec<(&'a str, &'a str, bool)>);

#[test]
fn the_cse_register_lists_each_claim_with_its_evidence_and_argument() {
    let mut core = core("en");
    assert!(core.cse().is_none());
    core.open(&testdata("sacm/cse.sacm.xmi"));
    let register = core.cse().unwrap_or_else(|| panic!("open"));
    assert_eq!((register.revision, register.language.as_str()), (1, "en"));
    // One module: the tab names none (#1330).
    assert!(!register.modular);
    let rows: Vec<ClaimRow<'_>> = register
        .rows
        .iter()
        .map(|row| {
            (
                row.node.identifier.as_str(),
                row.evidence
                    .iter()
                    .map(|piece| {
                        (
                            piece.evidence.identifier.as_str(),
                            piece.line.relationship.as_str(),
                            piece.counter,
                        )
                    })
                    .collect(),
            )
        })
        .collect();
    assert_eq!(
        rows,
        [
            ("G1", vec![("Sn4", "I1", false)]),
            (
                "G2",
                vec![
                    ("Sn1", "AE1", false),
                    ("Sn2", "AE1", false),
                    ("CE1", "K1", true),
                    ("CE2", "K2", true),
                ]
            ),
            ("G4", vec![("Sn3", "AE2", false)]),
        ]
    );
    // As JSON: the claim's module, which its row shows it in (CA-4), the
    // line as the diagram keys an edge, the Strategy, the support a piece
    // challenges, the Justifications and the ACPs (CA-3).
    let json = serde_json::to_value(&register).unwrap_or_else(|error| panic!("{error}"));
    let g2 = &json["rows"][1];
    assert_eq!(
        g2["node"]["statement"],
        "Loss of steering assist is mitigated."
    );
    assert_eq!(g2["module"], "pkg_cse");
    assert_eq!(g2["moduleName"], "CseArgument");
    assert_eq!(g2["evidence"][0]["line"]["from"], "G2");
    assert_eq!(g2["evidence"][3]["against"]["relationship"], "AE1");
    assert_eq!(g2["evidence"][3]["against"]["by"][1]["identifier"], "Sn2");
    assert_eq!(g2["justifications"][0]["node"]["identifier"], "J1");
    assert_eq!(g2["acps"][0]["label"], "ACP1");
    assert_eq!(g2["acps"][0]["on"][0]["identifier"], "Sn1");
    assert_eq!(json["rows"][0]["evidence"][0]["via"]["identifier"], "S1");
    assert_eq!(
        json["rows"][0]["justifications"][0]["on"]["identifier"],
        "S1"
    );
}

/// CA-2, CA-5 (#1330): a case with modules says so, and a piece carries the
/// locations of what it cites, as the Evidence tab reads them.
#[test]
fn the_cse_register_says_a_case_has_modules_and_gives_each_piece_its_locations() {
    let mut core = core("en");
    core.open(&testdata("sacm/modular.sacm.xmi"));
    let register = core.cse().unwrap_or_else(|| panic!("open"));
    assert!(register.modular);
    core.open(&testdata("sacm/evidence.sacm.xmi"));
    let register = core.cse().unwrap_or_else(|| panic!("open"));
    let evidence = core.evidence().unwrap_or_else(|| panic!("open"));
    let mut checked = 0;
    for piece in register.rows.iter().flat_map(|row| &row.evidence) {
        let row = evidence
            .rows
            .iter()
            .find(|row| row.id == piece.evidence.id)
            .unwrap_or_else(|| panic!("{} in the Evidence tab", piece.evidence.id));
        let locations: Vec<&str> = row
            .locations
            .iter()
            .map(|each| each.text.as_str())
            .collect();
        assert_eq!(piece.locations, locations);
        checked += usize::from(!locations.is_empty());
    }
    assert!(checked > 0, "setup: a piece with a location");
}

#[test]
fn the_cse_register_counts_no_confidence_module_as_a_module_of_the_case() {
    let mut core = core("en");
    // One argument module and a confidence argument about it (A11): one
    // module, whose rows select as before (CA-4).
    for file in ["assurance-forge-example.sacm.xmi", "acps.sacm.xmi"] {
        core.open(&testdata(&format!("sacm/{file}")));
        let packages = core.packages();
        assert!(
            packages.iter().any(|item| item.confidence),
            "setup: {file} has a confidence module"
        );
        assert!(
            packages.iter().filter(|item| item.case_module).count() > 1,
            "setup: {file} draws the confidence module as a module of the case"
        );
        let register = core.cse().unwrap_or_else(|| panic!("open"));
        assert!(!register.modular, "{file}");
    }
    for file in ["modular.sacm.xmi", "defeat.sacm.xmi"] {
        core.open(&testdata(&format!("sacm/{file}")));
        let register = core.cse().unwrap_or_else(|| panic!("open"));
        assert!(register.modular, "{file}");
    }
}

#[test]
fn the_sccg_catalogue_is_given_with_no_case_open() {
    let core = core("en");
    let Some(guidelines) = core.guidelines() else {
        panic!("the catalogue built in is refused");
    };
    assert_eq!(
        (
            guidelines.sccg_version.as_str(),
            guidelines.schema_version.as_str()
        ),
        ("0.21.0", "7.0.0")
    );
    assert_eq!(guidelines.guidelines.len(), 46);
    assert_eq!(guidelines.licence.id, "CC-BY-4.0");
    // Each profile with its role; a guideline with the roles that review it.
    let roles = |profile: &str| {
        guidelines
            .profiles
            .iter()
            .find(|each| each.id == profile)
            .map(|each| each.roles.clone())
            .unwrap_or_default()
    };
    assert_eq!(roles("claim_review"), ["claim"]);
    assert_eq!(roles("challenge_review"), ["challenge"]);
    // One role to each profile.
    assert!(
        guidelines
            .profiles
            .iter()
            .all(|profile| profile.roles.len() == 1)
    );
    let cl1 = guidelines
        .guidelines
        .iter()
        .find(|guideline| guideline.id == "CL.1");
    assert!(cl1.is_some_and(|guideline| guideline.roles.contains(&"claim".to_owned())));
    // A reference names its source as the catalogue does.
    assert!(cl1.is_some_and(|guideline| {
        guideline
            .references
            .iter()
            .any(|reference| reference.source == "GSN-v3" && !reference.name.is_empty())
    }));
    // Retired guidelines are listed apart, with what replaced them.
    assert_eq!(guidelines.retired.len(), 3);
    assert!(
        guidelines
            .guidelines
            .iter()
            .all(|guideline| guideline.id != "AR.3")
    );
}

#[test]
fn an_element_gives_its_sccg_role_and_profile() {
    let mut core = core("en");
    core.open(&testdata("sacm/challenges.sacm.xmi"));
    let sccg = |core: &Core, id: &str| {
        core.element(id)
            .and_then(|details| details.sccg)
            .map(|sccg| (sccg.role, sccg.profile))
    };
    assert_eq!(
        sccg(&core, "g_top"),
        Some(("claim".to_owned(), Some("claim_review".to_owned())))
    );
    // A counter goal is a challenge.
    assert_eq!(
        sccg(&core, "cg_thin"),
        Some(("challenge".to_owned(), Some("challenge_review".to_owned())))
    );
    core.open(&testdata("sacm/evidence.sacm.xmi"));
    // Drawn neutral: no role.
    assert_eq!(core.element("X1").map(|details| details.sccg), Some(None));
    assert_eq!(
        sccg(&core, "Sn1"),
        Some(("evidence".to_owned(), Some("evidence_review".to_owned())))
    );
    // A confidence Claim shown as an ACP's description: a justification (V14).
    core.open(&testdata("sacm/acps.sacm.xmi"));
    let acp = core.element("ACP1");
    assert!(
        acp.as_ref().is_some_and(|details| details.acp_description),
        "{acp:?}"
    );
    assert_eq!(
        sccg(&core, "ACP1"),
        Some((
            "justification".to_owned(),
            Some("justification_review".to_owned())
        ))
    );
}

// ===== Multiplicity and optionality (R18, E13; pattern plan G2) =====

#[test]
fn the_diagram_carries_each_ball_and_its_label() {
    let mut core = core("en");
    let opened = core.open(&testdata("sacm/pattern.sacm.xmi"));
    assert!(
        matches!(opened, OpenResult::Opened { view_codes: 0, .. }),
        "{opened:?}"
    );
    let Some(at) = core.diagram() else {
        panic!("no diagram");
    };
    let mut balls: Vec<(String, String, String, Option<String>)> = at
        .diagram
        .edges
        .iter()
        .filter_map(|edge| {
            let ball = edge.multiplicity.as_ref()?;
            Some((
                edge.from.clone(),
                edge.to.clone(),
                format!("{:?}", ball.kind),
                ball.label.as_ref().map(|label| {
                    assert_eq!(label.role, TextRole::Multiplicity);
                    label.text.clone()
                }),
            ))
        })
        .collect();
    balls.sort();
    let expected = [
        ("G2", "C2", "Many", Some("one per threat")),
        ("G2", "G4", "Optional", None),
        ("G3", "Sn1", "Many", None),
        ("S1", "G2", "Many", Some("one per command (99)")),
    ]
    .map(|(from, to, kind, label)| {
        (
            from.to_owned(),
            to.to_owned(),
            kind.to_owned(),
            label.map(str::to_owned),
        )
    });
    assert_eq!(balls, expected);
    // The pattern element carries its mark, and no code.
    let g2 = core.element("G2").unwrap_or_else(|| panic!("no G2"));
    assert!(g2.uninstantiated);
    assert!(g2.codes.is_empty(), "{:?}", g2.codes);
}

#[test]
fn an_elements_details_say_a_multiplicity_not_drawn() {
    let mut core = core("en");
    let opened = core.open(&testdata("sacm/multiplicity.sacm.xmi"));
    let OpenResult::Opened { view_codes, .. } = opened else {
        panic!("refused: {opened:?}");
    };
    // One for each element R18 does not draw as the file says, two for the
    // one with neither its ball nor its label drawn, and the cited
    // relationship's own (AF-VIEW-004).
    assert_eq!(view_codes, 13);
    for (id, expected) in [
        ("Unknown", &["AF-VIEW-016", "AF-VIEW-018"][..]),
        ("Alone", &["AF-VIEW-016"]),
        ("I8", &["AF-VIEW-016"]),
        ("Shared", &["AF-VIEW-017"]),
        ("TwoLabels", &["AF-VIEW-018"]),
        ("NoBall", &["AF-VIEW-018"]),
        ("Blank", &["AF-VIEW-018"]),
    ] {
        let codes: Vec<String> = match core.element(id) {
            Some(details) => details.codes.iter().map(|c| c.code.clone()).collect(),
            None => core
                .relationship(id)
                .unwrap_or_else(|| panic!("no {id}"))
                .codes
                .iter()
                .map(|c| c.code.clone())
                .collect(),
        };
        assert_eq!(codes, expected, "{id}");
    }
}

#[test]
fn a_ball_and_its_label_are_set_from_the_line_and_element_properties() {
    use af_api::contract::{EditResult, MultiplicityKind, TextField};
    let mut core = core("en");
    assert!(
        core.multiplicity_choices("inf_1", "ar_1", "cl_sub_2")
            .is_none()
    );
    core.open(&as_pattern(&testdata(
        "sacm/sacm_example_core_argument.sacm.xmi",
    )));
    let ball = |core: &mut Core| {
        core.diagram()
            .and_then(|at| {
                at.diagram
                    .edges
                    .into_iter()
                    .find(|edge| edge.from == "ar_1" && edge.to == "cl_sub_2")
            })
            .and_then(|edge| edge.multiplicity)
            .map(|mark| (mark.kind, mark.label.map(|label| label.text)))
    };
    let choices = core
        .multiplicity_choices("inf_1", "ar_1", "cl_sub_2")
        .expect("open");
    assert_eq!(choices.revision, 1);
    assert_eq!(choices.element, "cl_sub_2");
    assert_eq!(choices.current, None);
    assert!(choices.marks && !choices.labelled);
    let kinds: Vec<_> = choices.choices.iter().map(|choice| choice.kind).collect();
    assert_eq!(
        kinds,
        [
            None,
            Some(MultiplicityKind::Many),
            Some(MultiplicityKind::Optional)
        ]
    );
    assert!(
        choices
            .choices
            .iter()
            .all(|choice| choice.refusal.is_none())
    );
    // Not on a line that does not take one: every choice says why.
    let context = core
        .multiplicity_choices("nothing", "ar_1", "cl_sub_2")
        .expect("open");
    assert!(
        context
            .choices
            .iter()
            .all(|choice| choice.refusal.as_deref() == Some("AF-EDIT-011"))
    );
    // Asked at another revision, it is refused.
    assert!(matches!(
        core.set_multiplicity("inf_1", "ar_1", "cl_sub_2", Some(MultiplicityKind::Many), 0),
        EditResult::Refused { ref code } if code == "AF-EDIT-009"
    ));
    assert!(matches!(
        core.set_multiplicity("inf_1", "ar_1", "cl_sub_2", Some(MultiplicityKind::Many), 1),
        EditResult::Applied { revision: 2, .. }
    ));
    assert_eq!(ball(&mut core), Some((MultiplicityKind::Many, None)));
    let details = core.element("cl_sub_2").expect("drawn");
    assert!(details.uninstantiated);
    assert_eq!(details.multiplicity, Some(MultiplicityKind::Many));
    assert_eq!(details.multiplicity_label, None);
    // PT9: the mark the ball needs is not cleared.
    assert_eq!(
        details.uninstantiated_refusal.as_deref(),
        Some("AF-EDIT-056")
    );
    // The label, from Element Properties.
    assert!(matches!(
        core.set_text("cl_sub_2", TextField::MultiplicityLabel, "one per hazard"),
        EditResult::Applied { revision: 3, .. }
    ));
    assert_eq!(
        ball(&mut core),
        Some((MultiplicityKind::Many, Some("one per hazard".to_owned())))
    );
    assert_eq!(
        core.element("cl_sub_2")
            .and_then(|details| details.multiplicity_label)
            .as_deref(),
        Some("one per hazard")
    );
    let choices = core
        .multiplicity_choices("inf_1", "ar_1", "cl_sub_2")
        .expect("open");
    assert_eq!(choices.current, Some(MultiplicityKind::Many));
    assert!(!choices.marks && choices.labelled);
    // A hollow ball: the label goes with it, and none is given one.
    assert!(matches!(
        core.set_multiplicity(
            "inf_1",
            "ar_1",
            "cl_sub_2",
            Some(MultiplicityKind::Optional),
            3
        ),
        EditResult::Applied { revision: 4, .. }
    ));
    assert_eq!(ball(&mut core), Some((MultiplicityKind::Optional, None)));
    assert!(matches!(
        core.set_text("cl_sub_2", TextField::MultiplicityLabel, "two"),
        EditResult::Refused { ref code } if code == "AF-EDIT-057"
    ));
    // One undo step each.
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert_eq!(
        ball(&mut core),
        Some((MultiplicityKind::Many, Some("one per hazard".to_owned())))
    );
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert_eq!(ball(&mut core), Some((MultiplicityKind::Many, None)));
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert_eq!(ball(&mut core), None);
    assert!(
        core.element("cl_sub_2")
            .is_some_and(|details| !details.uninstantiated)
    );
    // None removes the ball; set to what it is, nothing changes.
    let revision = core.revision();
    assert!(matches!(
        core.set_multiplicity("inf_1", "ar_1", "cl_sub_2", None, revision),
        EditResult::Unchanged
    ));
    // The node with a ball takes no second parent (PT7).
    assert!(matches!(
        core.set_multiplicity(
            "inf_1",
            "ar_1",
            "cl_sub_2",
            Some(MultiplicityKind::Many),
            revision
        ),
        EditResult::Applied { .. }
    ));
    assert_eq!(
        core.connect_targets("cl_sub_2")
            .and_then(|targets| targets.refusal)
            .as_deref(),
        Some("AF-EDIT-055")
    );
}

#[test]
fn an_away_element_comes_with_its_compartment_and_the_neutral_citations_with_their_codes() {
    let mut core = core("en");
    let opened = core.open(&testdata("sacm/modular.sacm.xmi"));
    let OpenResult::Opened { view_codes, .. } = opened else {
        panic!("refused: {opened:?}");
    };
    // The five neutral citations. The interface and its six citations are
    // drawn as the public decorator on what they publish (R15, R26; #1327).
    assert_eq!(view_codes, 5);
    let at = core.diagram().unwrap_or_else(|| panic!("no diagram"));
    let away: Vec<(String, String, String, Vec<String>)> = at
        .diagram
        .nodes
        .iter()
        .filter_map(|node| {
            let away = node.away.as_ref()?;
            Some((
                node.id.clone(),
                away.cites.clone(),
                away.package.clone(),
                away.label
                    .iter()
                    .map(|line| {
                        assert_eq!(line.role, TextRole::Module);
                        line.text.clone()
                    })
                    .collect(),
            ))
        })
        .collect();
    let row = |id: &str, cites: &str, label: &str| {
        (
            id.to_owned(),
            cites.to_owned(),
            "pkg_braking".to_owned(),
            vec![label.to_owned()],
        )
    };
    assert_eq!(
        away,
        [
            row("away_goal_cited", "BG1", "Braking"),
            row("away_goal_asserted", "BG2", "Braking"),
            row("away_goal_interface", "BG2", "BrakingInterface"),
            row("away_assumption_cited", "BA1", "Braking"),
            row("away_assumption_assumed", "BA1", "Braking"),
            row("away_justification_cited", "BJ1", "Braking"),
            row("away_justification_axiomatic", "BJ1", "Braking"),
            row("away_solution", "BSn1", "Braking"),
            row("away_solution_interface", "BSn1", "BrakingInterface"),
            row("away_context", "BC1", "Braking"),
        ]
    );
    // GSN v3 Table 1:4-1: an away solution a semi-circle on a rectangle,
    // an away context a rectangle with its top corners rounded.
    let shape = |id: &str| {
        at.diagram
            .nodes
            .iter()
            .find(|node| node.id == id)
            .map(|node| node.shape)
    };
    let semicircle = shape("away_solution");
    assert!(
        matches!(semicircle, Some(Shape::Dome { rect, dome }) if (dome - rect.width / 2.0).abs() < 0.01),
        "{semicircle:?}"
    );
    let top = shape("away_context");
    assert!(matches!(top, Some(Shape::RoundedTop { .. })), "{top:?}");
    let dome = at
        .diagram
        .nodes
        .iter()
        .find(|node| node.id == "away_assumption_cited")
        .map(|node| node.shape);
    assert!(matches!(dome, Some(Shape::Dome { .. })), "{dome:?}");
    for (id, code) in [
        ("cites_own", "AF-VIEW-004"),
        ("names_nothing", "AF-VIEW-019"),
        ("other_file", "AF-VIEW-020"),
        ("declared_otherwise", "AF-VIEW-021"),
        ("reference_cites_goal", "AF-VIEW-019"),
    ] {
        let details = core.element(id).unwrap_or_else(|| panic!("no {id}"));
        let codes: Vec<&str> = details.codes.iter().map(|c| c.code.as_str()).collect();
        assert_eq!(codes, [code], "{id}");
    }
}

#[test]
fn a_module_is_added_shown_renamed_and_removed_from_the_case_explorer() {
    use af_api::contract::EditResult;
    let mut core = core("en");
    assert!(matches!(
        core.add_module(None, "Steering"),
        EditResult::Refused { ref code } if code == "AF-EDIT-007"
    ));
    core.open(&testdata("sacm/sacm_example_core_argument.sacm.xmi"));
    let removal = |core: &Core, id: &str| {
        core.packages()
            .into_iter()
            .find(|package| package.id == id)
            .map(|package| package.removal_refusal)
    };
    // The sample's one argument package holds its argument; its case
    // package is not removed from the Case Explorer at all.
    assert_eq!(
        removal(&core, "argpkg_braking"),
        Some(Some("AF-EDIT-061".to_owned()))
    );
    assert_eq!(removal(&core, "acp_vehicle_braking"), Some(None));
    // Added beside it: the package is the element answered.
    let EditResult::Applied {
        revision: 2,
        element: Some(package),
        ..
    } = core.add_module(Some("argpkg_braking"), " Steering ")
    else {
        panic!("not added");
    };
    let listed = core
        .packages()
        .into_iter()
        .find(|item| item.id == package)
        .expect("in the Case Explorer");
    assert_eq!(listed.kind, "ArgumentPackage");
    assert_eq!(listed.name.as_deref(), Some("Steering"));
    assert_eq!(listed.elements, 0);
    assert_eq!(listed.removal_refusal, None);
    // Shown, it draws nothing.
    assert!(core.show_package(Some(&package)));
    let diagram = core.diagram().expect("open");
    assert_eq!(diagram.package.as_deref(), Some(package.as_str()));
    assert!(diagram.diagram.nodes.is_empty());
    // Renamed; a name another module has is refused.
    assert!(matches!(
        core.rename_module(&package, "BrakingArgumentPackage"),
        EditResult::Refused { ref code } if code == "AF-EDIT-059"
    ));
    assert!(matches!(
        core.rename_module(&package, ""),
        EditResult::Refused { ref code } if code == "AF-EDIT-058"
    ));
    assert!(matches!(
        core.rename_module(&package, "Chassis"),
        EditResult::Applied { revision: 3, .. }
    ));
    assert!(matches!(
        core.rename_module(&package, "Chassis"),
        EditResult::Unchanged
    ));
    // Removed as the menu of its revision offered; the whole case is shown.
    assert!(matches!(
        core.remove_module(&package, 2),
        EditResult::Refused { ref code } if code == "AF-EDIT-009"
    ));
    assert!(matches!(
        core.remove_module("argpkg_braking", 3),
        EditResult::Refused { ref code } if code == "AF-EDIT-061"
    ));
    assert!(matches!(
        core.remove_module(&package, 3),
        EditResult::Applied { revision: 4, .. }
    ));
    assert!(removal(&core, &package).is_none());
    assert_eq!(core.diagram().expect("open").package, None);
    // One undo step each.
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert_eq!(
        core.packages()
            .into_iter()
            .find(|item| item.id == package)
            .and_then(|item| item.name)
            .as_deref(),
        Some("Chassis")
    );
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert!(removal(&core, &package).is_none());
}

#[test]
fn the_only_module_of_a_file_is_not_removed_and_the_file_still_writes_and_recovers() {
    use af_api::contract::{EditResult, RecoveryCopy, WriteResult};
    let mut core = core("en");
    let only = br#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:ArgumentPackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="pkg_only">
  <name content="Only" />
</sacm:ArgumentPackage>
"#;
    core.open(only);
    let listed = core
        .packages()
        .into_iter()
        .find(|item| item.id == "pkg_only")
        .expect("in the Case Explorer");
    assert_eq!(listed.removal_refusal.as_deref(), Some("AF-EDIT-063"));
    assert!(matches!(
        core.remove_module("pkg_only", 1),
        EditResult::Refused { ref code } if code == "AF-EDIT-063"
    ));
    assert!(matches!(
        core.write(),
        WriteResult::Written { revision: 1, .. }
    ));
    // A change, so a recovery copy is kept, and it is written.
    assert!(matches!(
        core.rename_module("pkg_only", "Alone"),
        EditResult::Applied { revision: 2, .. }
    ));
    assert!(matches!(
        core.recovery_copy("only.sacm.xmi", 0.0),
        RecoveryCopy::Keep { revision: 2, .. }
    ));
}

#[test]
fn an_away_element_is_offered_added_shown_read_only_and_undone() {
    use af_api::contract::{EditResult, ElementKind, NodeKind};
    let mut core = core("en");
    assert!(core.away_choices("G1").is_none(), "nothing open");
    assert!(matches!(
        core.add_away("G1", ElementKind::Goal, "BG1", false, None, 1),
        EditResult::Refused { ref code } if code == "AF-EDIT-007"
    ));
    core.open(&testdata("sacm/modular.sacm.xmi"));
    let revision = core.revision();
    // Under G1 of Vehicle: each kind, from Braking alone, its goals,
    // solution, context, assumption and justification (MX6, MX7).
    let choices = core.away_choices("G1").expect("open");
    assert_eq!(choices.revision, revision);
    let kinds: Vec<(ElementKind, Option<String>)> = choices
        .kinds
        .iter()
        .map(|choice| (choice.kind, choice.refusal.clone()))
        .collect();
    assert_eq!(
        kinds,
        [
            (ElementKind::Goal, None),
            (ElementKind::Solution, None),
            (ElementKind::Context, None),
            (ElementKind::Assumption, None),
            (ElementKind::Justification, None)
        ]
    );
    assert_eq!(choices.modules.len(), 1);
    assert_eq!(choices.modules[0].id, "pkg_braking");
    assert_eq!(choices.modules[0].identifier, "Braking");
    let offered: Vec<(&str, NodeKind)> = choices.modules[0]
        .elements
        .iter()
        .map(|element| (element.id.as_str(), element.kind))
        .collect();
    assert_eq!(
        offered,
        [
            ("BG1", NodeKind::Goal),
            ("BG2", NodeKind::Goal),
            ("BA1", NodeKind::Assumption),
            ("BJ1", NodeKind::Justification),
            ("BSn1", NodeKind::Solution),
            ("BC1", NodeKind::Context)
        ]
    );
    assert_eq!(
        choices.modules[0].elements[0].statement.as_deref(),
        Some("The braking system is acceptably safe.")
    );
    // Under an away goal: nothing (MX8).
    let under = core.away_choices("away_goal_cited").expect("open");
    assert!(under.modules.is_empty());
    assert!(
        under
            .kinds
            .iter()
            .all(|choice| choice.refusal.as_deref() == Some("AF-EDIT-066"))
    );
    // Added at the menu's revision only.
    assert!(matches!(
        core.add_away("G1", ElementKind::Goal, "BG1", false, None, revision + 1),
        EditResult::Refused { ref code } if code == "AF-EDIT-009"
    ));
    assert!(matches!(
        core.add_away("G1", ElementKind::Goal, "S1", false, None, revision),
        EditResult::Refused { ref code } if code == "AF-EDIT-064"
    ));
    let EditResult::Applied {
        element: Some(away),
        ..
    } = core.add_away(
        "G1",
        ElementKind::Justification,
        "BJ1",
        false,
        None,
        revision,
    )
    else {
        panic!("not added");
    };
    // Its details: the cited texts, read-only, and where it comes from.
    let details = core.element(&away).expect("drawn");
    assert_eq!(details.kind, NodeKind::Justification);
    assert_eq!(details.identifier, "BJ1");
    assert_eq!(
        details.statement.as_deref(),
        Some("Brake wear stays within limits between services.")
    );
    let shown = details.away.expect("away");
    assert_eq!(shown.cites, "BJ1");
    assert_eq!(shown.module, "Braking");
    assert_eq!(shown.package, "pkg_braking");
    assert!(details.codes.is_empty(), "{:?}", details.codes);
    assert!(matches!(
        core.set_text(&away, af_api::contract::TextField::Name, "Mine"),
        EditResult::Refused { ref code } if code == "AF-EDIT-067"
    ));
    // Its compartment is drawn.
    let diagram = core.diagram().expect("open");
    let drawn = diagram
        .diagram
        .nodes
        .iter()
        .find(|node| node.id == away)
        .expect("drawn");
    assert!(drawn.away.is_some());
    // BJ1 is not removed while away elements cite it: the refusal names
    // them, the fixture's two and the new one, each in its module (W63).
    let removal = core.removal("BJ1").expect("open");
    assert_eq!(removal.refusal.as_deref(), Some("AF-EDIT-068"));
    let citers: Vec<(&str, &str, &str)> = removal
        .cited_by
        .iter()
        .map(|citer| {
            (
                citer.id.as_str(),
                citer.identifier.as_str(),
                citer.module.as_str(),
            )
        })
        .collect();
    assert_eq!(
        citers,
        [
            ("away_justification_cited", "BJ1", "Vehicle"),
            ("away_justification_axiomatic", "BJ1", "Vehicle"),
            (away.as_str(), "BJ1", "Vehicle")
        ]
    );
    // A removal that may be made names none.
    assert!(core.removal(&away).expect("open").cited_by.is_empty());
    // One undo step.
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert!(core.element(&away).is_none());
    // A new, empty module is offered too, with nothing to cite, so the
    // dialog can say so (MX6); the kinds are offered as before.
    let EditResult::Applied {
        element: Some(empty),
        ..
    } = core.add_module(Some("pkg_braking"), "Steering")
    else {
        panic!("not added");
    };
    let choices = core.away_choices("G1").expect("open");
    let listed: Vec<(&str, &str, usize)> = choices
        .modules
        .iter()
        .map(|module| {
            (
                module.id.as_str(),
                module.identifier.as_str(),
                module.elements.len(),
            )
        })
        .collect();
    assert_eq!(
        listed,
        [
            ("pkg_braking", "Braking", 6),
            (empty.as_str(), "Steering", 0)
        ]
    );
    assert!(choices.kinds.iter().all(|choice| choice.refusal.is_none()));
}

#[test]
fn the_details_say_which_module_references_a_first_public_mark_changes() {
    // #1771: Vehicle names Braking twice; Braking has no interface, so each
    // stands for BG1, its top goal (V16). With BSn1 public they stand for
    // none; with BG1 public, for the same.
    let mut core = core("en");
    core.open(&testdata("sacm/modular-references.sacm.xmi"));
    let goals = |core: &af_api::Core| {
        core.element("ref_braking")
            .and_then(|details| details.reference)
            .map(|reference| reference.goals)
    };
    assert_eq!(goals(&core), Some(vec!["BG1".to_owned()]));
    let changed = |core: &af_api::Core, id: &str| -> Vec<(String, String)> {
        core.element(id)
            .and_then(|details| details.public_narrowing)
            .expect("Braking has no interface")
            .references
            .into_iter()
            .map(|reference| (reference.identifier, reference.module))
            .collect()
    };
    let named = ("Braking".to_owned(), "Vehicle".to_owned());
    assert_eq!(changed(&core, "BSn1"), [named.clone(), named]);
    assert_eq!(changed(&core, "BG1"), []);
    core.set_public("BSn1", true, None, core.revision());
    assert_eq!(goals(&core), Some(Vec::new()));
}

#[test]
fn the_details_say_what_a_public_mark_narrows_and_what_clearing_it_shares_again() {
    // MX16 (decided 6 December 2026): before the first public mark of a
    // module with no interface, the away elements it narrows; on the last
    // mark of an interface the editor made, the module shared again.
    use af_api::contract::EditResult;
    let mut core = core("en");
    core.open(&testdata("sacm/modular-public.sacm.xmi"));
    let details = core.element("SSn1").expect("SSn1");
    let narrowing = details.public_narrowing.expect("Steering has no interface");
    assert_eq!(narrowing.module, "Steering");
    let affected: Vec<(&str, &str)> = narrowing
        .affected
        .iter()
        .map(|citer| (citer.id.as_str(), citer.module.as_str()))
        .collect();
    assert_eq!(affected, [("away_steering", "Vehicle")]);
    assert_eq!(details.public_widening, None);
    // Braking has an interface: nothing narrows, and its named interface
    // stays when BG1's mark is cleared.
    let details = core.element("BG2").expect("BG2");
    assert_eq!(details.public_narrowing, None);
    assert_eq!(core.element("BG1").expect("BG1").public_widening, None);
    assert!(matches!(
        core.set_public("SSn1", true, None, core.revision()),
        EditResult::Applied { .. }
    ));
    let details = core.element("SSn1").expect("SSn1");
    assert_eq!(details.public_narrowing, None);
    assert_eq!(details.public_widening.as_deref(), Some("Steering"));
    // Removed instead, the interface goes with it, and the removal says so.
    let removal = core.removal("SSn1").expect("open");
    assert_eq!(removal.shared_again, ["Steering"]);
    assert!(core.removal("BG1").expect("open").shared_again.is_empty());
}

#[test]
fn the_public_mark_is_set_from_the_core_drawn_and_listed_with_a_removal() {
    // W67, R26, W18 (MX16): set, drawn, said in the details, refused where
    // the plan refuses it, and listed with the element's removal.
    use af_api::contract::{Decorator, EditResult};
    let mut core = core("en");
    assert!(matches!(
        core.set_public("SG1", true, None, 0),
        EditResult::Refused { ref code } if code == "AF-EDIT-007"
    ));
    core.open(&testdata("sacm/modular-public.sacm.xmi"));
    let drawn = |core: &mut Core, id: &str| {
        core.diagram()
            .and_then(|at| at.diagram.nodes.into_iter().find(|node| node.id == id))
            .is_some_and(|node| {
                node.decorators
                    .iter()
                    .any(|decorator| matches!(decorator, Decorator::Public { .. }))
            })
    };
    assert!(drawn(&mut core, "BG1") && !drawn(&mut core, "SG1"));
    let details = core.element("BA1").expect("BA1");
    assert!(details.public);
    assert_eq!(details.public_refusal.as_deref(), Some("AF-EDIT-072"));
    let citers: Vec<&str> = details
        .public_cited_by
        .iter()
        .map(|citer| citer.id.as_str())
        .collect();
    assert_eq!(citers, ["away_through"]);
    let details = core.element("SG1").expect("SG1");
    assert!(!details.public && details.public_refusal.is_none());
    assert!(details.public_cited_by.is_empty());
    // Only what the interface publishes is offered of Braking.
    let choices = core.away_choices("G1").expect("open");
    let braking = choices
        .modules
        .iter()
        .find(|module| module.identifier == "Braking")
        .expect("Braking");
    assert!(braking.interface);
    let offered: Vec<&str> = braking
        .elements
        .iter()
        .map(|element| element.id.as_str())
        .collect();
    assert_eq!(offered, ["BG1", "BA1"]);
    // Set: drawn, then removed with its publication listed.
    let revision = core.revision();
    assert!(matches!(
        core.set_public("SSn1", true, None, revision),
        EditResult::Applied { .. }
    ));
    assert!(drawn(&mut core, "SSn1"));
    let removal = core.removal("SSn1").expect("open");
    assert_eq!(removal.refusal, None);
    let listed: Vec<(&str, &str, &str)> = removal
        .publications
        .iter()
        .map(|publication| {
            (
                publication.element.as_str(),
                publication.identifier.as_str(),
                publication.interface.as_str(),
            )
        })
        .collect();
    assert_eq!(listed, [("SSn1", "SSn1", "pkg_steering_interface")]);
    // Undo takes it back; cleared, the mark goes.
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert!(!drawn(&mut core, "SSn1"));
    assert!(matches!(
        core.set_public("BG1", false, None, core.revision()),
        EditResult::Applied { .. }
    ));
    assert!(!drawn(&mut core, "BG1"));
    assert!(matches!(
        core.set_public("nothing", true, None, core.revision()),
        EditResult::Refused { ref code } if code == "AF-EDIT-011"
    ));
}

#[test]
fn a_module_reference_is_offered_added_drawn_with_its_module_and_undone() {
    use af_api::contract::{EditResult, NodeKind, Shape, TextField};
    let mut core = core("en");
    assert!(matches!(
        core.add_module_reference("G1", "pkg_braking", false, 1),
        EditResult::Refused { ref code } if code == "AF-EDIT-007"
    ));
    core.open(&testdata("sacm/modular-references.sacm.xmi"));
    let revision = core.revision();
    // The fixture's: a module reference names its module, drawn with its
    // tab, and opens it; a contract reference opens its contract module
    // (R30; the contracts plan's K1 narrowed AF-VIEW-022).
    let diagram = core.diagram().expect("open");
    let drawn = |id: &str| {
        diagram
            .diagram
            .nodes
            .iter()
            .find(|node| node.id == id)
            .unwrap_or_else(|| panic!("{id}"))
            .clone()
    };
    let braking = drawn("ref_braking");
    assert_eq!(braking.kind, NodeKind::ModuleReference);
    assert_eq!(braking.opens_module.as_deref(), Some("pkg_braking"));
    let Shape::ModuleReference { rect, tab } = braking.shape else {
        panic!("{:?}", braking.shape);
    };
    assert_eq!((tab.x, tab.y + tab.height), (rect.x, rect.y));
    let contract = drawn("ref_contract");
    assert_eq!(contract.kind, NodeKind::ContractReference);
    assert_eq!(contract.opens_module.as_deref(), Some("contract_brakes"));
    let Shape::ContractReference {
        rect,
        tab,
        bottom_tab,
    } = contract.shape
    else {
        panic!("{:?}", contract.shape);
    };
    assert_eq!(
        (bottom_tab.x + bottom_tab.width, bottom_tab.y),
        (rect.x + rect.width, rect.y + rect.height)
    );
    assert_eq!(
        (tab.width, tab.height),
        (bottom_tab.width, bottom_tab.height)
    );
    let details = core.element("ref_contract").expect("drawn");
    let named = details.reference.expect("a reference");
    assert_eq!(
        (named.names.as_str(), named.identifier.as_str()),
        ("contract_brakes", "BrakingContract")
    );
    assert_eq!(details.identifier, "BrakingContract");
    assert!(named.opens);
    assert!(
        !details.codes.iter().any(|code| code.code == "AF-VIEW-022"),
        "{:?}",
        details.codes
    );
    let details = core.element("ref_braking").expect("drawn");
    let named = details.reference.expect("a reference");
    assert_eq!(
        (named.names.as_str(), named.identifier.as_str()),
        ("pkg_braking", "Braking")
    );
    assert!(details.away.is_none());
    // Under G2: in support and as context, Braking and Steering, not Vehicle.
    let choices = core.away_choices("G2").expect("open");
    assert_eq!(choices.reference.refusal, None);
    assert_eq!(choices.reference.context_refusal, None);
    let named: Vec<(&str, Option<&str>, Option<&str>)> = choices
        .modules
        .iter()
        .map(|module| {
            (
                module.id.as_str(),
                module.reference_refusal.as_deref(),
                module.reference_context_refusal.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        named,
        [("pkg_braking", None, None), ("pkg_steering", None, None)]
    );
    // Under a Strategy, as context only; under a reference, nothing.
    let strategy = core.away_choices("S1").expect("open");
    assert_eq!(strategy.reference.refusal.as_deref(), Some("AF-EDIT-003"));
    assert_eq!(strategy.reference.context_refusal, None);
    let under = core.away_choices("ref_braking").expect("open");
    assert_eq!(under.reference.refusal.as_deref(), Some("AF-EDIT-074"));
    assert_eq!(
        under.reference.context_refusal.as_deref(),
        Some("AF-EDIT-074")
    );
    // Added at the menu's revision only, naming another module.
    assert!(matches!(
        core.add_module_reference("G2", "pkg_steering", false, revision + 1),
        EditResult::Refused { ref code } if code == "AF-EDIT-009"
    ));
    assert!(matches!(
        core.add_module_reference("G2", "pkg_vehicle", false, revision),
        EditResult::Refused { ref code } if code == "AF-EDIT-076"
    ));
    assert!(matches!(
        core.add_module_reference("G2", "contract_brakes", false, revision),
        EditResult::Refused { ref code } if code == "AF-EDIT-060"
    ));
    let EditResult::Applied {
        element: Some(added),
        ..
    } = core.add_module_reference("G2", "pkg_steering", true, revision)
    else {
        panic!("not added");
    };
    let details = core.element(&added).expect("drawn");
    assert_eq!(details.kind, NodeKind::ModuleReference);
    assert_eq!(details.identifier, "Steering");
    assert_eq!(
        details.reference.map(|named| named.names).as_deref(),
        Some("pkg_steering")
    );
    // Its identifier is the module's; its statement is its own.
    assert!(matches!(
        core.set_text(&added, TextField::Identifier, "M9"),
        EditResult::Refused { ref code } if code == "AF-EDIT-075"
    ));
    assert!(matches!(
        core.set_text(&added, TextField::Statement, "Steering argument."),
        EditResult::Applied { .. }
    ));
    // Two undo steps take back the text and the add.
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert!(core.element(&added).is_none());
}

#[test]
fn the_contract_mark_is_set_from_the_core_drawn_and_refused_where_gsn_refuses_it() {
    // W70, R29, AF-GSN-020 (MX18): set, drawn instead of the undeveloped
    // diamond, said in the details, refused on a supported goal, on what is
    // no goal and on an away goal, and checked.
    use af_api::contract::{Decorator, EditResult};
    let mut core = core("en");
    assert!(matches!(
        core.set_supported_by_contract("G2", true, 0),
        EditResult::Refused { ref code } if code == "AF-EDIT-007"
    ));
    core.open(&testdata("sacm/modular-contract.sacm.xmi"));
    let marks = |core: &mut Core, id: &str| -> (bool, bool) {
        let node = core
            .diagram()
            .and_then(|at| at.diagram.nodes.into_iter().find(|node| node.id == id))
            .unwrap_or_else(|| panic!("{id} drawn"));
        (
            node.decorators
                .iter()
                .any(|decorator| matches!(decorator, Decorator::Contract { .. })),
            node.decorators
                .iter()
                .any(|decorator| matches!(decorator, Decorator::Undeveloped { .. })),
        )
    };
    assert_eq!(marks(&mut core, "G2"), (true, false));
    assert_eq!(marks(&mut core, "G3"), (false, true));
    let details = core.element("G2").expect("G2");
    assert!(details.supported_by_contract && !details.undeveloped);
    assert_eq!(details.supported_by_contract_refusal, None);
    let refusal = |core: &Core, id: &str| {
        core.element(id)
            .unwrap_or_else(|| panic!("{id}"))
            .supported_by_contract_refusal
    };
    assert_eq!(refusal(&core, "G1").as_deref(), Some("AF-EDIT-077"));
    assert_eq!(refusal(&core, "S1").as_deref(), Some("AF-EDIT-078"));
    assert_eq!(refusal(&core, "G3"), None);
    assert!(matches!(
        core.set_supported_by_contract("G1", true, 1),
        EditResult::Refused { ref code } if code == "AF-EDIT-077"
    ));
    // The undeveloped goal marked: drawn with the contract symbol instead.
    assert!(matches!(
        core.set_supported_by_contract("G3", true, 1),
        EditResult::Applied { revision: 2, .. }
    ));
    assert_eq!(marks(&mut core, "G3"), (true, false));
    // Nothing is added in support under it; the menu says why.
    let choices = core.add_choices(Some("G3")).expect("open");
    assert!(
        choices
            .choices
            .iter()
            .filter(|choice| matches!(
                choice.kind,
                af_api::contract::ElementKind::Goal
                    | af_api::contract::ElementKind::Strategy
                    | af_api::contract::ElementKind::Solution
            ))
            .all(|choice| choice.refusal.as_deref() == Some("AF-EDIT-077"))
    );
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert_eq!(marks(&mut core, "G3"), (false, true));

    // A file's mark on a supported goal is an error, AF-GSN-020, with no
    // repair; the away goal repeating a marked goal is not reported.
    core.open(&testdata("sacm/modular-contract-checks.sacm.xmi"));
    let problems = core.problems().expect("open");
    let found: Vec<_> = problems
        .problems
        .iter()
        .filter(|problem| problem.code == "AF-GSN-020")
        .collect();
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].requirement.as_deref(), Some("GSN3-MOD-013"));
    assert!(found[0].repairs.is_empty());
    assert_eq!(
        refusal(&core, "away_braking").as_deref(),
        Some("AF-EDIT-067")
    );
}

#[test]
fn k4_support_between_modules_is_checked_in_the_problem_list() {
    use af_api::contract::{ArgumentValue, ProblemSeverity};
    let mut core = core("en");
    core.open(&testdata("sacm/cross-module-checks.sacm.xmi"));
    let problems = core.problems().expect("open");
    let of = |code: &str| -> Vec<&af_api::contract::Problem> {
        problems
            .problems
            .iter()
            .filter(|problem| problem.code == code)
            .collect()
    };
    // CA12: the circle through the two modules' away goals, its goals and
    // Strategy named as the whole case shows them (MX22), an error under
    // the cross-module rules' requirement, with no repair.
    let circle = of("AF-GSN-025");
    assert_eq!(circle.len(), 1, "{circle:?}");
    assert!(matches!(circle[0].severity, ProblemSeverity::Error));
    assert_eq!(circle[0].requirement.as_deref(), Some("GSN3-MOD-014"));
    let shown: Vec<Option<&str>> = circle[0]
        .elements
        .iter()
        .map(|element| element.identifier.as_deref())
        .collect();
    assert_eq!(
        shown,
        [
            Some("[Vehicle]G1"),
            Some("S1"),
            Some("[Vehicle]G2"),
            Some("[Braking]G1"),
            Some("[Braking]G2")
        ]
    );
    assert!(circle[0].repairs.is_empty());
    assert!(of("AF-GSN-001").is_empty());
    // The contract check: G3, supported here, cited at the steering
    // contract's top, which the problem names by its identifier (R28).
    let supported = of("AF-GSN-026");
    assert_eq!(supported.len(), 1, "{supported:?}");
    assert!(matches!(supported[0].severity, ProblemSeverity::Error));
    assert_eq!(supported[0].requirement.as_deref(), Some("GSN3-MOD-014"));
    assert_eq!(supported[0].elements[0].id, "v_G3");
    assert_eq!(supported[0].elements[1].id, "c_away_required");
    assert_eq!(supported[0].arguments.len(), 1);
    assert_eq!(supported[0].arguments[0].name, "contract");
    assert_eq!(
        supported[0].arguments[0].value,
        ArgumentValue::Text("SteeringContract".to_owned())
    );
    assert!(supported[0].repairs.is_empty());
}

#[test]
fn k1_a_contract_module_is_shown_and_its_reference_opens_it() {
    use af_api::contract::NodeKind;
    let mut core = core("en");
    core.open(&testdata("sacm/contract.sacm.xmi"));
    // The Case Explorer lists the binding; it is shown as a diagram (R30).
    let listed: Vec<(String, String)> = core
        .packages()
        .into_iter()
        .map(|package| (package.id, package.kind))
        .collect();
    assert!(listed.contains(&(
        "contract_braking".to_owned(),
        "ArgumentPackageBinding".to_owned()
    )));
    // The contract reference in the vehicle module opens it (R28).
    let details = core.element("ref_contract").expect("drawn");
    let named = details.reference.expect("a reference");
    assert_eq!(named.names, "contract_braking");
    assert!(named.opens);
    assert!(core.show_package(Some(&named.names)));
    let diagram = core.diagram().expect("open");
    assert_eq!(diagram.package.as_deref(), Some("contract_braking"));
    let ids: Vec<&str> = diagram
        .diagram
        .nodes
        .iter()
        .map(|node| node.id.as_str())
        .collect();
    assert_eq!(
        ids.len(),
        4,
        "the contract module's away elements only: {ids:?}"
    );
    // Its nodes are the contract module's: Element Properties' package.
    let top = core.element("away_required").expect("drawn");
    assert_eq!(top.kind, NodeKind::Goal);
    assert_eq!(top.package.as_deref(), Some("contract_braking"));
    assert!(top.away.is_some());
    // An interface is not shown.
    assert!(!core.show_package(Some("api_vehicle")));
    assert_eq!(
        core.diagram().expect("open").package.as_deref(),
        Some("contract_braking")
    );
    // No error or warning: libSACM's validation and the GSN checks are
    // clean. What is left is information: the interfaces kept out (R15),
    // and EV.1's candidates.
    let problems = core.problems().expect("open").problems;
    let serious: Vec<_> = problems
        .iter()
        .filter(|problem| problem.severity != af_api::contract::ProblemSeverity::Info)
        .collect();
    assert!(serious.is_empty(), "{serious:?}");
}

#[test]
fn k2_a_contract_module_is_made_given_away_elements_and_removed() {
    use af_api::contract::{EditResult, ElementKind};
    let mut core = core("en");
    core.open(&testdata("sacm/contract.sacm.xmi"));
    // The dialog's modules: both have an interface.
    let participants = core.contract_participants().expect("open");
    let offered: Vec<(&str, Option<&str>)> = participants
        .modules
        .iter()
        .map(|module| (module.id.as_str(), module.refusal.as_deref()))
        .collect();
    assert_eq!(offered, [("pkg_vehicle", None), ("pkg_braking", None)]);
    // Made, it is the element answered, and the Case Explorer lists it,
    // opening it, removable while it holds nothing (W73).
    let EditResult::Applied { element, .. } = core.add_contract_module(
        "Second",
        &["pkg_vehicle".to_owned(), "pkg_braking".to_owned()],
    ) else {
        panic!("made");
    };
    let k = element.expect("the contract module");
    let row = core
        .packages()
        .into_iter()
        .find(|package| package.id == k)
        .expect("listed");
    assert!(row.opens);
    assert_eq!(row.removal_refusal, None);
    // Shown, its canvas adds no element of its own (CA4)...
    assert!(core.show_package(Some(&k)));
    let canvas = core.add_choices(None).expect("open");
    assert_eq!(
        canvas.choices[0].refusal.as_deref(),
        Some("AF-EDIT-080"),
        "{canvas:?}"
    );
    assert!(canvas.choices.iter().all(|choice| choice.refusal.is_some()));
    // ...but its top away goal, from the participants (W72).
    let away = core.away_choices(&k).expect("open");
    let goal = away
        .kinds
        .iter()
        .find(|choice| choice.kind == ElementKind::Goal)
        .expect("listed");
    assert_eq!(goal.refusal, None);
    let revision = away.revision;
    let EditResult::Applied { element, .. } =
        core.add_away(&k, ElementKind::Goal, "G2", false, None, revision)
    else {
        panic!("added");
    };
    let top = element.expect("the away goal");
    let revision = core.away_choices(&top).expect("open").revision;
    assert!(matches!(
        core.add_away(&top, ElementKind::Goal, "BG1", false, None, revision),
        EditResult::Applied { .. }
    ));
    assert_eq!(
        core.diagram().expect("open").package.as_deref(),
        Some(k.as_str())
    );
    // Not removed while it holds anything (AF-EDIT-061)...
    let row = core
        .packages()
        .into_iter()
        .find(|package| package.id == k)
        .expect("listed");
    assert_eq!(row.removal_refusal.as_deref(), Some("AF-EDIT-061"));
    let revision = core.away_choices(&top).expect("open").revision;
    assert!(matches!(
        core.remove_module(&k, revision),
        EditResult::Refused { .. }
    ));
    // ...and each step is undone.
    for _ in 0..3 {
        assert!(matches!(core.undo(), EditResult::Applied { .. }));
    }
    assert!(core.packages().iter().all(|package| package.id != k));
}

#[test]
fn k1_a_contract_module_shown_stays_shown_across_an_edit_and_its_undo() {
    use af_api::contract::{EditResult, TextField};
    let mut core = core("en");
    core.open(&testdata("sacm/contract.sacm.xmi"));
    // The Case Explorer row opens it; an interface's does not.
    let opens: Vec<(String, bool)> = core
        .packages()
        .into_iter()
        .map(|package| (package.id, package.opens))
        .collect();
    assert!(opens.contains(&("contract_braking".to_owned(), true)));
    assert!(opens.contains(&("pkg_vehicle".to_owned(), true)));
    assert!(opens.contains(&("api_vehicle".to_owned(), false)));
    assert!(core.show_package(Some("contract_braking")));
    // An edit, here of a goal another module holds, and its undo: the
    // contract module stays shown, as a module does.
    assert!(matches!(
        core.set_text("G1", TextField::Name, "Vehicle"),
        EditResult::Applied { .. }
    ));
    assert_eq!(
        core.diagram().expect("open").package.as_deref(),
        Some("contract_braking")
    );
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert_eq!(
        core.diagram().expect("open").package.as_deref(),
        Some("contract_braking")
    );
}

#[test]
fn a_module_of_modules_opens_its_architecture_view_and_takes_a_module_inside() {
    // MX21 (a), M10.
    use af_api::contract::EditResult;
    let mut core = core("en");
    core.open(&testdata("sacm/nested-modules.sacm.xmi"));
    let listed = |core: &Core, id: &str| {
        core.packages()
            .into_iter()
            .find(|package| package.id == id)
            .unwrap_or_else(|| panic!("{id} listed"))
    };
    // The module of modules: no argument view; its row opens its
    // architecture view (K3, CA9).
    let system = listed(&core, "pkg_system");
    assert!(system.holds_modules && !system.opens && system.architecture);
    assert_eq!(system.inside_refusal, None);
    assert_eq!(system.removal_refusal.as_deref(), Some("AF-EDIT-061"));
    assert!(core.show_package(Some("pkg_system")));
    let shown = core.diagram().expect("drawn");
    assert!(shown.architecture);
    assert_eq!(shown.package.as_deref(), Some("pkg_system"));
    assert!(core.show_package(None));
    // A module with an argument opens and takes no module inside.
    let vehicle = listed(&core, "pkg_vehicle");
    assert!(!vehicle.holds_modules && vehicle.opens);
    assert_eq!(vehicle.inside_refusal.as_deref(), Some("AF-EDIT-087"));
    assert!(matches!(
        core.add_module_inside("pkg_vehicle", "Front"),
        EditResult::Refused { ref code } if code == "AF-EDIT-087"
    ));
    // Every other package has no reason of its own.
    assert_eq!(listed(&core, "api_system").inside_refusal, None);
    // Added inside: the package is the element answered, and it opens.
    let EditResult::Applied {
        element: Some(package),
        ..
    } = core.add_module_inside("pkg_system", "Steering")
    else {
        panic!("not added");
    };
    let made = listed(&core, &package);
    assert_eq!(made.level, listed(&core, "pkg_vehicle").level);
    assert!(made.opens && made.inside_refusal.is_none());
    assert!(core.show_package(Some(&package)));
    // Undo takes it back as one step.
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert!(listed(&core, "pkg_system").holds_modules);
    // A module shown that a module is added inside, as a proposal may: it
    // has no argument view after, so its architecture view is shown (CA9).
    let EditResult::Applied {
        element: Some(empty),
        ..
    } = core.add_module(Some("pkg_operations"), "Platform")
    else {
        panic!("not added");
    };
    assert!(core.show_package(Some(&empty)));
    assert_eq!(
        core.diagram().expect("drawn").package.as_deref(),
        Some(empty.as_str())
    );
    assert!(matches!(
        core.add_module_inside(&empty, "Chassis"),
        EditResult::Applied { .. }
    ));
    assert!(!listed(&core, &empty).opens);
    let shown = core.diagram().expect("drawn");
    assert_eq!(shown.package.as_deref(), Some(empty.as_str()));
    assert!(shown.architecture);
    // Undone, it holds no module and its argument view is shown again.
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    let shown = core.diagram().expect("drawn");
    assert_eq!(shown.package.as_deref(), Some(empty.as_str()));
    assert!(!shown.architecture);
}

#[test]
fn a_mixed_module_opens_its_argument_and_says_sacm_pkg_001() {
    let mut core = core("en");
    core.open(&testdata("sacm/nested-modules-mixed.sacm.xmi"));
    let system = core
        .packages()
        .into_iter()
        .find(|package| package.id == "pkg_system")
        .expect("listed");
    assert!(system.holds_modules && system.opens);
    assert_eq!(system.inside_refusal.as_deref(), Some("AF-EDIT-087"));
    let problems = core.problems().expect("open").problems;
    assert!(
        problems
            .iter()
            .any(|problem| problem.code == "SACM-PKG-001"),
        "{problems:?}"
    );
    assert!(core.show_package(Some("pkg_system")));
    let diagram = core.diagram().expect("open");
    let ids: Vec<&str> = diagram
        .diagram
        .nodes
        .iter()
        .map(|node| node.id.as_str())
        .collect();
    assert_eq!(ids.len(), 2, "{ids:?}");
}

/// #1684: a line of the architecture view is of no SACM element; what it
/// sums up is told from the view, by the modules' identifiers.
#[test]
fn a_line_of_the_architecture_view_tells_its_modules_and_what_runs_each_way() {
    use af_api::contract::ModuleRelation::{Composite, InContextOf, SupportedBy};
    let mut core = core("en");
    core.open(&testdata("sacm/architecture.sacm.xmi"));
    assert!(core.show_package(None));
    assert!(
        core.module_line("pkg_vehicle->pkg_steering").is_none(),
        "an argument view draws no such line"
    );
    assert!(core.show_architecture(None));
    // One way, through no interface.
    let one = core
        .module_line("pkg_vehicle->pkg_steering")
        .expect("drawn");
    assert_eq!(one.from.identifier, "Vehicle");
    assert_eq!(one.to.identifier, "Steering");
    assert_eq!((one.forward, one.backward), (SupportedBy, None));
    assert!(one.from.interfaces.is_empty() && one.to.interfaces.is_empty());
    // Both ways, each its own, through an interface at either end.
    let both = core
        .module_line("pkg_vehicle->pkg_environment")
        .expect("drawn");
    assert_eq!(
        (both.forward, both.backward),
        (InContextOf, Some(SupportedBy))
    );
    assert_eq!(both.from.interfaces, ["VehicleInterface"]);
    assert_eq!(both.to.interfaces, ["EnvironmentInterface"]);
    // The composite.
    let composite = core
        .module_line("contract_braking->pkg_braking")
        .expect("drawn");
    assert_eq!(composite.from.identifier, "BrakingContract");
    assert_eq!((composite.forward, composite.backward), (Composite, None));
    // Every line drawn has its details, in a module of modules' view too.
    for of in [None, Some("pkg_platform")] {
        assert!(core.show_architecture(of));
        let diagram = core.diagram().expect("drawn").diagram;
        assert!(!diagram.edges.is_empty());
        for edge in &diagram.edges {
            assert!(core.module_line(&edge.relationship).is_some(), "{edge:?}");
        }
    }
    assert!(core.module_line("pkg_vehicle").is_none(), "no line");
}

/// Contracts plan K3 (CA9, CA13): the architecture view of the whole case
/// and of a module of modules, derived as it is shown.
#[test]
fn k3_the_architecture_view_is_shown_of_the_case_or_a_module_of_modules() {
    let mut core = core("en");
    core.open(&testdata("sacm/architecture.sacm.xmi"));
    let listed = |core: &Core, id: &str| {
        core.packages()
            .into_iter()
            .find(|package| package.id == id)
            .unwrap_or_else(|| panic!("{id} listed"))
    };
    // The case's row and a module of modules' have one; a module of
    // arguments and a contract module have none.
    assert!(listed(&core, "case_architecture").architecture);
    let platform = listed(&core, "pkg_platform");
    assert!(platform.architecture && !platform.opens);
    for id in ["pkg_vehicle", "pkg_sensors", "contract_braking"] {
        assert!(!listed(&core, id).architecture, "{id}");
    }
    // The whole case's: a symbol for each module held in none.
    let layout = core.diagram().expect("open").layout;
    assert!(core.show_architecture(None));
    let shown = core.diagram().expect("drawn");
    assert!(shown.architecture && shown.package.is_none());
    assert!(shown.layout > layout, "a new layout of the same revision");
    let kinds: Vec<(&str, NodeKind)> = shown
        .diagram
        .nodes
        .iter()
        .map(|node| (node.id.as_str(), node.kind))
        .collect();
    assert_eq!(
        kinds,
        [
            ("pkg_vehicle", NodeKind::Module),
            ("pkg_steering", NodeKind::Module),
            ("pkg_environment", NodeKind::Module),
            ("pkg_platform", NodeKind::Module),
            ("pkg_braking", NodeKind::Module),
            ("contract_braking", NodeKind::Contract),
            ("pkg_confidence", NodeKind::Module),
        ]
    );
    assert_eq!(shown.diagram.edges.len(), 6);
    let platform = shown
        .diagram
        .nodes
        .iter()
        .find(|node| node.id == "pkg_platform")
        .expect("drawn");
    assert!(platform.opens_architecture);
    assert_eq!(platform.opens_module.as_deref(), Some("pkg_platform"));
    // Nothing is added in it (CA13).
    assert!(core.add_choices(None).expect("open").choices.is_empty());
    // A module of modules' own; a module of arguments has none, and the
    // view is as it was.
    assert!(!core.show_architecture(Some("pkg_vehicle")));
    assert!(!core.show_architecture(Some("no_such_package")));
    assert!(core.diagram().expect("drawn").package.is_none());
    assert!(core.show_architecture(Some("pkg_platform")));
    let shown = core.diagram().expect("drawn");
    assert!(shown.architecture);
    assert_eq!(shown.package.as_deref(), Some("pkg_platform"));
    let ids: Vec<&str> = shown
        .diagram
        .nodes
        .iter()
        .map(|node| node.id.as_str())
        .collect();
    assert_eq!(ids, ["pkg_sensors", "pkg_compute"]);
    // Its row opens it too, having no argument view (MX21 a).
    assert!(core.show_package(None));
    assert!(core.show_package(Some("pkg_platform")));
    assert!(core.diagram().expect("drawn").architecture);
    // An argument view after it is no architecture view.
    assert!(core.show_package(Some("pkg_vehicle")));
    assert!(!core.diagram().expect("drawn").architecture);
    assert!(!core.add_choices(None).expect("open").choices.is_empty());
    // The case's own package, which its row names, shows the whole case's.
    assert!(core.show_architecture(Some("case_architecture")));
    let shown = core.diagram().expect("drawn");
    assert!(shown.architecture && shown.package.is_none());
    // Its canvas takes nothing (CA13); the whole case's argument view's does.
    let revision = core.revision();
    assert!(matches!(
        core.add(None, ElementKind::Goal, revision),
        EditResult::Refused { ref code } if code == "AF-EDIT-088"
    ));
    assert_eq!(core.revision(), revision);
    assert!(core.show_package(None));
    let added = core.add(None, ElementKind::Goal, revision);
    assert!(matches!(added, EditResult::Applied { .. }), "{added:?}");
}

#[test]
fn k3_a_mixed_module_shows_its_argument_view_or_its_architecture_view() {
    let mut core = core("en");
    core.open(&testdata("sacm/nested-modules-mixed.sacm.xmi"));
    let system = core
        .packages()
        .into_iter()
        .find(|package| package.id == "pkg_system")
        .expect("listed");
    assert!(system.opens && system.architecture);
    assert!(core.show_package(Some("pkg_system")));
    assert!(!core.diagram().expect("drawn").architecture);
    assert!(core.show_architecture(Some("pkg_system")));
    let shown = core.diagram().expect("drawn");
    assert!(shown.architecture);
    assert!(
        shown
            .diagram
            .nodes
            .iter()
            .all(|node| node.kind == NodeKind::Module)
    );
    // Its canvas takes nothing (CA13); its argument view's refuses for its
    // own reason, holding modules.
    let revision = core.revision();
    assert!(matches!(
        core.add(None, ElementKind::Goal, revision),
        EditResult::Refused { ref code } if code == "AF-EDIT-088"
    ));
    assert_eq!(core.revision(), revision);
    assert!(core.show_package(Some("pkg_system")));
    let added = core.add(None, ElementKind::Goal, revision);
    assert!(
        matches!(added, EditResult::Refused { ref code } if code == "AF-EDIT-086"),
        "{added:?}"
    );
}

// ===== The contract table (contracts plan CA14, K5) =====

#[test]
fn k5_a_contract_module_has_its_contract_table_at_the_revision_shown() {
    let mut core = core("en");
    core.open(&testdata("sacm/contract-table.sacm.xmi"));
    let table = core.contract_table("contract_vehicle").expect("a table");
    assert_eq!(table.revision, core.revision());
    assert_eq!(table.identifier, "VehicleContract");
    assert_eq!(table.participants.len(), 3);
    let matched: Vec<(String, Option<String>)> = table
        .matched
        .iter()
        .map(|row| {
            (
                format!(
                    "[{}]{}",
                    row.required.module.identifier, row.required.identifier
                ),
                row.addressed.as_ref().map(|addressed| {
                    format!("[{}]{}", addressed.module.identifier, addressed.identifier)
                }),
            )
        })
        .collect();
    assert_eq!(
        matched,
        [
            ("[Vehicle]G2".to_owned(), Some("[Braking]G1".to_owned())),
            ("[Vehicle]G2".to_owned(), Some("[Sensing]G1".to_owned())),
            ("[Vehicle]G3".to_owned(), None),
        ]
    );
    assert_eq!(table.matched[0].required.kind, NodeKind::Goal);
    assert_eq!(
        table.consistent[0]
            .of
            .iter()
            .map(|of| of.away.as_str())
            .collect::<Vec<_>>(),
        ["away_v_G2"]
    );
    assert_eq!(
        table
            .references
            .iter()
            .map(|row| row.published)
            .collect::<Vec<_>>(),
        [true, false]
    );
    // Its texts in the language of the interface.
    core.set_language("ja");
    let table = core.contract_table("contract_vehicle").expect("a table");
    assert_eq!(
        table.matched[0].required.statement.as_deref(),
        Some("制動は許容できる程度に安全である。")
    );
    // Only a contract module has one.
    for id in ["pkg_vehicle", "api_vehicle", "v_G1", "nothing"] {
        assert!(core.contract_table(id).is_none(), "{id}");
    }
    core.close();
    assert!(core.contract_table("contract_vehicle").is_none());
}

#[test]
fn defeat_is_marked_and_cleared_from_the_core_one_undo_step_each() {
    // W87, W88 (the challenges plan's G6): the menu's answer, the edit at a
    // new revision, the write read back strictly, and undo taking each back.
    use af_api::contract::{DefeatChoice, EditResult, WriteResult};
    let mut core = core("en");
    core.open(&testdata("sacm/defeat.sacm.xmi"));
    let choice = |core: &Core, at: &str, line: Option<(&str, &str)>| -> DefeatChoice {
        core.defeat_choice(at, line).expect("open")
    };
    let written = |core: &mut Core| match core.write() {
        WriteResult::Written { xmi, .. } => xmi,
        WriteResult::Refused { code } => panic!("not written: {code}"),
    };
    let before = written(&mut core);
    // CG1 challenges G2, which is defeated: Clear Defeat is offered.
    let g2 = choice(&core, "G2", None);
    let at = g2.revision;
    assert_eq!((g2.defeated, g2.refusal), (true, None));
    // Nothing challenges G1: Mark Defeated says why not (DF6).
    let g1 = choice(&core, "G1", None);
    assert_eq!(
        (g1.defeated, g1.refusal.as_deref()),
        (false, Some("AF-EDIT-118"))
    );
    // A Strategy cannot hold it (DF5); an away goal shows the cited one's.
    assert_eq!(
        choice(&core, "S1", None).refusal.as_deref(),
        Some("AF-EDIT-117")
    );
    let away = choice(&core, "AG2", None);
    assert_eq!(
        (away.defeated, away.refusal.as_deref()),
        (true, Some("AF-EDIT-067"))
    );
    // G4 records no declaration to restore.
    assert_eq!(
        choice(&core, "G4", None).refusal.as_deref(),
        Some("AF-EDIT-119")
    );
    // The defeated line I2 is cleared, the line's menu saying so first.
    let i2 = choice(&core, "I2", Some(("G1", "G4")));
    assert_eq!((i2.defeated, i2.refusal), (true, None));
    assert!(matches!(
        core.set_defeated("I2", Some(("G1", "G4")), false, at),
        EditResult::Applied { revision, .. } if revision == at + 1
    ));
    assert!(!choice(&core, "I2", Some(("G1", "G4"))).defeated);
    // A refusal changes nothing, at any revision.
    assert!(matches!(
        core.set_defeated("G1", None, true, at + 1),
        EditResult::Refused { ref code } if code == "AF-EDIT-118"
    ));
    assert!(matches!(
        core.set_defeated("G2", None, false, at),
        EditResult::Refused { ref code } if code == "AF-EDIT-009"
    ));
    // G2 cleared, then marked again: two more steps.
    assert!(matches!(
        core.set_defeated("G2", None, false, at + 1),
        EditResult::Applied { revision, .. } if revision == at + 2
    ));
    let cleared = written(&mut core);
    assert!(!choice(&core, "G2", None).defeated);
    assert!(matches!(
        core.set_defeated("G2", None, true, at + 2),
        EditResult::Applied { revision, .. } if revision == at + 3
    ));
    assert!(choice(&core, "G2", None).defeated);
    // Each undo takes one back.
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert_eq!(written(&mut core), cleared);
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert_eq!(written(&mut core), before);
}

#[test]
fn a_move_says_which_relationship_keeps_a_description_and_refuses_a_declared_one() {
    // #937: G3 moved out of I1 leaves its description written for G2 and
    // G3, which the place offered says by the node I1 supports; G6 is not
    // moved out of I2, declared assumed, as a removal of it is refused.
    let mut core = core("en");
    core.open(&testdata("sacm/removal-described.sacm.xmi"));
    let targets = core.move_targets("G3").unwrap_or_else(|| panic!("open"));
    let to = |targets: &af_api::contract::MoveTargets, id: &str| {
        targets
            .nodes
            .iter()
            .find(|target| target.id == id)
            .cloned()
            .unwrap_or_else(|| panic!("{id}"))
    };
    let g4 = to(&targets, "G4");
    assert_eq!((g4.refusal, g4.described), (None, vec!["G1".to_owned()]));
    assert_eq!(
        (targets.canvas.as_deref(), targets.canvas_described.clone()),
        (None, vec!["G1".to_owned()])
    );
    let declared = core.move_targets("G6").unwrap_or_else(|| panic!("open"));
    let g1 = to(&declared, "G1");
    assert_eq!(
        (g1.refusal.as_deref(), g1.described),
        (Some("AF-EDIT-015"), Vec::new())
    );
}

#[test]
fn an_add_under_a_strategy_and_a_repair_say_which_relationship_keeps_a_description() {
    // #944: a Goal added under S1 is one more premise of I1, and the repair
    // of A1 takes it out of I2; each keeps its description, which the menu
    // and the repair offered say by the node each relationship is to.
    let mut core = core("en");
    core.open(&testdata("sacm/description-kept.sacm.xmi"));
    let menu = core
        .add_choices(Some("S1"))
        .unwrap_or_else(|| panic!("open"));
    let said: Vec<(ElementKind, Option<String>, Vec<String>)> = menu
        .choices
        .iter()
        .map(|choice| {
            (
                choice.kind,
                choice.refusal.clone(),
                choice.described.clone(),
            )
        })
        .collect();
    assert!(
        said.contains(&(ElementKind::Goal, None, vec!["G1".to_owned()])),
        "{said:?}"
    );
    // A context beside the Strategy joins no inference.
    assert!(
        menu.choices
            .iter()
            .filter(|choice| choice.kind != ElementKind::Goal)
            .all(|choice| choice.described.is_empty()),
        "{said:?}"
    );
    // Under a Goal, a new inference: nothing kept.
    let under_g4 = core
        .add_choices(Some("G4"))
        .unwrap_or_else(|| panic!("open"));
    assert!(
        under_g4
            .choices
            .iter()
            .all(|choice| choice.described.is_empty())
    );

    let problems = core.problems().unwrap_or_else(|| panic!("open"));
    let repairs: Vec<&ProblemRepair> = problems
        .problems
        .iter()
        .filter(|problem| problem.code == "AF-GSN-004")
        .flat_map(|problem| &problem.repairs)
        .collect();
    assert_eq!(
        repairs,
        [&ProblemRepair::MakeContext {
            element: "A1".to_owned(),
            relationship: "I2".to_owned(),
            described: vec!["G3".to_owned()],
        }]
    );
}

/// A case whose lines have a reasoning the diagram does not show there:
/// `inside`, beside the goals G1 and G2, the context C1 of G1 and what they
/// are joined by.
fn hidden_reasoning(inside: &str) -> Core {
    let named = |kind: &str, id: &str, rest: &str| {
        format!(
            r#"<argumentElement xmi:type="sacm:{kind}" xmi:id="{id}"{rest}><name content="{id}"/></argumentElement>"#
        )
    };
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case"><argumentPackage xmi:id="p"><name content="P"/>{}{}{}{}{inside}</argumentPackage></sacm:AssuranceCasePackage>"#,
        named("Claim", "G1", ""),
        named("Claim", "G2", ""),
        named("ArtifactReference", "C1", ""),
        named("AssertedInference", "I1", r#" source="G2" target="G1""#),
    );
    let mut core = core("en");
    let opened = core.open(text.as_bytes());
    assert!(
        matches!(opened, OpenResult::Opened { .. }),
        "setup: {opened:?}"
    );
    core
}

#[test]
fn a_refused_removal_names_the_reasoning_the_diagram_does_not_show_at_the_line() {
    use af_api::contract::{HeldLine, HiddenElement, LineHolding};
    let context = r#"<argumentElement xmi:type="sacm:AssertedContext" xmi:id="X1" source="C1" target="G1" reasoning="s1"/>"#;
    let named = |identifier: &str, kind| {
        Some(HeldLine {
            relationship: "X1".to_owned(),
            holding: LineHolding::Reasoning,
            from: "G1".to_owned(),
            to: vec!["C1".to_owned()],
            hidden: Some(HiddenElement {
                id: "s1".to_owned(),
                identifier: identifier.to_owned(),
                kind,
            }),
        })
    };
    // As the diagram names it where it draws it: by its identifier, or its
    // SACM id. Drawn nowhere, as in an interface, by its name before that.
    let tagged = r#"<name content="By severity"/><taggedValue xmi:id="t"><key><value content="assuranceForge.gsn.identifier"/></key><content><value content="S1"/></content></taggedValue>"#;
    let strategy = |inside: &str| {
        format!(
            r#"<argumentElement xmi:type="sacm:ArgumentReasoning" xmi:id="s1">{inside}</argumentElement>"#
        )
    };
    let undrawn = |inside: &str| {
        format!(
            r#"<argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="api">{}</argumentElement>"#,
            strategy(inside)
        )
    };
    for (strategy, identifier) in [
        (strategy(tagged), "S1"),
        (strategy(""), "s1"),
        (undrawn(tagged), "S1"),
        (undrawn(r#"<name content="By severity"/>"#), "By severity"),
        (undrawn(""), "s1"),
    ] {
        let core = hidden_reasoning(&format!("{strategy}{context}"));
        let expected = named(identifier, Some(NodeKind::Strategy));
        for id in ["C1", "G1"] {
            let removal = core.removal(id).unwrap_or_else(|| panic!("open"));
            assert_eq!(removal.refusal.as_deref(), Some("AF-EDIT-015"), "{id}");
            assert_eq!(removal.held, expected, "{id}");
        }
        let line = core
            .line_removal("X1", "G1", "C1")
            .unwrap_or_else(|| panic!("open"));
        assert_eq!(line.refusal.as_deref(), Some("AF-EDIT-015"));
        assert_eq!(line.held, expected);
    }

    // A challenge is named from what challenges to what it challenges, which
    // may be a line.
    let strategy = r#"<argumentElement xmi:type="sacm:ArgumentReasoning" xmi:id="s1"><name content="S1"/></argumentElement><argumentElement xmi:type="sacm:Claim" xmi:id="G3"><name content="G3"/></argumentElement>"#;
    for (target, challenged) in [("G2", "G2"), ("I1", "(G1 – G2)")] {
        let core = hidden_reasoning(&format!(
            r#"{strategy}<argumentElement xmi:type="sacm:AssertedInference" xmi:id="X1" source="G3" target="{target}" isCounter="true" reasoning="s1"/>"#
        ));
        let removal = core.removal("G3").unwrap_or_else(|| panic!("open"));
        assert_eq!(removal.refusal.as_deref(), Some("AF-EDIT-015"), "{target}");
        assert_eq!(
            removal.held,
            Some(HeldLine {
                relationship: "X1".to_owned(),
                holding: LineHolding::Reasoning,
                from: "G3".to_owned(),
                to: vec![challenged.to_owned()],
                hidden: Some(HiddenElement {
                    id: "s1".to_owned(),
                    identifier: "s1".to_owned(),
                    kind: Some(NodeKind::Strategy),
                }),
            }),
            "{target}"
        );
    }
}

#[test]
fn an_acps_argument_that_stays_names_the_reasoning_too() {
    use af_api::contract::{HeldLine, HiddenElement, LineHolding};
    let core = hidden_reasoning(
        r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="I2" source="C1" target="G2" metaClaim="A1"/></argumentPackage><argumentPackage xmi:id="m"><name content="M"/><argumentElement xmi:type="sacm:Claim" xmi:id="A1"><name content="A1"/></argumentElement><argumentElement xmi:type="sacm:ArtifactReference" xmi:id="C2"><name content="C2"/></argumentElement><argumentElement xmi:type="sacm:ArgumentReasoning" xmi:id="s1"><name content="S1"/></argumentElement><argumentElement xmi:type="sacm:AssertedContext" xmi:id="X1" source="C2" target="A1" reasoning="s1"/>"#,
    );
    let removal = core
        .acp_removal("I2", "A1")
        .unwrap_or_else(|| panic!("open"));
    assert_eq!(removal.refusal, None);
    let argument = removal.argument.unwrap_or_else(|| panic!("its argument"));
    assert_eq!(argument.refusal.as_deref(), Some("AF-EDIT-015"));
    assert_eq!(
        argument.held,
        Some(HeldLine {
            relationship: "X1".to_owned(),
            holding: LineHolding::Reasoning,
            from: "A1".to_owned(),
            to: vec!["C2".to_owned()],
            hidden: Some(HiddenElement {
                id: "s1".to_owned(),
                identifier: "s1".to_owned(),
                kind: Some(NodeKind::Strategy),
            }),
        })
    );
}

#[test]
fn a_refused_change_names_the_declared_line_and_its_properties_clear_it() {
    // #940: G6 is one premise of I2, which G4 is declared to assume. Its
    // removal and its move are refused for that line, which they name; the
    // line's properties show its declaration, which is cleared in one
    // undo step, and the removal is then made.
    use af_api::contract::{Declaration, HeldLine, LineHolding};
    let mut core = core("en");
    core.open(&testdata("sacm/removal-described.sacm.xmi"));
    let named = Some(HeldLine {
        relationship: "I2".to_owned(),
        holding: LineHolding::Assumed,
        from: "G4".to_owned(),
        to: vec!["G5".to_owned(), "G6".to_owned()],
        hidden: None,
    });
    let removal = core.removal("G6").unwrap_or_else(|| panic!("open"));
    assert_eq!(
        (removal.refusal.as_deref(), removal.held.clone()),
        (Some("AF-EDIT-015"), named.clone())
    );
    let moving = core.move_targets("G6").unwrap_or_else(|| panic!("open"));
    let g1 = moving
        .nodes
        .iter()
        .find(|target| target.id == "G1")
        .unwrap_or_else(|| panic!("G1"));
    assert_eq!(g1.held, named);
    assert_eq!(moving.canvas_held, named);
    // A place refused for anything else names no line.
    assert!(
        moving
            .nodes
            .iter()
            .filter(|target| target.refusal.as_deref() != Some("AF-EDIT-015"))
            .all(|target| target.held.is_none())
    );

    let line = core.relationship("I2").unwrap_or_else(|| panic!("I2"));
    assert_eq!(line.declaration, Some(Declaration::Assumed));
    assert_eq!(
        (line.replaced, line.clear_refusal, line.description_refusal),
        (None, None, None)
    );
    assert!(line.description_texts.values.is_empty());
    // I1 is described, and asserted.
    let described = core.relationship("I1").unwrap_or_else(|| panic!("I1"));
    assert_eq!(described.declaration, Some(Declaration::Asserted));
    assert_eq!(
        described
            .description_texts
            .values
            .iter()
            .map(|value| value.text.as_str())
            .collect::<Vec<_>>(),
        [
            "Hardware and software faults together are all the faults.",
            "ハードウェア故障とソフトウェア故障ですべての故障となる。"
        ]
    );

    let at = core.revision();
    assert!(matches!(
        core.clear_declaration("I2", at + 1),
        EditResult::Refused { ref code } if code == "AF-EDIT-009"
    ));
    assert!(matches!(
        core.clear_declaration("I2", at),
        EditResult::Applied { .. }
    ));
    let cleared = core.relationship("I2").unwrap_or_else(|| panic!("I2"));
    assert_eq!(cleared.declaration, Some(Declaration::Asserted));
    assert!(matches!(
        core.clear_declaration("I2", at + 1),
        EditResult::Unchanged
    ));
    let removal = core.removal("G6").unwrap_or_else(|| panic!("open"));
    assert_eq!((removal.refusal, removal.held), (None, None));
    // One undo step puts the declaration back.
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    let undone = core.relationship("I2").unwrap_or_else(|| panic!("I2"));
    assert_eq!(undone.declaration, Some(Declaration::Assumed));
}

#[test]
fn an_interface_names_its_module_and_what_it_publishes_and_the_case_its_modules() {
    // #1309: an argument interface's row shows its module, what it
    // publishes marked; #1304: the modules the whole case's architecture
    // view draws.
    let mut core = core("en");
    core.open(&testdata("sacm/modular-public.sacm.xmi"));
    let packages = core.packages();
    let listed = |id: &str| {
        packages
            .iter()
            .find(|package| package.id == id)
            .unwrap_or_else(|| panic!("{id} listed"))
    };
    let braking = listed("api_braking");
    assert_eq!(braking.implements.as_deref(), Some("pkg_braking"));
    assert_eq!(braking.publishes, ["BG1", "BA1"]);
    // An interface that publishes an away element of its own module.
    assert_eq!(listed("api_vehicle").publishes, ["away_through"]);
    // Nothing for any other package.
    assert_eq!(listed("pkg_braking").implements, None);
    assert!(listed("pkg_braking").publishes.is_empty());
    let modules: Vec<&str> = packages
        .iter()
        .filter(|package| package.case_module)
        .map(|package| package.id.as_str())
        .collect();
    assert_eq!(modules, ["pkg_vehicle", "pkg_braking", "pkg_steering"]);
    // A module held in a module of modules is drawn in that one's view.
    core.open(&testdata("sacm/nested-modules.sacm.xmi"));
    let nested = core.packages();
    // An interface of a module of modules with no argument opens nothing.
    assert!(
        nested
            .iter()
            .any(|package| package.id == "api_system" && package.implements.is_none())
    );
    assert!(
        nested
            .iter()
            .any(|package| package.id == "pkg_system" && package.case_module)
    );
    assert!(
        nested
            .iter()
            .any(|package| package.id == "pkg_vehicle" && !package.case_module)
    );
}

#[test]
fn an_outline_row_says_what_the_diagram_draws_of_it_and_how_it_hangs_under_its_parent() {
    // #1294: the Navigator is the diagram's text alternative, so its rows
    // carry the node's marks and the line that puts it under its parent.
    use af_api::contract::OutlineRelation::{Challenges, ChallengesLine, InContextOf, Supports};
    let rows = |name: &str| {
        let mut core = Core::without_fonts(Style::default(), "en");
        core.open(&testdata(&format!("sacm/{name}")));
        core.outline()
            .map(|outline| outline.rows)
            .unwrap_or_default()
    };
    let row = |rows: &[af_api::contract::OutlineRow], id: &str| {
        rows.iter()
            .find(|row| row.id == id && !row.reference)
            .cloned()
            .unwrap_or_else(|| panic!("{id}"))
    };
    let core = rows("sacm_example_core_argument.sacm.xmi");
    let relations: Vec<_> = core
        .iter()
        .map(|row| (row.id.as_str(), row.relation))
        .collect();
    assert_eq!(
        relations,
        [
            ("cl_top", None),
            ("ctx_1", Some(InContextOf)),
            ("ar_1", Some(Supports)),
            ("cl_sub_1", Some(Supports)),
            ("cl_assumption_1", Some(Supports)),
            ("ev_1", Some(Supports)),
            ("cl_sub_2", Some(Supports)),
            ("ev_2", Some(Supports)),
        ]
    );
    // A challenge of a node, and of the line to the row it is under.
    let challenges = rows("challenges.sacm.xmi");
    assert_eq!(row(&challenges, "ce_audit").relation, Some(Challenges));
    assert_eq!(row(&challenges, "cg_scope").relation, Some(ChallengesLine));
    // Public and away, with the module the compartment names.
    let modular = rows("modular-public.sacm.xmi");
    let through = row(&modular, "away_through");
    assert!(through.public);
    assert_eq!(through.away.as_deref(), Some("BrakingInterface"));
    assert_eq!(
        row(&modular, "away_published").away.as_deref(),
        Some("Braking")
    );
    let bg1 = row(&modular, "BG1");
    assert!(bg1.public && bg1.away.is_none());
    // To be supported by contract, which excludes undeveloped, and
    // uninstantiated with it.
    let contract = rows("modular-contract.sacm.xmi");
    let g2 = row(&contract, "G2");
    assert!(g2.supported_by_contract && !g2.undeveloped && !g2.uninstantiated);
    let g4 = row(&contract, "G4");
    assert!(g4.supported_by_contract && g4.uninstantiated);
    assert!(!row(&contract, "G3").supported_by_contract);
}

#[test]
fn an_outline_row_says_when_the_line_to_its_parent_is_defeated() {
    use af_api::contract::OutlineRelation::{Challenges, InContextOf, Supports};
    // #1294: the diagram's cross on the line that puts a row under its
    // parent (DF4), for the Navigator to say; the node's own defeat apart.
    let mut core = Core::without_fonts(Style::default(), "en");
    core.open(&testdata("sacm/defeat.sacm.xmi"));
    let rows = core
        .outline()
        .map(|outline| outline.rows)
        .unwrap_or_default();
    let defeated: Vec<_> = rows
        .iter()
        .filter(|row| row.line_defeated)
        .map(|row| (row.id.as_str(), row.relation, row.defeated))
        .collect();
    // A context line (X1), a challenge (CH4), a support line from AbsSafe
    // (E1) and an inference to a defeated goal (I2); AbsSafe itself, its
    // other challenge (CH3, of E1) and the lines from S1 are not.
    assert_eq!(
        defeated,
        [
            ("C1", Some(InContextOf), false),
            ("CG3", Some(Challenges), false),
            ("Sn1", Some(Supports), false),
            ("G4", Some(Supports), true),
        ]
    );
    assert!(
        !rows
            .iter()
            .any(|row| row.relation.is_none() && row.line_defeated)
    );
}

/// What a review can check is each element once: an away goal is reviewed
/// in its own module, and a reference stands for a module reviewed where it
/// is (#1490).
#[test]
fn an_away_goal_is_not_reviewable_in_the_outline() {
    let mut core = core("en");
    core.open(&testdata("sacm/assurance-forge-braking-example.sacm.xmi"));
    let outline = core.outline().unwrap_or_else(|| panic!("open"));
    let own: Vec<_> = outline.rows.iter().filter(|row| !row.reference).collect();
    assert_eq!(own.len(), 55);
    let not: Vec<_> = own
        .iter()
        .filter(|row| !row.reviewable)
        .map(|row| (row.identifier.as_str(), row.away.is_some()))
        .collect();
    assert_eq!(not.len(), 2, "{not:?}");
    assert!(not.iter().all(|(_, away)| *away), "{not:?}");
}

#[test]
fn the_overview_pictures_are_the_modules_with_their_identifiers_alone() {
    let mut core = core("en");
    core.open(&testdata("sacm/assurance-forge-braking-example.sacm.xmi"));
    let before = core.diagram();
    let layouts = core.layouts_run();
    let modules: Vec<String> = core
        .assurance_overview()
        .unwrap_or_else(|| panic!("open"))
        .modules
        .into_iter()
        .map(|module| module.id)
        .collect();
    let mut asked = modules.clone();
    asked.push("no-such-module".to_owned());
    let pictures = core
        .overview_pictures(&asked)
        .unwrap_or_else(|| panic!("open"));
    let shown: Vec<_> = pictures
        .iter()
        .map(|picture| (picture.id.clone(), picture.diagram.nodes.len()))
        .collect();
    let expected: Vec<_> = modules.into_iter().zip([29, 9, 17]).collect();
    assert_eq!(shown, expected);
    // CG1 is defeated, and G9 undeveloped: the picture says so, as it gives A1 and J1 their letters.
    let marked: Vec<_> = pictures[0]
        .diagram
        .nodes
        .iter()
        .filter(|node| !node.decorators.is_empty() && node.away.is_none())
        .map(|node| node.id.as_str())
        .collect();
    assert_eq!(marked, ["A1", "J1", "CG1", "G9"]);
    // The diagram shown, and what the engine keeps for it, are untouched.
    assert_eq!(core.layouts_run(), layouts);
    assert_eq!(core.diagram(), before);
}

#[test]
fn an_overview_picture_of_a_node_is_it_and_what_is_under_it() {
    let mut core = core("en");
    core.open(&testdata("sacm/assurance-forge-braking-example.sacm.xmi"));
    let nodes = |id: &str| {
        let mut pictures = core
            .overview_pictures(&[id.to_owned()])
            .unwrap_or_else(|| panic!("open"));
        let picture = pictures.pop().unwrap_or_else(|| panic!("no picture"));
        let mut ids: Vec<String> = picture
            .diagram
            .nodes
            .into_iter()
            .map(|node| node.id)
            .collect();
        ids.sort();
        ids
    };
    // The challenge of G6 and its answer are under it.
    assert_eq!(nodes("G6"), ["CG1", "CG2", "G6", "Sn4", "Sn5", "Sn6"]);
    assert_eq!(nodes("Sn7"), ["Sn7"]);
}

// W107 (#1361): the modules a node may be public in, its own and those
// around it, said by the core and set in one step.

#[test]
fn the_details_say_where_a_node_in_a_module_of_modules_is_public_and_one_undo_takes_it_back() {
    use af_api::contract::{EditResult, WriteResult};
    let mut core = core("en");
    core.open(&testdata("sacm/nested-modules.sacm.xmi"));
    let levels = |core: &Core, id: &str| -> Vec<(String, bool, Option<String>)> {
        let details = core.element(id).expect("drawn");
        details
            .public_in
            .into_iter()
            .map(|module| (module.identifier, module.public, module.refusal))
            .collect()
    };
    // Operations' away goal cites the promotion of BG1.
    let cited = Some("AF-EDIT-072".to_owned());
    assert_eq!(
        levels(&core, "BG1"),
        [
            ("Braking".to_owned(), true, cited.clone()),
            ("System".to_owned(), true, cited)
        ]
    );
    let citers = core.element("BG1").expect("BG1").public_in[1]
        .cited_by
        .clone();
    assert_eq!(citers.len(), 1);
    assert_eq!(citers[0].id, "OG2");
    // A module in no other says it as before.
    assert!(core.element("OG1").expect("OG1").public_in.is_empty());
    // BSn1 is public in neither: promoted, it is in both, by one step.
    let written = |core: &mut Core| match core.write() {
        WriteResult::Written { xmi, .. } => xmi,
        WriteResult::Refused { code } => panic!("not written: {code}"),
    };
    let before = written(&mut core);
    let revision = core.revision();
    assert!(matches!(
        core.set_public("BSn1", true, Some("pkg_system"), revision),
        EditResult::Applied { .. }
    ));
    assert_eq!(
        levels(&core, "BSn1"),
        [
            ("Braking".to_owned(), true, None),
            ("System".to_owned(), true, None)
        ]
    );
    assert!(matches!(
        core.set_public("BSn1", true, Some("pkg_vehicle"), core.revision()),
        EditResult::Refused { ref code } if code == "AF-EDIT-144"
    ));
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert_eq!(written(&mut core), before);
}

#[test]
fn issue_1586_a_module_s_symbol_marks_the_terms_its_description_uses() {
    let mut core = core("en");
    core.open(&testdata("sacm/assurance-forge-braking-example.sacm.xmi"));
    assert!(core.show_architecture(None));
    let marked = |core: &mut Core| -> Vec<(String, usize)> {
        let shown = core.diagram().unwrap_or_else(|| panic!("no diagram"));
        assert!(shown.architecture);
        shown
            .diagram
            .nodes
            .iter()
            .flat_map(|node| {
                // Each on a line of its symbol.
                for mark in &node.terms {
                    assert!(
                        node.text.iter().any(|line| line.baseline == mark.baseline
                            && mark.x >= line.x - 0.01
                            && mark.x + mark.width <= line.x + line.width + 0.01),
                        "{mark:?}"
                    );
                }
                node.terms
                    .iter()
                    .map(|mark| (mark.term.clone(), node.text.len()))
            })
            .collect()
    };
    // "Why the FMEA can be relied on.", in either language.
    let words = |marks: Vec<(String, usize)>| -> Vec<String> {
        marks.into_iter().map(|(term, _)| term).collect()
    };
    assert_eq!(words(marked(&mut core)), ["term_fmea"]);
    core.set_language("ja");
    assert_eq!(words(marked(&mut core)), ["term_fmea"]);
}

#[test]
fn issue_1586_a_term_is_added_with_its_definition_as_one_undo_step() {
    let mut core = core("en");
    core.open(&testdata("sacm/terms.sacm.xmi"));
    let found = |core: &Core| {
        core.glossary()
            .into_iter()
            .flat_map(|glossary| glossary.packages)
            .flat_map(|package| package.terms)
            .find(|term| term.value == "fault")
    };
    assert_eq!(
        core.add_term(Some("tp_core"), "Glossary", "fault", "x", "fr", &[]),
        EditResult::Refused {
            code: "AF-EDIT-127".to_owned()
        }
    );
    assert!(matches!(
        core.add_term(
            Some("tp_core"),
            "Glossary",
            "fault",
            "An abnormal condition.",
            "en",
            &[]
        ),
        EditResult::Applied { .. }
    ));
    let added = found(&core).unwrap_or_else(|| panic!("no term"));
    assert_eq!(added.definition.as_deref(), Some("An abnormal condition."));
    assert_eq!(added.name, None);
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert!(found(&core).is_none());
    assert!(matches!(core.redo(), EditResult::Applied { .. }));
    assert_eq!(
        found(&core).map(|term| term.definition),
        Some(added.definition)
    );
}

/// What uses a term is called what the glossary calls it, a name that is
/// another term's text among them (L8, #1772).
#[test]
fn issue_1772_a_use_of_a_term_is_named_as_the_glossary_names_it() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/sacm/terms.sacm.xmi"
    );
    let text = std::fs::read_to_string(path).unwrap_or_else(|error| panic!("setup: {error}"));
    let name = r#"<name content="Hazard" />"#;
    assert_eq!(text.matches(name).count(), 1, "setup: the term's name");
    let text = text.replace(
        name,
        r#"<name xmi:type="sacm:ExpressionLangString" expression="term_odd" />"#,
    );
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(matches!(
        core.open(text.as_bytes()),
        OpenResult::Opened { .. }
    ));
    let uses = core
        .glossary_uses("cat_risk")
        .unwrap_or_else(|| panic!("nothing open"));
    let labels: Vec<&str> = uses.uses.iter().map(|one| one.label.as_str()).collect();
    assert_eq!(labels, ["ODD", "危険源"]);
}
