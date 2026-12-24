//! One server of Codex's `config.toml`: `[mcp_servers.<name>]` with
//! `command` and `args`, <https://learn.chatgpt.com/docs/extend/mcp> (read
//! 24 December 2026).
//!
//! Only the lines of that server change, its header and its tables': the
//! file is read as TOML to know what it holds, and again after, and the
//! change is refused unless every other value is as it was. A server
//! written another way (inline, or by dotted keys) is left to the user.

use crate::json::Unexpected;
use serde_json::{Map, Value};
use toml_edit::{DocumentMut, Item, TableLike, Value as Toml};

const SERVERS: &str = "mcp_servers";

/// The server `name`, as its values; none without it.
pub fn entry(text: &str, name: &str) -> Result<Option<Value>, Unexpected> {
    match parse(text)?.get(SERVERS) {
        None => Ok(None),
        Some(Value::Object(servers)) => Ok(servers.get(name).cloned()),
        Some(_) => Err(Unexpected),
    }
}

/// Whether the plugin `name`, of any marketplace, starts its server of the
/// same name: `[plugins."<name>@<marketplace>"]`, on unless its `enabled`,
/// or without one that of `[plugins._default]`, is false, and its server
/// not switched off in its `mcp_servers` (tried in Codex 0.180).
pub fn plugin(text: &str, name: &str) -> bool {
    let Some(plugins) = parse(text)
        .ok()
        .and_then(|settings| settings.get("plugins")?.as_object().cloned())
    else {
        return false;
    };
    let default = plugins
        .get("_default")
        .map_or(&Value::Null, |set| &set["enabled"]);
    plugins.iter().any(|(plugin, set)| {
        let on = Some(&set["enabled"])
            .filter(|on| on.is_boolean())
            .unwrap_or(default);
        plugin.split('@').next() == Some(name)
            && *on != false
            && set[SERVERS][name]["enabled"] != false
    })
}

/// `text` with the server `name` starting `command` with `args`, and
/// nothing else of an earlier one.
pub fn set(text: &str, name: &str, command: &str, args: &[String]) -> Result<String, Unexpected> {
    let mut wanted = parse(text)?;
    let mut server = serde_json::json!({ "command": command });
    if !args.is_empty() {
        server["args"] = args.into();
    }
    let there = match wanted
        .entry(SERVERS)
        .or_insert_with(|| Value::Object(Map::new()))
    {
        Value::Object(servers) => servers.insert(name.to_owned(), server).is_some(),
        _ => return Err(Unexpected),
    };
    let end = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut block = format!(
        "[{SERVERS}.{name}]{end}command = {}{end}",
        Toml::from(command)
    );
    if !args.is_empty() {
        let args: toml_edit::Array = args.iter().map(String::as_str).collect();
        block.push_str(&format!("args = {args}{end}"));
    }
    let made = if there {
        let (rest, at) = cut(text, name).ok_or(Unexpected)?;
        format!("{}{block}{}", &rest[..at], &rest[at..])
    } else {
        // At the end, a blank line before it.
        let mut made = text.to_owned();
        if !made.trim_start_matches('\u{feff}').is_empty() {
            if !made.ends_with('\n') {
                made.push_str(end);
            }
            made.push_str(end);
        }
        made + &block
    };
    checked(made, &wanted)
}

/// `text` without the server `name`; as it is where there is none.
pub fn remove(text: &str, name: &str) -> Result<String, Unexpected> {
    if entry(text, name)?.is_none() {
        return Ok(text.to_owned());
    }
    let mut wanted = parse(text)?;
    if let Some(Value::Object(servers)) = wanted.get_mut(SERVERS) {
        servers.remove(name);
    }
    let (mut made, at) = cut(text, name).ok_or(Unexpected)?;
    if at == made.len() {
        // The blank line it had before it, at the end of the file.
        for blank in ["\r\n\r\n", "\n\n"] {
            if made.ends_with(blank) {
                made.truncate(made.len() - blank.len() / 2);
                break;
            }
        }
    }
    checked(made, &wanted)
}

