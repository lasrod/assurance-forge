//! One server of Codex's `config.toml`, the user's comments and layout kept.
//! `[mcp_servers.<name>]` with `command` and `args`:
//! <https://learn.chatgpt.com/docs/extend/mcp> (read 24 December 2026).

use crate::json::Unexpected;
use toml_edit::{Array, DocumentMut, Item, Table, value};

const SERVERS: &str = "mcp_servers";

/// The program and the arguments of the server `name`; none without it.
pub fn entry(text: &str, name: &str) -> Result<Option<(String, Vec<String>)>, Unexpected> {
    let document = parse(text)?;
    let Some(servers) = document.get(SERVERS) else {
        return Ok(None);
    };
    let Some(server) = servers.as_table_like().ok_or(Unexpected)?.get(name) else {
        return Ok(None);
    };
    let server = server.as_table_like().ok_or(Unexpected)?;
    // A server reached by an address has no command: named, not ours.
    let command = server
        .get("command")
        .or_else(|| server.get("url"))
        .and_then(Item::as_str)
        .ok_or(Unexpected)?;
    let args = server
        .get("args")
        .and_then(Item::as_array)
        .map(|args| {
            args.iter()
                .filter_map(|arg| arg.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();
    Ok(Some((command.to_owned(), args)))
}

/// `text` with the server `name` starting `command` with `args`, and
/// nothing else of an earlier one.
pub fn set(text: &str, name: &str, command: &str, args: &[String]) -> Result<String, Unexpected> {
    let mut document = parse(text)?;
    if document.get(SERVERS).is_none() {
        let mut servers = Table::new();
        servers.set_implicit(true);
        document.insert(SERVERS, Item::Table(servers));
    }
    // Servers in one inline table are left to the user.
    let servers = document
        .get_mut(SERVERS)
        .and_then(Item::as_table_mut)
        .ok_or(Unexpected)?;
    let mut server = Table::new();
    server.insert("command", value(command));
    if !args.is_empty() {
        server.insert(
            "args",
            value(args.iter().map(String::as_str).collect::<Array>()),
        );
    }
    match servers.get_mut(name) {
        Some(old) => {
            // In its place, under the comment above it.
            if let Some(old) = old.as_table() {
                *server.decor_mut() = old.decor().clone();
                server.set_position(old.position());
            }
            *old = Item::Table(server);
        }
        None => {
            servers.insert(name, Item::Table(server));
        }
    }
    let made = written(&document, text);
    if entry(&made, name)? == Some((command.to_owned(), args.to_vec())) {
        Ok(made)
    } else {
        Err(Unexpected)
    }
}

/// `text` without the server `name`; as it is where there is none.
pub fn remove(text: &str, name: &str) -> Result<String, Unexpected> {
    if entry(text, name)?.is_none() {
        return Ok(text.to_owned());
    }
    let mut document = parse(text)?;
    document
        .get_mut(SERVERS)
        .and_then(Item::as_table_like_mut)
        .ok_or(Unexpected)?
        .remove(name);
    let made = written(&document, text);
    if entry(&made, name)?.is_none() {
        Ok(made)
    } else {
        Err(Unexpected)
    }
}

fn parse(text: &str) -> Result<DocumentMut, Unexpected> {
    text.parse().map_err(|_| Unexpected)
}

/// The document with the line ends `text` has, where it has one kind.
fn written(document: &DocumentMut, text: &str) -> String {
    let made = document.to_string();
    let windows = text.contains("\r\n") && !text.replace("\r\n", "").contains('\n');
    if windows {
        made.replace("\r\n", "\n").replace('\n', "\r\n")
    } else {
        made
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
        assert_eq!(entry(&with, NAME), Ok(Some((PROGRAM.to_owned(), vec![]))));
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
                Ok(Some((
                    PROGRAM.to_owned(),
                    vec!["--allow".to_owned(), "D:\\x".to_owned()]
                )))
            );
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
        ] {
            assert_eq!(set(text, NAME, PROGRAM, &[]), Err(Unexpected), "{text}");
        }
        assert_eq!(
            entry("[mcp_servers.assurance-forge]\nenabled = true\n", NAME),
            Err(Unexpected)
        );
    }
}
