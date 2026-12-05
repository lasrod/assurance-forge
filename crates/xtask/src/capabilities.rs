//! The capability file: what the Rust tool can do, by milestone, for the
//! website (issue #561).
//!
//! `docs/capabilities.toml` is the source. `docs/capabilities.json` is made
//! from it, and is what the website reads, at the latest release's tag and at
//! `main`. The check holds the rules of the C++ capability matrix: an
//! `available` row cites a test that exists, a `planned` row cites none, ids
//! are unique, and the JSON is the one the TOML makes. The file's shape is
//! described in `docs/reference/capabilities.md`.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

/// The source, from the root of the repository.
pub const SOURCE: &str = "docs/capabilities.toml";
/// The generated file the website reads, from the root of the repository.
pub const OUTPUT: &str = "docs/capabilities.json";
/// The version of the shape. A change the website must follow raises it.
pub const SCHEMA: u32 = 1;
/// The area codes of the ids, those of the C++ matrix.
pub const AREAS: &[&str] = &[
    "STD", "GSN", "PAT", "MOD", "ACP", "DIA", "METH", "ENG", "AI", "PLAT",
];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Source {
    schema: u32,
    #[serde(rename = "capability", default)]
    capabilities: Vec<Capability>,
}

/// One row of the file.
#[derive(Deserialize, Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Capability {
    pub id: String,
    pub title: String,
    pub description: String,
    pub status: Status,
    pub milestone: Milestone,
    #[serde(default)]
    pub tests: Vec<String>,
    #[serde(default)]
    pub docs: Vec<String>,
}

#[derive(Deserialize, Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "kebab-case")]
pub enum Status {
    Available,
    InProgress,
    Planned,
}

/// A milestone of the release plan, 1 to 5, or `"later"`. Read as written
/// and checked by [`check`], so a wrong value is named rather than refused by
/// the parser with no row to point at.
#[derive(Deserialize, Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(untagged)]
pub enum Milestone {
    Number(i64),
    Word(String),
}

#[derive(Serialize)]
struct Output<'a> {
    schema: u32,
    source: &'static str,
    capabilities: &'a [Capability],
}

/// Reads the source, checks it, and gives its rows, or every problem found.
/// `read` gives a file of the repository by its path from the root, or `None`
/// when there is none.
pub fn check(
    source: &str,
    read: &dyn Fn(&str) -> Option<String>,
) -> Result<Vec<Capability>, Vec<String>> {
    let parsed: Source = toml::from_str(source).map_err(|e| vec![format!("{SOURCE}: {e}")])?;
    let mut problems = Vec::new();
    if parsed.schema != SCHEMA {
        problems.push(format!(
            "{SOURCE}: schema is {}, and this check reads {SCHEMA}",
            parsed.schema
        ));
    }
    let mut ids = BTreeSet::new();
    for row in &parsed.capabilities {
        let id = &row.id;
        if !well_formed_id(id) {
            problems.push(format!(
                "{id}: an id is AF-<AREA>-<NNN>, with an area of {}",
                AREAS.join(", ")
            ));
        }
        if !ids.insert(id.as_str()) {
            problems.push(format!("{id}: the id is given to more than one row"));
        }
        if !one_line(&row.title) {
            problems.push(format!(
                "{id}: the title is one line, not empty, with no space at either end"
            ));
        }
        if !one_line(&row.description) || !row.description.ends_with('.') {
            problems.push(format!(
                "{id}: the description is one line, with no space at either end, ending with a full stop"
            ));
        }
        match &row.milestone {
            Milestone::Number(n) if (1..=5).contains(n) => {}
            Milestone::Word(w) if w == "later" => {}
            other => problems.push(format!(
                "{id}: the milestone is 1 to 5 or \"later\", not {other:?}"
            )),
        }
        match row.status {
            Status::Available if row.tests.is_empty() => {
                problems.push(format!("{id}: an available row cites at least one test"));
            }
            Status::Planned if !row.tests.is_empty() => {
                problems.push(format!(
                    "{id}: a planned row cites no test; one that has tests is available or in progress"
                ));
            }
            _ => {}
        }
        let mut cited = BTreeSet::new();
        for test in &row.tests {
            if !cited.insert(test.as_str()) {
                problems.push(format!("{id}: the test {test} is cited twice"));
            }
            if let Err(why) = test_exists(test, read) {
                problems.push(format!("{id}: {test}: {why}"));
            }
        }
        for doc in &row.docs {
            let path = doc.split('#').next().unwrap_or_default();
            if !safe_path(path) || read(path).is_none() {
                problems.push(format!("{id}: the page {doc} is not in the repository"));
            }
        }
    }
    if problems.is_empty() {
        Ok(parsed.capabilities)
    } else {
        Err(problems)
    }
}

