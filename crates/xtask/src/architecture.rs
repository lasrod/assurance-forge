//! `cargo xtask architecture` checks the crates against the boundaries that
//! `docs/architecture/boundaries.toml` records (#1493):
//!
//! - every crate is listed, in one layer: pure, shell or tool;
//! - a crate uses the crates of the workspace its row names, no more and no
//!   fewer, so the file is the graph and not a wish; its tests' further uses
//!   are named apart;
//! - a pure crate uses only pure crates, and outside the workspace only what
//!   its row names; nothing of the application uses a tool;
//! - a pure crate's code names nothing of `std` that reaches the outside
//!   world (`forbidden`), and prints nothing;
//! - what the browser runs uses every pure crate, so that its WebAssembly
//!   build is theirs too;
//! - every crate takes the workspace's lints, which forbid `unsafe`.
//!
//! The sources are read as tokens, through the modules `lib.rs` declares, so
//! a comment, a string or a test (`#[cfg(test)]`) is not code. A scan finds
//! what a source names. It cannot tell what a dependency does, so it does
//! not show that a pure crate does no I/O: that no such crate can is held by
//! the WebAssembly build, and what a new dependency brings by review of its
//! row.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use serde::Deserialize;

/// The rules, relative to the repository's root.
pub const RULES: &str = "docs/architecture/boundaries.toml";

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Rules {
    pure: Pure,
    #[serde(rename = "crate")]
    crates: BTreeMap<String, Row>,
    #[serde(default)]
    exception: Vec<Exception>,
}

/// What no pure crate names in its code.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Pure {
    forbidden: Vec<String>,
    macros: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    layer: Layer,
    uses: BTreeSet<String>,
    /// What its tests, examples and benches use beside `uses`.
    #[serde(default)]
    tests_use: BTreeSet<String>,
    /// What a pure crate uses from outside the workspace.
    external: Option<BTreeSet<String>>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Layer {
    Pure,
    Shell,
    Tool,
}

/// One forbidden thing one file may name, and why.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Exception {
    file: String,
    names: String,
    why: String,
}

/// What a crate's manifest says of what it uses.
#[derive(Default)]
struct Manifest {
    workspace: BTreeSet<String>,
    workspace_tests: BTreeSet<String>,
    external: BTreeSet<String>,
    external_tests: BTreeSet<String>,
    lints: bool,
}

/// Checks the repository at `root`: how many crates were checked, or each
/// problem found, naming the file, what is wrong and what to do.
pub fn check(root: &Path) -> Result<usize, Vec<String>> {
    let read = |path: &str| {
        std::fs::read_to_string(root.join(path))
            .map_err(|error| vec![format!("{path}: cannot be read: {error}")])
    };
    let rules: Rules =
        toml::from_str(&read(RULES)?).map_err(|error| vec![format!("{RULES}: {error}")])?;
    let workspace: toml::Table = toml::from_str(&read("Cargo.toml")?)
        .map_err(|error| vec![format!("Cargo.toml: {error}")])?;

    let mut manifests = BTreeMap::new();
    for member in members(&workspace) {
        let path = format!("{member}/Cargo.toml");
        let table: toml::Table =
            toml::from_str(&read(&path)?).map_err(|error| vec![format!("{path}: {error}")])?;
        let name = member.rsplit('/').next().unwrap_or(&member).to_owned();
        manifests.insert(name, manifest(&table));
    }
    // One inherited from the workspace (`{ workspace = true }`) names no path.
    let names: BTreeSet<String> = manifests.keys().cloned().collect();
    for manifest in manifests.values_mut() {
        manifest.workspace.extend(&manifest.external & &names);
        manifest.external = &manifest.external - &names;
        manifest
            .workspace_tests
            .extend(&manifest.external_tests & &names);
        manifest.workspace_tests = &manifest.workspace_tests - &manifest.workspace;
    }

    let mut problems = graph(&rules, &manifests);
    problems.extend(wasm_reaches(&rules));
    let mut used = BTreeSet::new();
    for (name, row) in &rules.crates {
        if row.layer == Layer::Pure && manifests.contains_key(name) {
            problems.extend(sources(root, name, &rules, &mut used));
        }
    }
    for (index, exception) in rules.exception.iter().enumerate() {
        if exception.why.trim().is_empty() {
            problems.push(format!(
                "{RULES}: the exception for {} says no why",
                exception.file
            ));
        }
        if !used.contains(&index) {
            problems.push(format!(
                "{RULES}: {} no longer names {}: remove its exception",
                exception.file, exception.names
            ));
        }
    }
    if problems.is_empty() {
        Ok(manifests.len())
    } else {
        Err(problems)
    }
}