/// `text` without the lines of the tables of the server `name`, and where
/// the first of them was. The comments and blank lines after a table are
/// the next one's, and stay, as do those above it.
fn cut(text: &str, name: &str) -> Option<(String, usize)> {
    let mut made = String::with_capacity(text.len());
    let mut at = None;
    let mut ours = false;
    // The blank lines and comments since our last line: kept if they end it.
    let mut held = String::new();
    for line in text.split_inclusive('\n') {
        if let Some(path) = header(line) {
            ours = path.first().is_some_and(|key| key == SERVERS)
                && path.get(1).is_some_and(|key| key == name);
            if ours && at.is_none() {
                at = Some(made.len());
            }
            made.push_str(&std::mem::take(&mut held));
        }
        if !ours {
            made.push_str(line);
            continue;
        }
        let bare = line.trim();
        if bare.is_empty() || bare.starts_with('#') {
            held.push_str(line);
        } else {
            held.clear();
        }
    }
    made.push_str(&held);
    at.map(|at| (made, at))
}

/// The keys of the table `line` opens, if it is a table's header. A line
/// inside a text or an array that looks like one is found out after, as
/// what the file holds is then not what was wanted.
fn header(line: &str) -> Option<Vec<String>> {
    if !line.trim_start().starts_with('[') {
        return None;
    }
    let document: DocumentMut = line.trim().parse().ok()?;
    let mut path = Vec::new();
    let mut table: &dyn TableLike = document.as_table();
    while let Some((key, item)) = table.iter().next() {
        path.push(key.to_owned());
        match item {
            Item::Table(inner) => table = inner,
            _ => break,
        }
    }
    Some(path)
}

fn checked(made: String, wanted: &Map<String, Value>) -> Result<String, Unexpected> {
    // Without a server left, the table of them may be gone or empty.
    let plain = |values: &Map<String, Value>| {
        let mut values = values.clone();
        if values.get(SERVERS) == Some(&Value::Object(Map::new())) {
            values.remove(SERVERS);
        }
        values
    };
    if plain(&parse(&made)?) == plain(wanted) {
        Ok(made)
    } else {
        Err(Unexpected)
    }
}

/// What the file holds, without its layout.
fn parse(text: &str) -> Result<Map<String, Value>, Unexpected> {
    let document: DocumentMut = text.parse().map_err(|_| Unexpected)?;
    Ok(table(document.as_table()))
}

fn table(table: &dyn TableLike) -> Map<String, Value> {
    table
        .iter()
        .map(|(key, item)| (key.to_owned(), plain(item)))
        .collect()
}

fn plain(item: &Item) -> Value {
    match item {
        Item::None => Value::Null,
        Item::Value(value) => plain_value(value),
        Item::Table(inner) => Value::Object(table(inner)),
        Item::ArrayOfTables(tables) => tables
            .iter()
            .map(|inner| Value::Object(table(inner)))
            .collect(),
    }
}