/// The JSON the website reads, made from the checked rows.
pub fn render_json(rows: &[Capability]) -> String {
    let output = Output {
        schema: SCHEMA,
        source: SOURCE,
        capabilities: rows,
    };
    let mut json = serde_json::to_string_pretty(&output).expect("the rows serialise");
    json.push('\n');
    json
}

/// Text the website shows as it is: one line, not empty, nothing around it.
fn one_line(text: &str) -> bool {
    !text.is_empty() && text == text.trim() && !text.contains('\n')
}

/// `AF-<AREA>-<NNN>`: 001 to 099 the C++ matrix's, 101 and up new.
fn well_formed_id(id: &str) -> bool {
    let mut parts = id.split('-');
    let (Some("AF"), Some(area), Some(number), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return false;
    };
    AREAS.contains(&area)
        && number.len() == 3
        && number.bytes().all(|b| b.is_ascii_digit())
        && !matches!(number, "000" | "100")
}

/// A path from the root, with forward slashes, that stays in the repository.
fn safe_path(path: &str) -> bool {
    !path.is_empty()
        && !path.starts_with('/')
        && !path.contains('\\')
        && !path.contains(':')
        && path
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..")
}

/// Whether a citation, `<path>::<name>`, names a test there: a Rust `fn`
/// marked `#[test]` and not `#[ignore]`, or a TypeScript `test(` or `it(`
/// whose title is the name.
fn test_exists(citation: &str, read: &dyn Fn(&str) -> Option<String>) -> Result<(), String> {
    let Some((path, name)) = citation.split_once("::") else {
        return Err("a test is cited as <path>::<name>".into());
    };
    if !safe_path(path) {
        return Err("the path is from the root of the repository, with forward slashes".into());
    }
    let Some(text) = read(path) else {
        return Err("there is no such file".into());
    };
    let found = if path.ends_with(".rs") {
        rust_test(&text, name)
    } else if path.ends_with(".ts") || path.ends_with(".tsx") {
        script_test(&text, name)
    } else {
        return Err("a test is in a .rs, .ts or .tsx file".into());
    };
    if found {
        Ok(())
    } else {
        Err("there is no test of that name in the file".into())
    }
}

/// A `fn` of that name whose attributes hold `#[test]` (or a runner's
/// `#[…::test]`) and neither `#[ignore]` nor `#[cfg_attr(…, ignore)]`. An
/// attribute may run over several lines.
fn rust_test(text: &str, name: &str) -> bool {
    let mut test = false;
    let mut ignored = false;
    let mut attribute = String::new();
    for line in text.lines() {
        let line = line.trim();
        if !attribute.is_empty() || line.starts_with("#[") {
            attribute.push_str(line);
            attribute.push(' ');
            if attribute.matches('[').count() <= attribute.matches(']').count() {
                let inner = attribute.trim_start_matches("#[");
                let path = inner.split([']', '(', '=', ' ']).next().unwrap_or_default();
                test |= path == "test" || path.ends_with("::test");
                ignored |= path == "ignore" || (path == "cfg_attr" && inner.contains("ignore"));
                attribute.clear();
            }
            continue;
        }
        if line.is_empty() || line.starts_with("//") {
            continue;
        }
        if test && !ignored && fn_name(line) == Some(name) {
            return true;
        }
        test = false;
        ignored = false;
    }
    false
}

fn fn_name(line: &str) -> Option<&str> {
    let mut rest = line;
    for prefix in ["pub(crate) ", "pub ", "async "] {
        rest = rest.strip_prefix(prefix).unwrap_or(rest);
    }
    let rest = rest.strip_prefix("fn ")?;
    let end = rest
        .find(|c: char| !(c.is_alphanumeric() || c == '_'))
        .unwrap_or(rest.len());
    Some(&rest[..end])
}

/// A `test(` or `it(` whose first argument is a string of that title, not in
/// a comment. A call such as `test.skip(` or `regex.test(` is not one.
fn script_test(text: &str, title: &str) -> bool {
    let text = &without_comments(text);
    for call in ["test(", "it("] {
        for (at, _) in text.match_indices(call) {
            let before = text[..at].chars().next_back();
            if before.is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '.' || c == '$') {
                continue;
            }
            let rest = text[at + call.len()..].trim_start();
            if string_literal(rest).as_deref() == Some(title) {
                return true;
            }
        }
    }
    false
}