fn members(workspace: &toml::Table) -> Vec<String> {
    let members = workspace
        .get("workspace")
        .and_then(|workspace| workspace.get("members"))
        .and_then(toml::Value::as_array);
    members
        .into_iter()
        .flatten()
        .filter_map(|member| member.as_str().map(str::to_owned))
        .collect()
}

fn manifest(table: &toml::Table) -> Manifest {
    let mut found = Manifest {
        lints: table
            .get("lints")
            .and_then(|lints| lints.get("workspace"))
            .and_then(toml::Value::as_bool)
            == Some(true),
        ..Manifest::default()
    };
    let own = table
        .get("package")
        .and_then(|package| package.get("name"))
        .and_then(toml::Value::as_str)
        .unwrap_or_default();
    // Those of one platform (`[target.'cfg(…)'.dependencies]`) count too.
    let targets = table.get("target").and_then(toml::Value::as_table);
    let tables = std::iter::once(table).chain(
        targets
            .into_iter()
            .flat_map(toml::Table::values)
            .filter_map(toml::Value::as_table),
    );
    for table in tables {
        for (key, tests) in [
            ("dependencies", false),
            ("build-dependencies", false),
            ("dev-dependencies", true),
        ] {
            let Some(dependencies) = table.get(key).and_then(toml::Value::as_table) else {
                continue;
            };
            for (name, dependency) in dependencies {
                // A renamed dependency is what `package` names.
                let name = dependency
                    .get("package")
                    .and_then(toml::Value::as_str)
                    .unwrap_or(name);
                // A crate that uses itself does so for a feature in its tests.
                if name == own {
                    continue;
                }
                let into = match (dependency.get("path").is_some(), tests) {
                    (true, false) => &mut found.workspace,
                    (true, true) => &mut found.workspace_tests,
                    (false, false) => &mut found.external,
                    (false, true) => &mut found.external_tests,
                };
                into.insert(name.to_owned());
            }
        }
    }
    found
}

/// The crates' manifests against their rows.
fn graph(rules: &Rules, manifests: &BTreeMap<String, Manifest>) -> Vec<String> {
    let mut problems = Vec::new();
    for name in manifests.keys() {
        if !rules.crates.contains_key(name) {
            problems.push(format!(
                "crates/{name}: has no row in {RULES}: add [crate.{name}] with its layer and what it uses"
            ));
        }
    }
    for (name, row) in &rules.crates {
        let Some(manifest) = manifests.get(name) else {
            problems.push(format!(
                "{RULES}: {name} is not a crate of the workspace: remove its row"
            ));
            continue;
        };
        let file = format!("crates/{name}/Cargo.toml");
        if !manifest.lints {
            problems.push(format!(
                "{file}: takes no workspace lints, which forbid unsafe: add `workspace = true` under [lints]"
            ));
        }
        let mut same = |what: &str, has: &BTreeSet<String>, may: &BTreeSet<String>| {
            for used in has - may {
                problems.push(format!(
                    "{file}: uses {used}, which {RULES} does not allow {name} ({what}): \
                     remove the dependency, or have the new direction reviewed there"
                ));
            }
            for allowed in may - has {
                problems.push(format!(
                    "{RULES}: allows {name} to use {allowed} ({what}), which it does not: remove it"
                ));
            }
        };
        same("uses", &manifest.workspace, &row.uses);
        same("tests_use", &manifest.workspace_tests, &row.tests_use);
        match (&row.external, row.layer) {
            (Some(external), Layer::Pure) => same("external", &manifest.external, external),
            (None, Layer::Pure) => problems.push(format!(
                "{RULES}: {name} is pure and names no `external`: list what it uses from outside the workspace"
            )),
            (Some(_), _) => problems.push(format!(
                "{RULES}: {name} is not pure: `external` is checked for pure crates only, so remove it"
            )),
            (None, _) => {}
        }
        for used in &row.uses {
            match (row.layer, rules.crates.get(used).map(|row| row.layer)) {
                (Layer::Pure, Some(Layer::Shell | Layer::Tool)) => problems.push(format!(
                    "{RULES}: {name} is pure and uses {used}, which is not: what it needs of the \
                     outside world comes in through a trait a shell implements"
                )),
                (Layer::Shell, Some(Layer::Tool)) => problems.push(format!(
                    "{RULES}: {name} is part of the application and uses {used}, a tool of the repository"
                )),
                _ => {}
            }
        }
    }
    problems
}

