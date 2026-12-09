//! The library the page shows, read by an agent (pattern templates plan,
//! TP15; #900): the page tells the core each pattern's source, name and
//! text, never a path; `patterns` lists them by key and `pattern` reads one
//! with its text, which `usePattern` carries as a file's.

use af_agent::{Answer, PatternRequest, Request};
use af_api::contract::{LibraryPattern, OpenResult};
use af_api::{AgentContext, Core};
use af_layout::Style;

fn testdata(name: &str) -> String {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

fn shipped() -> String {
    let path = format!(
        "{}/../../ui/src/patterns/argument-over-each-item.sacm",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

fn context() -> AgentContext<'static> {
    AgentContext {
        answerer: "app-1",
        case: "prechecks.sacm.xmi",
        client: Some("Claude Code"),
        session: "s1",
        at: 1_764_000_000_000.0,
        mode: af_agent::modes::APPLICATION,
    }
}

fn opened() -> Core {
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(
            core.open(testdata("prechecks.sacm.xmi").as_bytes()),
            OpenResult::Opened { pattern: None, .. }
        ),
        "setup"
    );
    core
}

fn pattern(source: &str, name: &str, text: &str) -> LibraryPattern {
    LibraryPattern {
        source: source.to_owned(),
        name: name.to_owned(),
        text: text.to_owned(),
    }
}

fn listed(core: &mut Core) -> af_agent::Patterns {
    match core.answer(Request::Patterns, context()) {
        Ok(Answer::Patterns(patterns)) => patterns,
        other => panic!("patterns: {other:?}"),
    }
}

fn read(core: &mut Core, key: &str) -> Result<af_agent::PatternRead, af_agent::Refusal> {
    core.answer(
        Request::Pattern(PatternRequest {
            library: Some(key.to_owned()),
            ..PatternRequest::default()
        }),
        context(),
    )
    .map(|answer| match answer {
        Answer::Pattern(read) => *read,
        other => panic!("pattern: {other:?}"),
    })
}

#[test]
fn the_library_the_page_told_is_listed_by_key_and_read_with_its_text() {
    let mut core = opened();
    // Nothing told: no library, and the answer is as before.
    let before = listed(&mut core);
    assert!(before.library.is_empty());
    let json = serde_json::to_value(&before).unwrap_or_default();
    assert!(json.get("library").is_none(), "{json}");

    core.set_pattern_library(vec![
        pattern("shipped", "argument-over-each-item.sacm", &shipped()),
        pattern(
            "folder1",
            "hazards.sacm",
            &testdata("pattern-hazards.sacm.xmi"),
        ),
        // The same name in another folder, and again in the same one.
        pattern("folder2", "hazards.sacm", &testdata("pattern-use.sacm.xmi")),
        pattern(
            "folder2",
            "hazards.sacm",
            &testdata("pattern-hazards.sacm.xmi"),
        ),
        pattern("picked", "use.sacm", &testdata("pattern-use.sacm.xmi")),
        // A text that is no pattern is not listed.
        pattern("picked", "case.sacm", &testdata("prechecks.sacm.xmi")),
    ]);
    let patterns = listed(&mut core);
    let keys: Vec<(Option<&str>, Option<&str>)> = patterns
        .library
        .iter()
        .map(|entry| (entry.library.as_deref(), entry.source.as_deref()))
        .collect();
    assert_eq!(
        keys,
        [
            (
                Some("shipped/argument-over-each-item.sacm"),
                Some("shipped")
            ),
            (Some("folder1/hazards.sacm"), Some("folder")),
            (Some("folder2/hazards.sacm"), Some("folder")),
            (Some("folder2/hazards.sacm~2"), Some("folder")),
            (Some("picked/use.sacm"), Some("picked")),
        ]
    );
    let each = &patterns.library[0];
    assert_eq!(each.identifier.as_deref(), Some("argument-over-each-item"));
    assert_eq!(each.version.as_deref(), Some("1.0"));
    assert_eq!(each.name.as_deref(), Some("Argument over each item"));
    assert!(each.intent.is_some(), "{each:?}");
    assert!(each.path.is_none() && each.copy.is_none(), "{each:?}");
    assert_eq!(
        patterns.library[1].identifier.as_deref(),
        Some("software-hazard-contributions")
    );

    // Read by its key: what a use asks, and its text, which usePattern
    // carries as `pattern`.
    let hazards = read(&mut core, "folder1/hazards.sacm").unwrap_or_else(|r| panic!("{r:?}"));
    assert_eq!(hazards.library.as_deref(), Some("folder1/hazards.sacm"));
    assert_eq!(
        hazards.text.as_deref(),
        Some(testdata("pattern-hazards.sacm.xmi").as_str())
    );
    assert_eq!(hazards.top, "G1");
    assert!(hazards.path.is_none() && hazards.copy.is_none());
    assert!(!hazards.balls.is_empty());

    // Told again, the library is what was told last: a key gone is refused
    // with AF-MCP-025, naming it.
    core.set_pattern_library(vec![pattern(
        "shipped",
        "argument-over-each-item.sacm",
        &shipped(),
    )]);
    assert_eq!(listed(&mut core).library.len(), 1);
    let refusal = read(&mut core, "folder1/hazards.sacm").err();
    assert_eq!(
        refusal.map(|refusal| (refusal.code, refusal.arguments)),
        Some((
            "AF-MCP-025".to_owned(),
            vec!["folder1/hazards.sacm".to_owned()]
        ))
    );
    // Kept from one file to the next.
    assert!(matches!(
        core.open(testdata("prechecks.sacm.xmi").as_bytes()),
        OpenResult::Opened { .. }
    ));
    assert_eq!(listed(&mut core).library.len(), 1);
}

#[test]
fn a_place_on_disk_is_never_a_key() {
    let mut core = opened();
    let text = testdata("pattern-use.sacm.xmi");
    core.set_pattern_library(vec![
        // A source the page does not name, or a name with a folder in it.
        pattern("C:\\patterns", "use.sacm", &text),
        pattern("/home/user/patterns", "use.sacm", &text),
        pattern("folder", "use.sacm", &text),
        pattern("folder01", "use.sacm", &text),
        pattern("folder1", "../use.sacm", &text),
        pattern("folder1", "sub/use.sacm", &text),
        pattern("folder1", "C:\\use.sacm", &text),
        pattern("picked", "..", &text),
        pattern("picked", "", &text),
        // The one that is kept.
        pattern("folder12", "use.sacm", &text),
    ]);
    let keys: Vec<Option<String>> = listed(&mut core)
        .library
        .into_iter()
        .map(|entry| entry.library)
        .collect();
    assert_eq!(keys, [Some("folder12/use.sacm".to_owned())]);
}

#[test]
fn a_pattern_is_named_once_and_never_by_a_path_and_a_key() {
    let mut core = opened();
    core.set_pattern_library(vec![pattern(
        "picked",
        "use.sacm",
        &testdata("pattern-use.sacm.xmi"),
    )]);
    let ask = |core: &mut Core, asked: PatternRequest| {
        core.answer(Request::Pattern(asked), context())
            .err()
            .map(|refusal| (refusal.code, refusal.arguments))
    };
    // With a copy too: which is meant is not said.
    assert_eq!(
        ask(
            &mut core,
            PatternRequest {
                copy: Some("pattern_use".to_owned()),
                library: Some("picked/use.sacm".to_owned()),
                ..PatternRequest::default()
            }
        ),
        Some(("AF-MCP-011".to_owned(), vec!["library".to_owned()]))
    );
    // A path is af-mcp's: the application is allowed no folder.
    assert_eq!(
        ask(
            &mut core,
            PatternRequest {
                path: Some("use.sacm".to_owned()),
                library: Some("picked/use.sacm".to_owned()),
                ..PatternRequest::default()
            }
        )
        .map(|(code, _)| code),
        Some("AF-MCP-002".to_owned())
    );
    // On a file, with nothing told, there is no library.
    let mut on_file = opened();
    assert_eq!(
        ask(
            &mut on_file,
            PatternRequest {
                library: Some("picked/use.sacm".to_owned()),
                ..PatternRequest::default()
            }
        ),
        Some(("AF-MCP-025".to_owned(), vec!["picked/use.sacm".to_owned()]))
    );
}