fn plain_value(value: &Toml) -> Value {
    match value {
        Toml::String(text) => text.value().clone().into(),
        Toml::Integer(number) => (*number.value()).into(),
        Toml::Boolean(on) => (*on.value()).into(),
        // JSON has no word for these: said by kind, so that a text of the
        // same letters is another value.
        Toml::Float(number) => serde_json::json!({ "float": number.value().to_string() }),
        Toml::Datetime(time) => serde_json::json!({ "time": time.value().to_string() }),
        Toml::Array(values) => values.iter().map(plain_value).collect(),
        Toml::InlineTable(inner) => Value::Object(table(inner)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NAME: &str = "assurance-forge";
    const PROGRAM: &str = r"C:\Program Files\Assurance Forge\af-mcp.exe";

    fn made(result: Result<String, Unexpected>) -> String {
        result.unwrap_or_else(|e| panic!("{e:?}"))
    }

    #[test]
    fn a_server_is_added_and_taken_out_with_the_rest_as_it_was() {
        let text = "# mine\nmodel = \"x\"   # why\n\n[mcp_servers.other]\ncommand = 'npx'\nargs = [ \"-y\" ]\n\n[mcp_servers.other.env]\nKEY = \"1\"\n\n[windows]\nsandbox = \"on\"\n";
        let with = made(set(text, NAME, PROGRAM, &[]));
        assert_eq!(
            entry(&with, NAME),
            Ok(Some(serde_json::json!({ "command": PROGRAM })))
        );
        for line in text.lines() {
            assert!(with.contains(line), "{line}\n{with}");
        }
        assert_eq!(made(remove(&with, NAME)), text);
    }

    #[test]
    fn a_file_without_servers_gets_one_and_keeps_its_line_ends() {
        for text in ["", "model = \"x\"\n", "model = \"x\"\r\n[tui]\r\na = 1\r\n"] {
            let with = made(set(
                text,
                NAME,
                PROGRAM,
                &["--allow".to_owned(), "D:\\x".to_owned()],
            ));
            assert_eq!(
                entry(&with, NAME),
                Ok(Some(
                    serde_json::json!({ "command": PROGRAM, "args": ["--allow", "D:\\x"] })
                ))
            );
            // Taken out again, the file is as it was.
            assert_eq!(made(remove(&with, NAME)), text);
            if text.contains("\r\n") {
                assert!(!with.replace("\r\n", "").contains('\n'));
            }
        }
    }

    #[test]
    fn an_older_server_is_replaced_whole_under_its_comment() {
        let text = "[mcp_servers.a]\ncommand = \"a\"\n\n# forge\n[mcp_servers.assurance-forge]\ncommand = \"old.exe\"\nargs = [\"--project\", \"p\"]\ncwd = \"x\"\n\n[z]\nb = 1\n";
        let with = made(set(text, NAME, PROGRAM, &[]));
        assert!(
            !with.contains("--project") && !with.contains("cwd"),
            "{with}"
        );
        let order = [
            "[mcp_servers.a]",
            "# forge",
            "[mcp_servers.assurance-forge]",
            "[z]",
        ];
        let places: Vec<_> = order.iter().map(|part| with.find(part)).collect();
        assert!(
            places.iter().all(Option::is_some) && places.is_sorted(),
            "{with}"
        );
    }

    #[test]
    fn what_is_not_as_expected_is_refused() {
        for text in [
            "a = ",
            "mcp_servers = 1",
            "mcp_servers = { a = { command = \"x\" } }",
            "mcp_servers.assurance-forge.command = \"x\"\n",
            "[mcp_servers]\nassurance-forge = { command = \"x\" }\n",
        ] {
            assert_eq!(set(text, NAME, PROGRAM, &[]), Err(Unexpected), "{text}");
        }
    }

    #[test]
    fn what_is_not_ours_stays_to_the_byte() {
        // A file's own heading, comments round our table, its sub-table
        // apart from it, mixed line ends, a byte order mark and a text that
        // looks like a table.
        let ours = "[ mcp_servers . \"assurance-forge\" ] # it\r\ncommand = \"old\"\n\n# within\nenabled = true\n";
        let env = "[mcp_servers.assurance-forge.env]\nA = \"1\"\n";
        let text = |ours: &str, env: &str| {
            format!(
                "\u{feff}# My settings, do not lose\n# [mcp_servers.mine]\n# command = \"keep\"\n{ours}\n# of z\r\n[z]\r\nb = 1.50 # why\nt = \"\"\"\n[a]\n\"\"\"\n{env}\n[[y]]\nd = 2026-12-24\n"
            )
        };
        assert_eq!(made(remove(&text(ours, env), NAME)), text("", ""));
        let with = made(set(&text(ours, env), NAME, "new", &[]));
        let block = "[mcp_servers.assurance-forge]\r\ncommand = \"new\"\r\n";
        assert_eq!(with, text(block, ""));
    }

    #[test]
    fn a_text_that_holds_our_header_is_not_cut() {
        let text = "[mcp_servers.assurance-forge]\ncommand = \"x\"\n[z]\nt = \"\"\"\n[mcp_servers.assurance-forge]\nwords\n\"\"\"\n";
        assert_eq!(remove(text, NAME), Err(Unexpected));
    }
}