/// What the browser runs, as WebAssembly: built for it, they build every
/// pure crate for it too.
pub const BROWSER: [&str; 2] = ["af-wasm", "af-export-wasm"];

/// Every pure crate is used by what the browser runs, by itself or through
/// another, so that its build for the browser is that crate's too.
fn wasm_reaches(rules: &Rules) -> Vec<String> {
    let mut open = BROWSER.to_vec();
    let mut reached = BTreeSet::new();
    while let Some(name) = open.pop() {
        if let Some(row) = rules.crates.get(name)
            && reached.insert(name)
        {
            open.extend(row.uses.iter().map(String::as_str));
        }
    }
    rules
        .crates
        .iter()
        .filter(|(name, row)| row.layer == Layer::Pure && !reached.contains(name.as_str()))
        .map(|(name, _)| {
            format!(
                "{RULES}: {name} is pure, and neither {} uses it, so nothing builds it for the browser",
                BROWSER.join(" nor ")
            )
        })
        .collect()
}

/// The crates and what uses what, tests included, as the rules record it.
pub struct Crates(BTreeMap<String, BTreeSet<String>>);

impl Crates {
    pub fn read(root: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(root.join(RULES))
            .map_err(|error| format!("{RULES}: {error}"))?;
        let rules: Rules = toml::from_str(&text).map_err(|error| format!("{RULES}: {error}"))?;
        let uses = |row: Row| &row.uses | &row.tests_use;
        Ok(Self(
            rules
                .crates
                .into_iter()
                .map(|(name, row)| (name, uses(row)))
                .collect(),
        ))
    }

    pub fn has(&self, name: &str) -> bool {
        self.0.contains_key(name)
    }

    /// `names`, and every crate that uses one of them, through others too.
    pub fn with_users(&self, names: &BTreeSet<String>) -> BTreeSet<String> {
        let mut all = names.clone();
        loop {
            let more: Vec<String> = self
                .0
                .iter()
                .filter(|(name, uses)| !all.contains(*name) && !uses.is_disjoint(&all))
                .map(|(name, _)| name.clone())
                .collect();
            if more.is_empty() {
                return all;
            }
            all.extend(more);
        }
    }
}

