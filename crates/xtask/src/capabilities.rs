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
/// marked `#[test]` and not ignored, or a TypeScript or JavaScript module's
/// `test(` or `it(` whose title is the name.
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
        rust_test(&text, name)?
    } else if path.ends_with(".ts") || path.ends_with(".tsx") || path.ends_with(".mjs") {
        script_test(&text, name)
    } else {
        return Err("a test is in a .rs, .ts, .tsx or .mjs file".into());
    };
    if found {
        Ok(())
    } else {
        Err("there is no test of that name in the file".into())
    }
}

/// Whether the file, parsed as Rust, holds a `fn` of that name, at its top
/// or in a module within it, marked `#[test]` (or a runner's `#[…::test]`)
/// and neither `#[ignore]` nor `#[cfg_attr(…, ignore)]`. A `fn` in a string or
/// a comment is no item, so it is not one.
fn rust_test(text: &str, name: &str) -> Result<bool, String> {
    let file =
        syn::parse_file(text).map_err(|e| format!("the file does not parse as Rust: {e}"))?;
    Ok(items_hold_test(&file.items, name))
}

fn items_hold_test(items: &[syn::Item], name: &str) -> bool {
    items.iter().any(|item| match item {
        syn::Item::Fn(f) => f.sig.ident == name && is_test(&f.attrs),
        syn::Item::Mod(m) => m
            .content
            .as_ref()
            .is_some_and(|(_, items)| items_hold_test(items, name)),
        _ => false,
    })
}

fn is_test(attrs: &[syn::Attribute]) -> bool {
    let test = attrs.iter().any(|a| {
        a.path()
            .segments
            .last()
            .is_some_and(|segment| segment.ident == "test")
    });
    let ignored = attrs.iter().any(|a| {
        a.path().is_ident("ignore") || (a.path().is_ident("cfg_attr") && cfg_attr_ignores(a))
    });
    test && !ignored
}

/// `#[cfg_attr(<predicate>, …, ignore, …)]`: an `ignore` among the
/// attributes it gives, not in its predicate.
fn cfg_attr_ignores(attr: &syn::Attribute) -> bool {
    use syn::punctuated::Punctuated;
    attr.parse_args_with(Punctuated::<syn::Meta, syn::Token![,]>::parse_terminated)
        .is_ok_and(|metas| {
            metas
                .iter()
                .skip(1)
                .any(|meta| meta.path().is_ident("ignore"))
        })
}

/// A token of TypeScript, as far as finding a test needs: comments are
/// dropped, and a string's or a template's text is one token.
#[derive(Debug, PartialEq)]
enum Token {
    Word(String),
    Text(String),
    Punct(char),
}

/// Whether a `test(` or `it(` call in the code, not one such as `test.skip(`
/// or `regex.test(`, has the title as its first argument, a string literal or
/// a template as written.
fn script_test(text: &str, title: &str) -> bool {
    let tokens = script_tokens(text);
    tokens.windows(3).enumerate().any(|(at, three)| {
        let [Token::Word(call), Token::Punct('('), Token::Text(found)] = three else {
            return false;
        };
        let after_dot = at > 0 && tokens[at - 1] == Token::Punct('.');
        (call == "test" || call == "it") && !after_dot && found == title
    })
}

/// Splits TypeScript into words, literal texts and punctuation, skipping
/// comments and reading through strings, templates and regular expressions
/// so that what they hold is never read as code.
fn script_tokens(text: &str) -> Vec<Token> {
    let chars: Vec<char> = text.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        if c.is_whitespace() {
            i += 1;
        } else if c == '/' && next == Some('/') {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
        } else if c == '/' && next == Some('*') {
            i += 2;
            while i < chars.len() && !(chars[i] == '*' && chars.get(i + 1) == Some(&'/')) {
                i += 1;
            }
            i += 2;
        } else if c == '\'' || c == '"' {
            let (value, end) = quoted(&chars, i + 1, c);
            tokens.push(Token::Text(value));
            i = end;
        } else if c == '`' {
            let (value, end) = template(&chars, i + 1);
            tokens.push(Token::Text(value));
            i = end;
        } else if c == '/' && regex_may_start(tokens.last()) {
            i = regex_end(&chars, i + 1);
        } else if c.is_alphanumeric() || c == '_' || c == '$' {
            let start = i;
            while i < chars.len()
                && (chars[i].is_alphanumeric() || chars[i] == '_' || chars[i] == '$')
            {
                i += 1;
            }
            tokens.push(Token::Word(chars[start..i].iter().collect()));
        } else {
            tokens.push(Token::Punct(c));
            i += 1;
        }
    }
    tokens
}

/// The value of a string quoted by `quote`, from just after it, and where it
/// ends.
fn quoted(chars: &[char], mut i: usize, quote: char) -> (String, usize) {
    let mut value = String::new();
    while i < chars.len() {
        match chars[i] {
            '\\' => {
                match chars.get(i + 1) {
                    Some('n') => value.push('\n'),
                    Some('t') => value.push('\t'),
                    Some(&other) => value.push(other),
                    None => {}
                }
                i += 2;
            }
            c if c == quote || c == '\n' => return (value, i + 1),
            c => {
                value.push(c);
                i += 1;
            }
        }
    }
    (value, i)
}

