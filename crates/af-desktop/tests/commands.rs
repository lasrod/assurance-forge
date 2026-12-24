//! TM2 (GP20, #908; SR11): the desktop's commands take no path from the
//! page. A path comes from a native dialog, the command line, the file open,
//! or a list the shell keeps itself (recent files, the pattern library's
//! folders), never from what a script in the WebView sends: else a script
//! there could have `af-desktop` read or write any file the user can.
//!
//! This reads every `#[tauri::command]` in `src/` as Rust, with the types
//! of the core's contract and the shell's own that its parameters are made
//! of, and refuses:
//!
//! - a parameter, or a field of one, whose type is a path (`Path`,
//!   `PathBuf`, `OsStr`, `OsString`): always;
//! - a text parameter, or a text field of one, whose name says it is a place
//!   on disk (`path`, `dir`, `folder`, `file`, `location`, …);
//! - any text parameter of a command that opens, saves, exports or keeps
//!   files (its name says `open`, `save`, `export`, `new`, `folder`,
//!   `recent`, `library` or `dialog`);
//! - the raw request (`tauri::ipc::Request`), whose bytes and headers no type
//!   describes;
//!
//! unless `ALLOWED` names it, with why the shell never takes it as a path.
//! An entry that no longer matches fails too, so the list stays the truth.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// The parameters the rules above would refuse, each by its command and its
/// path from the parameter (`request.file` is the field `file` of the
/// parameter `request`), with why it is not a path the page chose.
const ALLOWED: &[(&str, &str, &str)] = &[
    // The page's raw requests: bytes the page already has.
    (
        "start",
        "request",
        "the fonts' bytes, with their lengths in a header; no file is named",
    ),
    (
        "open",
        "request",
        "a dropped or chosen file's bytes, and its name in a header for agents to see (DL13); opened unplaced, with no path, so Save asks where",
    ),
    (
        "link_file",
        "request",
        "a linked file's bytes the user picked or dropped, and in a header the document part the case cites it by, which the core accepts only when the case cites it (modular-files plan SF2); no file is read or written from it",
    ),
    (
        "open_review_bytes",
        "request",
        "a review report's bytes the page read; nothing is written beside a file from it",
    ),
    (
        "open_changes_bytes",
        "request",
        "a change file's bytes the page read (#1489), read by the core alone; no file is named, read or written from it",
    ),
    // A web address, never a path (#1038, CS9).
    (
        "open_address",
        "address",
        "a web address, handed to the system's browser only when the parser reads it as http or https, written as the parser writes it, and the open case holds it (`address::checked`); a path, a file or another scheme is refused",
    ),
    // One of the product's own addresses, never a path (#1081, CS12).
    (
        "open_product_address",
        "address",
        "a web address, handed to the system's browser only when the parser reads it as http or https, written as the parser writes it, and it is on the fixed list of the product's own addresses the shell holds or has the exact shape of a changelog's link (`address::checked_product`); a path, a file, another scheme or any other address is refused",
    ),
    // Tickets: the page's number for an open it may cancel (RS8).
    ("open_dialog", "ticket", "the open's number, to cancel it"),
    ("open_recent", "ticket", "the open's number, to cancel it"),
    (
        "open_library_file",
        "ticket",
        "the open's number, to cancel it",
    ),
    ("cancel_open", "ticket", "the number of the open to cancel"),
    // Ids the shell resolves against lists it keeps itself.
    (
        "open_recent",
        "id",
        "a recent file's id, opened only when it is on the list the shell recorded from its own dialogs and command line (`open_recent_watched`)",
    ),
    (
        "forget_recent",
        "id",
        "a recent file's id, taken off the list; no file is touched",
    ),
    (
        "library_text",
        "id",
        "a pattern file's id, read only when it is directly in a folder kept (TP9; `a_files_text_is_read_only_from_a_folder_kept`)",
    ),
    (
        "open_library_file",
        "id",
        "a pattern file's id, opened only when it is directly in a folder kept (TP9; `only_a_file_directly_in_a_folder_kept_is_held`)",
    ),
    (
        "remove_pattern_folder",
        "id",
        "a kept folder's id, taken off the list; no file is touched",
    ),
    (
        "withdraw_agent_library",
        "client",
        "an agent's MCP name, whose share of the pattern library the core stops (TP15, #900); no file is named or touched",
    ),
    // Names a save dialog starts with; the user chooses where.
    (
        "save",
        "name",
        "the file name the save dialog starts with when the case has no file; the user chooses the path (S6)",
    ),
    (
        "save_as",
        "name",
        "the file name the save dialog starts with when the case has no file; the user chooses the path",
    ),
    (
        "new_case",
        "name",
        "the new case's file name, unplaced: Save asks where",
    ),
    (
        "new_pattern",
        "name",
        "the new pattern's file name, unplaced: Save asks where",
    ),
    (
        "open_proposed_pattern",
        "name",
        "the pattern's file name, unplaced: Save asks where",
    ),
    (
        "export_split_offer",
        "file",
        "the open case's file name, the key under which the core keeps the split offered (DX9); not a place on disk",
    ),
    (
        "export_svg",
        "request.file",
        "the open case's file name, made a stem with no separator in it (`af_export::case_stem`) that the save dialog starts with; the user chooses the path",
    ),
    (
        "export_page",
        "request.file",
        "the open case's file name, made a stem with no separator in it (`af_export::case_stem`) that the save dialog starts with; the user chooses the path",
    ),
    // Texts and ids of the case, in commands whose names say a file.
    ("new_case", "case_name", "the case's name, in the case"),
    (
        "new_case",
        "package_name",
        "the package's name, in the case",
    ),
    ("new_pattern", "pattern_name", "the pattern's name, in it"),
    ("new_pattern", "package_name", "the package's name, in it"),
    (
        "new_pattern",
        "identifier",
        "the pattern's identifier, in it",
    ),
    ("new_pattern", "version", "the pattern's version, in it"),
    (
        "open_proposed_pattern",
        "id",
        "an accepted proposal's id in the review",
    ),
    ("open_proposal", "id", "a proposal's id in the review"),
    (
        "save_review_markdown",
        "text",
        "the Markdown written, where the save dialog chooses",
    ),
    (
        "save_findings",
        "text",
        "the findings written, where the save dialog chooses",
    ),
    (
        "save_claims_evidence",
        "text",
        "the CSV written, where the save dialog chooses",
    ),
    (
        "save_findings",
        "format",
        "`md` or `csv`, the file's kind; any other is refused before the dialog",
    ),
];