/// What a pure crate's code names that it may not. `used` gains each
/// exception that applied.
fn sources(root: &Path, name: &str, rules: &Rules, used: &mut BTreeSet<usize>) -> Vec<String> {
    let mut problems = Vec::new();
    let folder = root.join("crates").join(name).join("src");
    let mut open = vec![(folder.join("lib.rs"), folder)];
    while let Some((file, folder)) = open.pop() {
        let shown = file
            .strip_prefix(root)
            .unwrap_or(&file)
            .to_string_lossy()
            .replace('\\', "/");
        let text = match std::fs::read_to_string(&file) {
            Ok(text) => text,
            Err(error) => {
                problems.push(format!("{shown}: cannot be read: {error}"));
                continue;
            }
        };
        let code = match read_code(&text) {
            Ok(code) => code,
            Err(error) => {
                problems.push(format!("{shown}: {error}"));
                continue;
            }
        };
        for (line, what) in outside(&code, &rules.pure) {
            let excepted = rules
                .exception
                .iter()
                .position(|exception| exception.file == shown && exception.names == what);
            if let Some(index) = excepted {
                used.insert(index);
                continue;
            }
            problems.push(format!(
                "{shown}:{line}: names {what}, and {name} is pure: take it through a trait a shell \
                 implements, or record an exception with its why in {RULES}"
            ));
        }
        for module in &code.modules {
            let within = module
                .within
                .iter()
                .fold(folder.clone(), |folder, name| folder.join(name));
            let (file, below) = match &module.path {
                // From the folder the file is in, as rustc reads it.
                Some(path) => {
                    let file = file.parent().unwrap_or(root).join(path);
                    let below = file.parent().unwrap_or(root).to_path_buf();
                    (file, below)
                }
                None => module_file(&within, &module.name),
            };
            open.push((file, below));
        }
    }
    problems
}

/// `mod name;` in `folder`: its file, and the folder of its own modules.
fn module_file(folder: &Path, name: &str) -> (PathBuf, PathBuf) {
    let below = folder.join(name);
    let flat = folder.join(format!("{name}.rs"));
    let file = if flat.exists() {
        flat
    } else {
        below.join("mod.rs")
    };
    (file, below)
}

/// The code of one file, without its tests.
#[derive(Default)]
struct Code {
    /// Each path that starts at `std`, `core` or `alloc`, with its line; one
    /// for each leaf of a `use`.
    paths: Vec<(usize, String)>,
    /// Each macro called by its own name.
    macros: Vec<(usize, String)>,
    /// The modules in files of their own.
    modules: Vec<Module>,
}

struct Module {
    name: String,
    /// The modules of this file it is declared in.
    within: Vec<String>,
    /// Its `#[path = "…"]`.
    path: Option<String>,
}

fn read_code(text: &str) -> Result<Code, String> {
    let tokens: TokenStream = text
        .parse()
        .map_err(|error| format!("cannot be read as Rust: {error}"))?;
    let mut code = Code::default();
    walk(tokens, &mut Vec::new(), &mut code);
    Ok(code)
}

fn walk(tokens: TokenStream, within: &mut Vec<String>, code: &mut Code) {
    let tokens: Vec<TokenTree> = tokens.into_iter().collect();
    let mut at = 0;
    let mut path = None;
    while at < tokens.len() {
        if is_punct(&tokens, at, '#') {
            let inner = is_punct(&tokens, at + 1, '!');
            let next = at + 1 + usize::from(inner);
            if let Some(TokenTree::Group(attribute)) = tokens.get(next) {
                let attribute = attribute.stream();
                if is_test(&attribute) {
                    // `#![cfg(test)]` makes all of it a test.
                    if inner {
                        return;
                    }
                    at = after_item(&tokens, next + 1);
                    path = None;
                    continue;
                }
                path = path_attribute(&attribute).or(path);
                walk(attribute, within, code);
                at = next + 1;
                continue;
            }
        }
        match &tokens[at] {
            TokenTree::Ident(ident) if ident == "mod" => {
                if let Some(TokenTree::Ident(name)) = tokens.get(at + 1) {
                    let name = name.to_string();
                    match tokens.get(at + 2) {
                        Some(TokenTree::Group(body)) => {
                            within.push(name);
                            walk(body.stream(), within, code);
                            within.pop();
                            at += 3;
                            continue;
                        }
                        Some(TokenTree::Punct(end)) if end.as_char() == ';' => {
                            code.modules.push(Module {
                                name,
                                within: within.clone(),
                                path: path.take(),
                            });
                        }
                        _ => {}
                    }
                }
                at += 1;
            }
            TokenTree::Ident(ident)
                if (ident == "std" || ident == "core" || ident == "alloc")
                    && !continues_path(&tokens, at) =>
            {
                at = leaves(&tokens, at, "", &mut code.paths);
            }
            TokenTree::Ident(ident)
                if is_punct(&tokens, at + 1, '!')
                    && matches!(tokens.get(at + 2), Some(TokenTree::Group(_))) =>
            {
                code.macros
                    .push((ident.span().start().line, ident.to_string()));
                at += 1;
            }
            TokenTree::Group(group) => {
                walk(group.stream(), within, code);
                at += 1;
            }
            token => {
                // An attribute's path is its item's, not a later one's.
                if matches!(token, TokenTree::Punct(end) if end.as_char() == ';') {
                    path = None;
                }
                at += 1;
            }
        }
    }
}