/// A template's text as written, its `${…}` included, from just after its
/// backtick, and where it ends. A substitution is read through as code, so a
/// backtick or a brace in a string within it does not end it.
fn template(chars: &[char], mut i: usize) -> (String, usize) {
    let start = i;
    while i < chars.len() {
        match chars[i] {
            '\\' => i += 2,
            '`' => return (chars[start..i].iter().collect(), i + 1),
            '$' if chars.get(i + 1) == Some(&'{') => i = substitution_end(chars, i + 2),
            _ => i += 1,
        }
    }
    (chars[start..i.min(chars.len())].iter().collect(), i)
}

/// Where the code of a `${…}` ends, from just after its brace.
fn substitution_end(chars: &[char], mut i: usize) -> usize {
    let mut depth = 1;
    while i < chars.len() {
        match chars[i] {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return i + 1;
                }
            }
            '\'' | '"' => {
                i = quoted(chars, i + 1, chars[i]).1;
                continue;
            }
            '`' => {
                i = template(chars, i + 1).1;
                continue;
            }
            _ => {}
        }
        i += 1;
    }
    i
}

/// Whether a `/` after this token starts a regular expression rather than
/// dividing: after an operator or an opening bracket, or at the start.
fn regex_may_start(last: Option<&Token>) -> bool {
    match last {
        None => true,
        Some(Token::Punct(c)) => !matches!(c, ')' | ']' | '}'),
        Some(Token::Word(word)) => {
            matches!(word.as_str(), "return" | "typeof" | "case" | "in" | "of")
        }
        Some(Token::Text(_)) => false,
    }
}

/// Where a regular expression ends, from just after its first `/`, a `/` in
/// a character class not ending it.
fn regex_end(chars: &[char], mut i: usize) -> usize {
    let mut in_class = false;
    while i < chars.len() {
        match chars[i] {
            '\\' => i += 1,
            '[' => in_class = true,
            ']' => in_class = false,
            '/' if !in_class => return i + 1,
            '\n' => return i,
            _ => {}
        }
        i += 1;
    }
    i
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    const RUST: &str = r#"
#[test]
fn opens_a_file() {}

#[test]
#[ignore = "slow"]
fn ignored_one() {}

/// Not a test.
fn helper() {}

#[test]
/// Documented.
pub fn documented() {}

#[test]
#[cfg_attr(target_os = "linux", ignore)]
fn ignored_on_linux() {}

#[test]
#[cfg_attr(feature = "ignore", should_panic)]
fn ignore_only_in_the_predicate() {}

#[test]
#[should_panic(
    expected = "x"
)]
fn panics() {}

mod inner {
    #[tokio::test]
    async fn in_a_module() {}
}

const FIXTURE: &str = "
#[test]
fn only_in_a_string() {}
";

/*
#[test]
fn only_in_a_block_comment() {}
*/
"#;

    const SPEC: &str = r#"
test('a file opens', async () => {});
test("a Solution's ACP", async () => {});
test.skip('skipped', async () => {});
  it('says \'hello\'', () => {});
const ok = /x/.test('not a test');
// test('commented out', async () => {});
/* test('in a block', async () => {});
   test('still in it', async () => {}); */ test('after a block', () => {});
const done = 1; // test('after code on the line', () => {});
const text = `test('in a template', () => {})`;
const built = `${name} test('in a substitution', () => {}) ${`test('nested')`}`;
test('a /* literal title', () => {});
test('a // literal title', () => {});
const slash = /['"`]/; test('after a regular expression', () => {});
test(`a ${theme} template title`, () => {});
"#;

    fn files() -> BTreeMap<&'static str, &'static str> {
        BTreeMap::from([
            ("crates/a/tests/open.rs", RUST),
            ("ui/e2e/open.spec.ts", SPEC),
            ("ui/website/open.test.mjs", SPEC),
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
        let found = |name: &str| rust_test(RUST, name).unwrap();
        assert!(found("opens_a_file"));
        assert!(found("documented"));
        assert!(found("panics"));
        assert!(found("in_a_module"));
        assert!(found("ignore_only_in_the_predicate"));
        assert!(!found("ignored_one"));
        assert!(!found("ignored_on_linux"));
        assert!(!found("helper"));
        assert!(!found("opens_a"));
        assert!(!found("only_in_a_string"));
        assert!(!found("only_in_a_block_comment"));
        assert!(rust_test("fn broken(", "broken").is_err());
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
        assert!(!script_test(SPEC, "after code on the line"));
        assert!(!script_test(SPEC, "in a template"));
        assert!(!script_test(SPEC, "in a substitution"));
        assert!(!script_test(SPEC, "nested"));
        assert!(script_test(SPEC, "a /* literal title"));
        assert!(script_test(SPEC, "a // literal title"));
        assert!(script_test(SPEC, "after a regular expression"));
        assert!(script_test(SPEC, "a ${theme} template title"));
    }

    #[test]
    fn a_good_file_is_read_and_its_json_keeps_every_field() {
        let source = file(&[
            row(
                "AF-STD-002",
                "available",
                "1",
                "\"crates/a/tests/open.rs::opens_a_file\", \"ui/e2e/open.spec.ts::a file opens\", \
                 \"ui/website/open.test.mjs::a file opens\"",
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
        assert_eq!(first["tests"].as_array().unwrap().len(), 3);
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
