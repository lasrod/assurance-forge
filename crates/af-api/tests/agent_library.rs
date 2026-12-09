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

/// The key the core gives a pattern: `source/name@` and the first 12 hex
/// digits of the SHA-256 of its text.
fn key(source: &str, name: &str, text: &str) -> String {
    use sha2::{Digest as _, Sha256};
    let digest: String = Sha256::digest(text.as_bytes())
        .iter()
        .take(6)
        .map(|byte| format!("{byte:02x}"))
        .collect();
    format!("{source}/{name}@{digest}")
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

    let hazards_text = testdata("pattern-hazards.sacm.xmi");
    let use_text = testdata("pattern-use.sacm.xmi");
    core.set_pattern_library(vec![
        pattern("shipped", "argument-over-each-item.sacm", &shipped()),
        pattern("folder1", "hazards.sacm", &hazards_text),
        // The same name in another folder, with other texts: each its own
        // key, by its text.
        pattern("folder2", "hazards.sacm", &use_text),
        pattern("folder2", "hazards.sacm", &hazards_text),
        // The same text under the same name twice: one pattern.
        pattern("picked", "use.sacm", &use_text),
        pattern("picked", "use.sacm", &use_text),
        // A text that is no pattern is not listed.
        pattern("picked", "case.sacm", &testdata("prechecks.sacm.xmi")),
    ]);
    let patterns = listed(&mut core);
    let keys: Vec<(Option<String>, Option<&str>)> = patterns
        .library
        .iter()
        .map(|entry| (entry.library.clone(), entry.source.as_deref()))
        .collect();
    let hazards_key = key("folder1", "hazards.sacm", &hazards_text);
    assert_eq!(
        keys,
        [
            (
                Some(key("shipped", "argument-over-each-item.sacm", &shipped())),
                Some("shipped")
            ),
            (Some(hazards_key.clone()), Some("folder")),
            (
                Some(key("folder2", "hazards.sacm", &use_text)),
                Some("folder")
            ),
            (
                Some(key("folder2", "hazards.sacm", &hazards_text)),
                Some("folder")
            ),
            (Some(key("picked", "use.sacm", &use_text)), Some("picked")),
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
    let hazards = read(&mut core, &hazards_key).unwrap_or_else(|r| panic!("{r:?}"));
    assert_eq!(hazards.library.as_deref(), Some(hazards_key.as_str()));
    assert_eq!(hazards.text.as_deref(), Some(hazards_text.as_str()));
    assert_eq!(hazards.top, "G1");
    assert!(hazards.path.is_none() && hazards.copy.is_none());
    assert!(!hazards.balls.is_empty());

    // The first folder removed, the second is `folder1` now, with a file of
    // the same name and other text: the key kept from before is refused
    // with AF-MCP-025, never read as that other file.
    core.set_pattern_library(vec![
        pattern("shipped", "argument-over-each-item.sacm", &shipped()),
        pattern("folder1", "hazards.sacm", &use_text),
    ]);
    assert_eq!(listed(&mut core).library.len(), 2);
    let refusal = read(&mut core, &hazards_key).err();
    assert_eq!(
        refusal.map(|refusal| (refusal.code, refusal.arguments)),
        Some(("AF-MCP-025".to_owned(), vec![hazards_key.clone()]))
    );
    // The same file there again, its text unchanged: its key reads it.
    core.set_pattern_library(vec![pattern("folder1", "hazards.sacm", &hazards_text)]);
    assert_eq!(
        read(&mut core, &hazards_key)
            .ok()
            .and_then(|read| read.text),
        Some(hazards_text.clone())
    );
    core.set_pattern_library(vec![pattern(
        "shipped",
        "argument-over-each-item.sacm",
        &shipped(),
    )]);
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
        // The one that is kept: a colon is no folder.
        pattern("folder12", "use.sacm", &text),
        pattern("folder12", "ISO 26262: use.sacm", &text),
    ]);
    let keys: Vec<Option<String>> = listed(&mut core)
        .library
        .into_iter()
        .map(|entry| entry.library)
        .collect();
    assert_eq!(
        keys,
        [
            Some(key("folder12", "use.sacm", &text)),
            Some(key("folder12", "ISO 26262: use.sacm", &text))
        ]
    );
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

#[test]
fn a_pattern_read_by_key_says_what_it_was_read_of_and_survives_being_told_again() {
    let mut core = opened();
    let text = shipped();
    let told = || vec![pattern("shipped", "argument-over-each-item.sacm", &text)];
    core.set_pattern_library(told());
    let key = key("shipped", "argument-over-each-item.sacm", &text);
    // `of`, as a copy's read has it: the case and its state.
    let first = read(&mut core, &key).unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert!(first.of.is_some(), "{first:?}");
    // Told again unchanged, and beside another: the same answer.
    core.set_pattern_library(told());
    core.set_pattern_library(
        [
            told(),
            vec![pattern(
                "picked",
                "use.sacm",
                &testdata("pattern-use.sacm.xmi"),
            )],
        ]
        .concat(),
    );
    let again = read(&mut core, &key).unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(again, first);
    assert_eq!(listed(&mut core).library.len(), 2);
}

#[test]
fn the_cap_counts_characters_as_the_page_caps_bytes() {
    // A file just under 4 MiB whose bytes were not UTF-8 decodes with each
    // such byte as U+FFFD, three bytes: still listed, as the tab lists it.
    let text = shipped();
    let end = text.rfind('>').unwrap_or_default() + 1;
    let head = &text[..end];
    // The head, `<!--`, the padding and `-->`: the cap's characters exactly.
    let padding = "\u{FFFD}".repeat(4 * 1024 * 1024 - head.chars().count() - 7);
    let grown = format!("{head}<!--{padding}-->");
    assert!(grown.len() > 4 * 1024 * 1024 && grown.chars().count() == 4 * 1024 * 1024);
    let mut core = opened();
    core.set_pattern_library(vec![pattern("picked", "grown.sacm", &grown)]);
    assert_eq!(listed(&mut core).library.len(), 1);
    // One character more than the cap is not.
    let over = format!("{head}<!--{padding}x-->");
    assert_eq!(over.chars().count(), 4 * 1024 * 1024 + 1);
    core.set_pattern_library(vec![pattern("picked", "over.sacm", &over)]);
    assert!(listed(&mut core).library.is_empty());
}