fn is_punct(tokens: &[TokenTree], at: usize, is: char) -> bool {
    matches!(tokens.get(at), Some(TokenTree::Punct(punct)) if punct.as_char() == is)
}

fn is_colons(tokens: &[TokenTree], at: usize) -> bool {
    is_punct(tokens, at, ':') && is_punct(tokens, at + 1, ':')
}

/// Whether the name at `at` goes on from another (`af_gsn::core`, `a.core`),
/// so is not the crate of that name; `::std` and `0..std::…` are.
fn continues_path(tokens: &[TokenTree], at: usize) -> bool {
    if at >= 1 && is_punct(tokens, at - 1, '.') {
        return !(at >= 2 && is_punct(tokens, at - 2, '.'));
    }
    if at < 3 || !is_colons(tokens, at - 2) {
        return false;
    }
    match &tokens[at - 3] {
        // After a keyword that is no part of a path, `::std` is a new one.
        TokenTree::Ident(before) => {
            let before = before.to_string();
            matches!(before.as_str(), "crate" | "self" | "super" | "Self")
                || syn::parse_str::<syn::Ident>(&before).is_ok()
        }
        // `<T as A>::core`
        TokenTree::Punct(before) => before.as_char() == '>',
        _ => false,
    }
}

/// The full paths from the name at `at`, one for each leaf where it is a
/// `use` with braces, and the place after it.
fn leaves(
    tokens: &[TokenTree],
    mut at: usize,
    before: &str,
    into: &mut Vec<(usize, String)>,
) -> usize {
    let mut path = before.to_owned();
    let mut line = 0;
    loop {
        match tokens.get(at) {
            Some(TokenTree::Ident(name)) => {
                line = name.span().start().line;
                // `self` in braces is the path before it.
                if name != "self" {
                    if !path.is_empty() {
                        path.push_str("::");
                    }
                    path.push_str(&name.to_string());
                }
                at += 1;
            }
            Some(TokenTree::Punct(star)) if star.as_char() == '*' => {
                line = star.span().start().line;
                path.push_str("::*");
                into.push((line, path));
                return at + 1;
            }
            Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Brace => {
                let inner: Vec<TokenTree> = group.stream().into_iter().collect();
                let mut next = 0;
                while next < inner.len() {
                    next = if matches!(inner[next], TokenTree::Punct(ref mark) if mark.as_char() != '*')
                    {
                        next + 1
                    } else {
                        leaves(&inner, next, &path, into).max(next + 1)
                    };
                }
                return at + 1;
            }
            _ => break,
        }
        if is_colons(tokens, at)
            && matches!(
                tokens.get(at + 2),
                Some(TokenTree::Ident(_) | TokenTree::Group(_) | TokenTree::Punct(_))
            )
            && !is_punct(tokens, at + 2, '<')
        {
            at += 2;
        } else {
            break;
        }
    }
    into.push((line, path));
    // `use std::fs as files`: the new name is not another path.
    if matches!(tokens.get(at), Some(TokenTree::Ident(word)) if word == "as") {
        at += 2;
    }
    at
}