/// Words in a parameter's or a field's name that say it is a place on disk.
const PLACE: [&str; 14] = [
    "path",
    "paths",
    "dir",
    "dirs",
    "directory",
    "folder",
    "folders",
    "file",
    "files",
    "filename",
    "location",
    "stem",
    "uri",
    "url",
];

/// Words in a command's name that say it opens, saves, exports or keeps
/// files. Not `file`, which in `file_finding` is a verb.
const TOUCHES_FILES: [&str; 8] = [
    "open", "save", "export", "new", "folder", "recent", "library", "dialog",
];

/// Types that are a path.
const PATH_TYPES: [&str; 4] = ["Path", "PathBuf", "OsStr", "OsString"];

/// Types the check knows hold no field a path could hide in, or only what
/// their type arguments are, which are read too. Any other type that is not
/// one of the shell's, the core's or the agents' own is refused as unread:
/// a map or `serde_json::Value` could carry anything.
const KNOWN: [&str; 20] = [
    "String", "str", "Option", "Vec", "Box", "bool", "char", "u8", "u16", "u32", "u64", "u128",
    "usize", "i8", "i16", "i32", "i64", "isize", "f32", "f64",
];

/// Each `.rs` file under `folder`.
fn sources(folder: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for path in entries.filter_map(Result::ok).map(|entry| entry.path()) {
        if path.is_dir() {
            sources(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
}

fn parsed(path: &Path) -> syn::File {
    let text = std::fs::read_to_string(path).unwrap_or_else(|error| panic!("{error}"));
    syn::parse_file(&text).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// Every item of `items`, those in inline modules too.
fn all_items<'a>(items: &'a [syn::Item], found: &mut Vec<&'a syn::Item>) {
    for item in items {
        found.push(item);
        if let syn::Item::Mod(module) = item
            && let Some((_, inner)) = &module.content
        {
            all_items(inner, found);
        }
    }
}

/// The names a type is made of: `Option<Vec<PathBuf>>` is `Option`, `Vec`,
/// `PathBuf`; a path's every segment, so `std::path::PathBuf` has `path`
/// too, which no type is named.
fn type_names(ty: &syn::Type, found: &mut Vec<String>) {
    match ty {
        syn::Type::Path(path) => {
            for segment in &path.path.segments {
                found.push(segment.ident.to_string());
                if let syn::PathArguments::AngleBracketed(arguments) = &segment.arguments {
                    for argument in &arguments.args {
                        if let syn::GenericArgument::Type(inner) = argument {
                            type_names(inner, found);
                        }
                    }
                }
            }
        }
        syn::Type::Reference(reference) => type_names(&reference.elem, found),
        syn::Type::Slice(slice) => type_names(&slice.elem, found),
        syn::Type::Array(array) => type_names(&array.elem, found),
        syn::Type::Paren(paren) => type_names(&paren.elem, found),
        syn::Type::Group(group) => type_names(&group.elem, found),
        syn::Type::Tuple(tuple) => tuple.elems.iter().for_each(|elem| type_names(elem, found)),
        _ => found.push(format!(
            "<unread type in {}>",
            std::any::type_name_of_val(ty)
        )),
    }
}

/// What the page cannot send: the shell's own arguments, which Tauri fills.
fn filled_by_tauri(names: &[String]) -> bool {
    [
        "AppHandle",
        "WebviewWindow",
        "Window",
        "State",
        "Webview",
        "Shared",
    ]
    .iter()
    .any(|shell| names.iter().any(|name| name == shell))
}

fn is_text(names: &[String]) -> bool {
    names.iter().any(|name| name == "String" || name == "str")
}

fn words(name: &str) -> impl Iterator<Item = &str> {
    name.split('_').filter(|word| !word.is_empty())
}

/// The paths a type names, each by its segments: `Option<af_api::contract::X>`
/// names `Option` and `af_api::contract::X`.
fn type_paths(ty: &syn::Type, found: &mut Vec<Vec<String>>) {
    match ty {
        syn::Type::Path(path) => {
            found.push(
                path.path
                    .segments
                    .iter()
                    .map(|segment| segment.ident.to_string())
                    .collect(),
            );
            for segment in &path.path.segments {
                if let syn::PathArguments::AngleBracketed(arguments) = &segment.arguments {
                    for argument in &arguments.args {
                        if let syn::GenericArgument::Type(inner) = argument {
                            type_paths(inner, found);
                        }
                    }
                }
            }
        }
        syn::Type::Reference(reference) => type_paths(&reference.elem, found),
        syn::Type::Slice(slice) => type_paths(&slice.elem, found),
        syn::Type::Array(array) => type_paths(&array.elem, found),
        syn::Type::Paren(paren) => type_paths(&paren.elem, found),
        syn::Type::Group(group) => type_paths(&group.elem, found),
        syn::Type::Tuple(tuple) => tuple.elems.iter().for_each(|elem| type_paths(elem, found)),
        _ => {}
    }
}

/// A field of a type the page's arguments are made of: by its name, or an
/// enum's by its variant's and its own (`Saved.name`, `Some.0`).
struct Field {
    name: String,
    ty: syn::Type,
}

/// A struct or an enum, in the module it is defined in (`af_api::contract`).
struct Defined {
    module: String,
    name: String,
    fields: Vec<Field>,
}

/// The module a source file is, as Rust names it: `src/grants.rs` of
/// `af-agent` is `af_agent::grants`, its `src/lib.rs` is `af_agent`.
fn module_of(source: &str, src: &Path, file: &Path) -> String {
    let mut module = vec![source.replace('-', "_")];
    if let Ok(inside) = file.strip_prefix(src) {
        let parts: Vec<String> = inside
            .with_extension("")
            .components()
            .map(|part| part.as_os_str().to_string_lossy().into_owned())
            .collect();
        for part in parts {
            if !["lib", "main", "mod"].contains(&part.as_str()) {
                module.push(part);
            }
        }
    }
    module.join("::")
}

/// The structs and enums of the shell, the core, the agents' vocabulary
/// and the tools it connects: each with the fields the page fills.
fn definitions() -> Vec<Defined> {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let fields_of = |prefix: &str, fields: &syn::Fields| -> Vec<Field> {
        fields
            .iter()
            .enumerate()
            .map(|(n, field)| Field {
                name: format!(
                    "{prefix}{}",
                    field
                        .ident
                        .as_ref()
                        .map_or_else(|| n.to_string(), ToString::to_string)
                ),
                ty: field.ty.clone(),
            })
            .collect()
    };
    let mut found = Vec::new();
    for source in ["af-desktop", "af-api", "af-agent", "af-connect"] {
        let src = crates.join(source).join("src");
        let mut files = Vec::new();
        sources(&src, &mut files);
        for file in &files {
            let module = module_of(source, &src, file);
            let parsed = parsed(file);
            let mut items = Vec::new();
            all_items(&parsed.items, &mut items);
            for item in items {
                let (name, fields) = match item {
                    syn::Item::Struct(item) => {
                        (item.ident.to_string(), fields_of("", &item.fields))
                    }
                    syn::Item::Enum(item) => (
                        item.ident.to_string(),
                        item.variants
                            .iter()
                            .flat_map(|variant| {
                                fields_of(&format!("{}.", variant.ident), &variant.fields)
                            })
                            .collect(),
                    ),
                    _ => continue,
                };
                found.push(Defined {
                    module: module.clone(),
                    name,
                    fields,
                });
            }
        }
    }
    found
}

/// What `path`, named in `module`, is: with more than one segment, the
/// definition in the module it names; with one, the one in `module`, else
/// the shell's, else the contract's, else the only one of its name.
/// A module gives the types of the files below it as its own, as
/// `af_api::contract` does: one of the name there is found too, and two are
/// none, which the check refuses as a type it could not read.
fn resolve<'a>(path: &[String], module: &str, definitions: &'a [Defined]) -> Option<&'a Defined> {
    let (name, inside) = path.split_last()?;
    let named = |wanted: &str| {
        let of_name = || definitions.iter().filter(|defined| defined.name == *name);
        of_name()
            .find(|defined| defined.module == wanted)
            .or_else(|| {
                let mut below = of_name().filter(|defined| {
                    defined
                        .module
                        .strip_prefix(wanted)
                        .is_some_and(|rest| rest.starts_with("::"))
                });
                match (below.next(), below.next()) {
                    (Some(only), None) => Some(only),
                    _ => None,
                }
            })
    };
    if !inside.is_empty() {
        let mut wanted = inside.to_vec();
        if wanted[0] == "crate" {
            wanted[0] = module.split("::").next().unwrap_or_default().to_owned();
        }
        return named(&wanted.join("::"));
    }
    named(module)
        .or_else(|| {
            definitions
                .iter()
                .find(|defined| defined.module.starts_with("af_desktop") && defined.name == *name)
        })
        .or_else(|| named("af_api::contract"))
        .or_else(|| {
            let mut all = definitions.iter().filter(|defined| defined.name == *name);
            match (all.next(), all.next()) {
                (Some(only), None) => Some(only),
                _ => None,
            }
        })
}

/// A parameter, or a field reached from one, by its path from the
/// parameter, with the names of its type.
struct Reached {
    at: String,
    name: String,
    names: Vec<String>,
    /// The types named here that the check could not read.
    unread: Vec<String>,
    /// Tauri's raw request, whose bytes and headers no type describes.
    raw: bool,
}

/// `ty`, named `at` in `module`, and every field of the types it is made
/// of, as far as `definitions` describes them.
fn reach(
    at: &str,
    ty: &syn::Type,
    module: &str,
    definitions: &[Defined],
    seen: &mut BTreeSet<(String, String)>,
    found: &mut Vec<Reached>,
) {
    let mut names = Vec::new();
    type_names(ty, &mut names);
    let name = at.rsplit('.').next().unwrap_or(at).to_owned();
    let mut paths = Vec::new();
    type_paths(ty, &mut paths);
    let mut unread = Vec::new();
    for path in &paths {
        let Some(defined) = resolve(path, module, definitions) else {
            if !path.last().is_some_and(|last| {
                KNOWN.contains(&last.as_str()) || PATH_TYPES.contains(&last.as_str())
            }) {
                unread.push(path.join("::"));
            }
            continue;
        };
        // `seen` is the types above this one: it stops a type that holds
        // itself, and lets a type held by two fields be read under each.
        let key = (defined.module.clone(), defined.name.clone());
        if seen.insert(key.clone()) {
            for field in &defined.fields {
                reach(
                    &format!("{at}.{}", field.name),
                    &field.ty,
                    &defined.module,
                    definitions,
                    seen,
                    found,
                );
            }
            seen.remove(&key);
        }
    }
    found.push(Reached {
        at: at.to_owned(),
        name,
        names,
        unread,
        raw: false,
    });
}

/// The commands the handler is given, by name, as `generate_handler!` lists
/// them in `lib.rs`.
fn handled(lib: &str) -> BTreeSet<String> {
    let start = lib
        .find("generate_handler![")
        .unwrap_or_else(|| panic!("no generate_handler! in lib.rs"));
    let rest = &lib[start + "generate_handler![".len()..];
    let end = rest
        .find(']')
        .unwrap_or_else(|| panic!("generate_handler! unclosed"));
    rest[..end]
        .split(',')
        .map(|name| {
            name.trim()
                .rsplit("::")
                .next()
                .unwrap_or_default()
                .to_owned()
        })
        .filter(|name| !name.is_empty())
        .collect()
}

#[test]
fn a_type_is_found_in_the_files_below_the_module_that_gives_it() {
    let at = |module: &str| Defined {
        module: module.to_owned(),
        name: "SvgExport".to_owned(),
        fields: Vec::new(),
    };
    let path: Vec<String> = ["af_api", "contract", "SvgExport"]
        .map(str::to_owned)
        .to_vec();
    let module = |definitions: &[Defined]| {
        resolve(&path, "af_desktop", definitions).map(|found| found.module.clone())
    };
    let below = "af_api::contract::exports";
    assert_eq!(module(&[at(below)]).as_deref(), Some(below));
    // Two of the name, or one of a module whose name only begins the same.
    assert_eq!(module(&[at(below), at("af_api::contract::other")]), None);
    assert_eq!(module(&[at("af_api::contracts")]), None);
}

#[test]
fn no_command_takes_a_path_from_the_page() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    sources(&src, &mut files);
    let definitions = definitions();
    for name in ["SvgExport", "PageExport", "AgentFile"] {
        assert!(
            definitions.iter().any(|defined| defined.name == name),
            "{name}: the types the commands take were read"
        );
    }
    let mut commands = BTreeSet::new();
    let mut refused = Vec::new();
    let mut allowed_used = BTreeSet::new();
    for file in &files {
        let module = module_of("af-desktop", &src, file);
        let parsed = parsed(file);
        let requests_from_tauri = std::fs::read_to_string(file)
            .unwrap_or_default()
            .lines()
            .any(|line| {
                line.trim_start().starts_with("use tauri::ipc::")
                    && line
                        .split(|c: char| !c.is_alphanumeric() && c != '_')
                        .any(|word| word == "Request")
            });
        let mut items = Vec::new();
        all_items(&parsed.items, &mut items);
        for item in items {
            let syn::Item::Fn(function) = item else {
                continue;
            };
            let is_command = function.attrs.iter().any(|attribute| {
                let segments: Vec<String> = attribute
                    .path()
                    .segments
                    .iter()
                    .map(|segment| segment.ident.to_string())
                    .collect();
                segments == ["tauri", "command"] || segments == ["command"]
            });
            if !is_command {
                continue;
            }
            let command = function.sig.ident.to_string();
            commands.insert(command.clone());
            let touches_files = words(&command).any(|word| TOUCHES_FILES.contains(&word));
            for input in &function.sig.inputs {
                let syn::FnArg::Typed(typed) = input else {
                    refused.push(format!("{command}: takes self"));
                    continue;
                };
                let syn::Pat::Ident(parameter) = &*typed.pat else {
                    refused.push(format!("{command}: a parameter that is not a name"));
                    continue;
                };
                let parameter = parameter.ident.to_string();
                let mut names = Vec::new();
                type_names(&typed.ty, &mut names);
                if filled_by_tauri(&names) {
                    continue;
                }
                let mut reached = Vec::new();
                // Tauri's raw request: named in full, or as `Request` in a
                // file that takes it from `tauri::ipc`.
                let raw = names == ["tauri", "ipc", "Request"]
                    || (names == ["Request"] && requests_from_tauri);
                if raw {
                    reached.push(Reached {
                        at: parameter.clone(),
                        name: parameter.clone(),
                        names,
                        unread: Vec::new(),
                        raw: true,
                    });
                } else {
                    reach(
                        &parameter,
                        &typed.ty,
                        &module,
                        &definitions,
                        &mut BTreeSet::new(),
                        &mut reached,
                    );
                }
                for each in reached {
                    let direct = each.at == parameter;
                    let why = if each
                        .names
                        .iter()
                        .any(|name| PATH_TYPES.contains(&name.as_str()) || name.starts_with('<'))
                    {
                        // A path's type is never allowed.
                        refused.push(format!(
                            "{command}: {} is of a path's type ({:?})",
                            each.at, each.names
                        ));
                        continue;
                    } else if !each.unread.is_empty() {
                        refused.push(format!(
                            "{command}: {} is of a type the check cannot read ({}): make it one of the shell's, the core's or the agents' own, or name it in KNOWN if it holds no path",
                            each.at,
                            each.unread.join(", ")
                        ));
                        continue;
                    } else if direct && each.raw {
                        Some("the raw request")
                    } else if is_text(&each.names)
                        && words(&each.name).any(|word| PLACE.contains(&word))
                    {
                        Some("text named as a place on disk")
                    } else if direct && touches_files && is_text(&each.names) {
                        Some("text given to a command that touches files")
                    } else {
                        None
                    };
                    let Some(why) = why else {
                        continue;
                    };
                    match ALLOWED
                        .iter()
                        .find(|(name, at, _)| *name == command && *at == each.at)
                    {
                        Some(_) => {
                            allowed_used.insert((command.clone(), each.at.clone()));
                        }
                        None => refused.push(format!(
                            "{command}: {} ({why}): take no path from the page, or say in ALLOWED why the shell never reads it as one",
                            each.at
                        )),
                    }
                }
            }
        }
    }
    // Every command the page can call was read, and nothing else.
    let lib = std::fs::read_to_string(src.join("lib.rs")).unwrap_or_else(|error| panic!("{error}"));
    let listed = handled(&lib);
    assert!(listed.len() > 50, "{listed:?}");
    assert_eq!(
        commands, listed,
        "the commands read are those the handler is given"
    );
    for (command, at, why) in ALLOWED {
        assert!(!why.is_empty());
        assert!(
            allowed_used.contains(&((*command).to_owned(), (*at).to_owned())),
            "ALLOWED names {command} {at}, which no rule refuses or no command takes: take it out"
        );
    }
    assert!(
        refused.is_empty(),
        "a command may take a path from the page (TM2, owasp.md V5):\n{}",
        refused.join("\n")
    );
}

/// CR9 of the challenge round: the findings exported are named for the
/// case, beside it, as the page names them.
#[test]
fn findings_are_named_for_the_case() {
    assert_eq!(
        af_desktop::findings_name("brake.sacm.xmi", "csv"),
        "brake.findings.csv"
    );
    assert_eq!(
        af_desktop::findings_name("brake.sacm", "md"),
        "brake.findings.md"
    );
    assert_eq!(
        af_desktop::findings_name(".sacm", "md"),
        ".sacm.findings.md"
    );
}

/// #1330: the Claims and evidence CSV is named for the case, as the page
/// names it (`ui/src/core/reviewFile.ts`).
#[test]
fn the_claims_and_evidence_csv_is_named_for_the_case() {
    assert_eq!(
        af_desktop::claims_evidence_name("brake.sacm.xmi"),
        "brake.claims-and-evidence.csv"
    );
    assert_eq!(
        af_desktop::claims_evidence_name("brake.sacm"),
        "brake.claims-and-evidence.csv"
    );
}