/// The text with its block comments, and its lines that are `//` comments,
/// taken out; each line is kept, so nothing is joined across one.
fn without_comments(text: &str) -> String {
    let mut out = String::new();
    let mut in_block = false;
    for line in text.lines() {
        let mut rest = line;
        let mut kept = String::new();
        loop {
            if in_block {
                let Some(end) = rest.find("*/") else { break };
                rest = &rest[end + 2..];
                in_block = false;
            } else if let Some(start) = rest.find("/*") {
                kept.push_str(&rest[..start]);
                rest = &rest[start + 2..];
                in_block = true;
            } else {
                kept.push_str(rest);
                break;
            }
        }
        if !kept.trim_start().starts_with("//") {
            out.push_str(&kept);
        }
        out.push('\n');
    }
    out
}

/// The value of the string literal `text` starts with, quoted by `'`, `"` or
/// a backtick; a template's `${…}` is kept as written.
fn string_literal(text: &str) -> Option<String> {
    let mut chars = text.chars();
    let quote = chars.next().filter(|c| matches!(c, '\'' | '"' | '`'))?;
    let mut value = String::new();
    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next()? {
                'n' => value.push('\n'),
                't' => value.push('\t'),
                other => value.push(other),
            },
            c if c == quote => return Some(value),
            c => value.push(c),
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    const RUST: &str = "\
#[test]
fn opens_a_file() {}

#[test]
#[ignore = \"slow\"]
fn ignored_one() {}

/// Not a test.
fn helper() {}

#[test]
/// Documented.
pub fn documented() {}

#[test]
#[cfg_attr(target_os = \"linux\", ignore)]
fn ignored_on_linux() {}

#[test]
#[should_panic(
    expected = \"x\"
)]
fn panics() {}
";

    const SPEC: &str = "\
test('a file opens', async () => {});
test(\"a Solution's ACP\", async () => {});
test.skip('skipped', async () => {});
  it('says \\'hello\\'', () => {});
const ok = /x/.test('not a test');
// test('commented out', async () => {});
/* test('in a block', async () => {});
   test('still in it', async () => {}); */ test('after a block', () => {});
";

    fn files() -> BTreeMap<&'static str, &'static str> {
        BTreeMap::from([
            ("crates/a/tests/open.rs", RUST),
            ("ui/e2e/open.spec.ts", SPEC),
            ("docs/page.md", "# Page\n"),
        ])
    }

    fn run(source: &str) -> Result<Vec<Capability>, Vec<String>> {
        let files = files();
        check(source, &|path| files.get(path).map(|s| s.to_string()))
    }

    fn row(id: &str, status: &str, milestone: &str, tests: &str) -> String {
        format!(
            "[[capability]]\nid = \"{id}\"\ntitle = \"Open\"\ndescription = \"Opens a file.\"\n\
             status = \"{status}\"\nmilestone = {milestone}\ntests = [{tests}]\n"
        )
    }

    fn file(rows: &[String]) -> String {
        format!("schema = 1\n\n{}", rows.join("\n"))
    }

    #[test]
    fn rust_tests_are_found_by_their_attribute() {
        assert!(rust_test(RUST, "opens_a_file"));
        assert!(rust_test(RUST, "documented"));
        assert!(!rust_test(RUST, "ignored_one"));
        assert!(!rust_test(RUST, "helper"));
        assert!(!rust_test(RUST, "opens_a"));
        assert!(!rust_test(RUST, "ignored_on_linux"));
        assert!(rust_test(RUST, "panics"));
    }

    #[test]
    fn script_tests_are_found_by_their_title() {
        assert!(script_test(SPEC, "a file opens"));
        assert!(script_test(SPEC, "a Solution's ACP"));
        assert!(script_test(SPEC, "says 'hello'"));
        assert!(!script_test(SPEC, "skipped"));
        assert!(!script_test(SPEC, "not a test"));
        assert!(!script_test(SPEC, "a file"));
        assert!(!script_test(SPEC, "commented out"));
        assert!(!script_test(SPEC, "in a block"));
        assert!(!script_test(SPEC, "still in it"));
        assert!(script_test(SPEC, "after a block"));
    }

    #[test]
    fn a_good_file_is_read_and_its_json_keeps_every_field() {
        let source = file(&[
            row(
                "AF-STD-002",
                "available",
                "1",
                "\"crates/a/tests/open.rs::opens_a_file\", \"ui/e2e/open.spec.ts::a file opens\"",
            ),
            row("AF-ENG-101", "planned", "\"later\"", "") + "docs = [\"docs/page.md#a-heading\"]\n",
            row("AF-PLAT-101", "in-progress", "5", ""),
        ]);
        let rows = run(&source).expect("the file is good");
        let json: serde_json::Value = serde_json::from_str(&render_json(&rows)).unwrap();
        assert_eq!(json["schema"], 1);
        assert_eq!(json["source"], SOURCE);
        let first = &json["capabilities"][0];
        assert_eq!(first["id"], "AF-STD-002");
        assert_eq!(first["status"], "available");
        assert_eq!(first["milestone"], 1);
        assert_eq!(first["tests"].as_array().unwrap().len(), 2);
        assert_eq!(first["docs"], serde_json::json!([]));
        assert_eq!(json["capabilities"][1]["milestone"], "later");
        assert_eq!(json["capabilities"][1]["docs"][0], "docs/page.md#a-heading");
        assert_eq!(json["capabilities"][2]["status"], "in-progress");
    }

    #[test]
    fn a_test_that_does_not_exist_is_named() {
        let source = file(&[row(
            "AF-STD-002",
            "available",
            "1",
            "\"crates/a/tests/open.rs::no_such_test\", \"crates/a/tests/gone.rs::opens_a_file\", \
             \"ui/e2e/open.spec.ts::skipped\", \"crates/a/tests/open.rs::ignored_one\", \"docs/page.md::x\", \
             \"open.rs\", \"../x.rs::y\"",
        )]);
        let problems = run(&source).unwrap_err();
        assert_eq!(problems.len(), 7, "{problems:#?}");
        assert!(
            problems[0].contains("no_such_test") && problems[0].contains("no test of that name")
        );
        assert!(problems[1].contains("no such file"));
    }

    #[test]
    fn each_rule_of_a_row_is_checked() {
        let cited = "\"crates/a/tests/open.rs::opens_a_file\"";
        let source = file(&[
            row("AF-STD-002", "available", "1", ""),
            row("AF-STD-002", "planned", "2", cited),
            row("AF-XYZ-001", "in-progress", "6", ""),
            row("AF-GSN-1", "planned", "\"soon\"", ""),
            row("AF-GSN-002", "available", "1", &format!("{cited}, {cited}")),
            row("AF-GSN-003", "planned", "1", "") + "docs = [\"docs/missing.md\"]\n",
            row("AF-GSN-100", "planned", "1", "").replace("\"Open\"", "\" Open\""),
        ]);
        let problems = run(&source).unwrap_err();
        let expect = [
            "AF-STD-002: an available row cites at least one test",
            "AF-STD-002: the id is given to more than one row",
            "AF-STD-002: a planned row cites no test",
            "AF-XYZ-001: an id is",
            "AF-XYZ-001: the milestone is 1 to 5",
            "AF-GSN-1: an id is",
            "AF-GSN-1: the milestone is 1 to 5",
            "AF-GSN-002: the test crates/a/tests/open.rs::opens_a_file is cited twice",
            "AF-GSN-003: the page docs/missing.md is not in the repository",
            "AF-GSN-100: an id is",
            "AF-GSN-100: the title is one line",
        ];
        assert_eq!(problems.len(), expect.len(), "{problems:#?}");
        for (problem, start) in problems.iter().zip(expect) {
            assert!(
                problem.starts_with(start),
                "{problem} does not start with {start}"
            );
        }
    }

    #[test]
    fn a_description_is_one_sentence_line_and_fields_are_known() {
        let source =
            file(&[row("AF-STD-002", "planned", "1", "")]).replace("Opens a file.", "Opens a file");
        assert!(run(&source).unwrap_err()[0].contains("full stop"));
        let source = file(&[row("AF-STD-002", "planned", "1", "") + "colour = \"red\"\n"]);
        assert!(run(&source).unwrap_err()[0].contains("unknown field"));
        let source = file(&[row("AF-STD-002", "supported", "1", "")]);
        assert!(run(&source).unwrap_err()[0].contains("unknown variant"));
    }

    /// The repository's own file: what CI's Capabilities job runs, here too
    /// so that `cargo test` finds a citation broken by a renamed test.
    #[test]
    fn the_repository_file_is_checked_and_its_json_current() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let read = |path: &str| std::fs::read_to_string(root.join(path)).ok();
        let source = read(SOURCE).expect("the capability file is in the repository");
        let rows =
            check(&source, &read).unwrap_or_else(|problems| panic!("{}", problems.join("\n")));
        let json = read(OUTPUT).unwrap_or_default().replace("\r\n", "\n");
        assert!(
            json == render_json(&rows),
            "{OUTPUT} is not what {SOURCE} makes: run `cargo xtask capabilities`"
        );
    }
}