/// `cfg(test)`, or `cfg(all(test, …))`.
fn is_test(attribute: &TokenStream) -> bool {
    let text: String = attribute.to_string().split_whitespace().collect();
    text == "cfg(test)" || text.starts_with("cfg(all(test,")
}

/// The file `path = "…"` names.
fn path_attribute(attribute: &TokenStream) -> Option<String> {
    let mut tokens = attribute.clone().into_iter();
    let (Some(TokenTree::Ident(name)), Some(TokenTree::Punct(_)), Some(TokenTree::Literal(value))) =
        (tokens.next(), tokens.next(), tokens.next())
    else {
        return None;
    };
    (name == "path").then(|| value.to_string().trim_matches('"').to_owned())
}

/// The place after the item that starts at `at`: past its `;` or its braces;
/// for a field, a variant or an argument, past its comma.
fn after_item(tokens: &[TokenTree], mut at: usize) -> usize {
    // What the item is: `use` keeps its braces, and a comma ends none of them.
    let mut import = false;
    let mut item = false;
    let mut start = true;
    while let Some(token) = tokens.get(at) {
        at += 1;
        match token {
            TokenTree::Ident(word) if start => {
                let word = word.to_string();
                import = word == "use";
                item = import || ITEMS.contains(&word.as_str());
                start = word == "pub";
            }
            // `pub(crate)`, and the attributes after this one.
            TokenTree::Group(_) if start => {}
            TokenTree::Punct(mark) if start && mark.as_char() == '#' => {}
            TokenTree::Punct(end) if end.as_char() == ';' => return at,
            TokenTree::Punct(end) if end.as_char() == ',' && !item => return at,
            TokenTree::Group(body) if body.delimiter() == Delimiter::Brace && !import => return at,
            _ => start = false,
        }
    }
    at
}

/// The words an item starts with.
const ITEMS: [&str; 16] = [
    "async",
    "const",
    "enum",
    "extern",
    "fn",
    "impl",
    "let",
    "macro_rules",
    "mod",
    "static",
    "struct",
    "trait",
    "type",
    "union",
    "unsafe",
    "use",
];

/// What `code` names that a pure crate may not, as the rules write it.
fn outside(code: &Code, pure: &Pure) -> Vec<(usize, String)> {
    let mut found = Vec::new();
    for (line, path) in &code.paths {
        // `core` and `alloc` hold nothing of the outside world.
        let whole = path.strip_suffix("::*").unwrap_or(path);
        if whole != "std" && !whole.starts_with("std::") {
            continue;
        }
        let forbidden = pure
            .forbidden
            .iter()
            .find(|forbidden| within(whole, forbidden));
        if let Some(forbidden) = forbidden {
            found.push((*line, forbidden.clone()));
        } else if let Some(name) = whole
            .strip_prefix("std::")
            .filter(|&name| pure.macros.iter().any(|forbidden| forbidden == name))
        {
            found.push((*line, format!("{name}!")));
        } else if pure
            .forbidden
            .iter()
            .any(|forbidden| within(forbidden, whole))
        {
            // `use std::time;`, then `time::Instant`: not seen from here on.
            found.push((*line, format!("{path} (import its items by name)")));
        }
    }
    for (line, name) in &code.macros {
        if pure.macros.contains(name) {
            found.push((*line, format!("{name}!")));
        }
    }
    found
}

/// Whether `path` is `module` or in it.
fn within(path: &str, module: &str) -> bool {
    path.strip_prefix(module)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with("::"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(text: &str) -> Vec<(usize, String)> {
        let pure = Pure {
            forbidden: [
                "std::fs",
                "std::thread",
                "std::time::Instant",
                "std::io::stdout",
            ]
            .map(str::to_owned)
            .to_vec(),
            macros: vec!["println".to_owned()],
        };
        outside(&read_code(text).expect("Rust"), &pure)
    }

    fn names(text: &str) -> Vec<String> {
        found(text).into_iter().map(|(_, what)| what).collect()
    }

    #[test]
    fn what_reaches_the_outside_world_is_found_however_it_is_written() {
        assert_eq!(found("\nuse std::fs::File;"), [(2, "std::fs".to_owned())]);
        assert_eq!(names("fn a() { ::std::fs::read(b); }"), ["std::fs"]);
        assert_eq!(names("use std::{fmt, fs as files};"), ["std::fs"]);
        assert_eq!(
            names("use std::{collections::*, time::{Duration, Instant}, thread::{self}};"),
            ["std::time::Instant", "std::thread"]
        );
        assert_eq!(
            names("fn a() { let b = vec![std::fs::read(c)]; }"),
            ["std::fs"]
        );
        assert_eq!(names("fn a() { println!(\"b\"); }"), ["println!"]);
        assert_eq!(names("fn a() { std::println!(\"b\"); }"), ["println!"]);
    }

    #[test]
    fn a_path_is_found_after_a_keyword_or_a_range_and_not_after_a_name() {
        for text in [
            "fn a() { return ::std::fs::read(b); }",
            "fn a() { match ::std::fs::read(b) {} }",
            "fn a(b: &mut ::std::fs::File) {}",
            "fn a() { for b in 0..std::fs::c() {} }",
        ] {
            assert_eq!(names(text), ["std::fs"], "{text}");
        }
        for text in ["use a::std::fs;", "fn a() { crate::std::fs::b(); }"] {
            assert_eq!(names(text), Vec::<String>::new(), "{text}");
        }
    }

    #[test]
    fn a_module_that_would_hide_what_is_used_of_it_is_found() {
        assert_eq!(
            names("use std::time;"),
            ["std::time (import its items by name)"]
        );
        assert_eq!(names("use std::*;"), ["std::* (import its items by name)"]);
        assert_eq!(names("use std as s;"), ["std (import its items by name)"]);
    }

    #[test]
    fn comments_strings_tests_and_other_paths_are_not_found() {
        for text in [
            "// std::fs::read\n/// std::fs\nfn a() {}",
            "const A: &str = \"std::fs::read\";",
            "#[cfg(test)]\nmod tests { use std::fs; }",
            "#[cfg(test)]\nuse std::{fs, io};\nfn a() {}",
            "struct A { #[cfg(test)] b: std::fs::File, c: u8 }",
            "#![cfg(test)]\nuse std::fs;",
            "#[cfg(test)]\nfn a<B, C>(d: &str) { std::fs::read(d); }",
            "#[cfg(test)]\n#[allow(x)]\npub(crate) static A: B<C, D> = std::fs::e();",
            "use std::time::Duration;",
            "use std::io::Read as _;",
            "use other::std::fs;",
            "fn a() { b.std; }",
        ] {
            assert_eq!(names(text), Vec::<String>::new(), "{text}");
        }
    }

    #[test]
    fn code_after_a_test_is_read() {
        assert_eq!(
            names("#[cfg(test)]\nfn a() -> u8 { 1 }\nuse std::fs;"),
            ["std::fs"]
        );
        assert_eq!(
            names("struct A { #[cfg(test)] b: u8, c: std::fs::File }"),
            ["std::fs"]
        );
    }

    #[test]
    fn a_module_in_a_file_is_followed_and_a_test_module_is_not() {
        let code = read_code(
            "mod a; pub(crate) mod b { mod c; } #[cfg(test)] mod d; #[path = \"x/e.rs\"] mod e; mod f;",
        )
        .expect("Rust");
        let modules: Vec<_> = code
            .modules
            .iter()
            .map(|module| {
                (
                    module.name.as_str(),
                    module.within.join("/"),
                    module.path.as_deref(),
                )
            })
            .collect();
        assert_eq!(
            modules,
            [
                ("a", String::new(), None),
                ("c", "b".to_owned(), None),
                ("e", String::new(), Some("x/e.rs")),
                ("f", String::new(), None),
            ]
        );
    }
}
