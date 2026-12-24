//! One entry of a JSON settings file set or taken out, every other byte
//! kept: the file is the user's, and another program's.
//!
//! The text is parsed first, so the scan below reads only valid JSON. What
//! it makes is parsed again and compared with the change made on the parsed
//! value: anything else (a key written twice, say) is refused, not written.

use serde_json::{Map, Value};

/// The object that holds the servers, in every client's JSON.
const SERVERS: &str = "mcpServers";

/// Why a file is left alone: it is not JSON, or not laid out as expected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unexpected;

/// The entry `name` of the servers in `text`; none where it has none.
pub fn entry(text: &str, name: &str) -> Result<Option<Value>, Unexpected> {
    let Some(root) = parse(text)? else {
        return Ok(None);
    };
    match root.get(SERVERS) {
        None => Ok(None),
        Some(Value::Object(servers)) => Ok(servers.get(name).cloned()),
        Some(_) => Err(Unexpected),
    }
}

/// `text` with the entry `name` set to `value`.
pub fn set(text: &str, name: &str, value: &Value) -> Result<String, Unexpected> {
    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let Some(root) = parse(text)? else {
        let whole = serde_json::json!({ SERVERS: { name: value } });
        return Ok(pretty(&whole, "  ", 0, newline) + newline);
    };
    let mut wanted = root;
    let servers = wanted
        .entry(SERVERS)
        .or_insert_with(|| Value::Object(Map::new()));
    servers
        .as_object_mut()
        .ok_or(Unexpected)?
        .insert(name.to_owned(), value.clone());

    let outer = Object::read(text, text.find('{').ok_or(Unexpected)?)?;
    let indent = outer.indent(text).unwrap_or("  ");
    let made = match outer.member(SERVERS) {
        None => {
            let servers = serde_json::json!({ name: value });
            outer.with(
                text,
                SERVERS,
                &pretty(&servers, indent, 1, newline),
                indent,
                1,
                newline,
            )
        }
        Some(member) => {
            let inner = Object::read(text, member.value.start)?;
            let written = pretty(value, indent, 2, newline);
            match inner.member(name) {
                Some(old) => splice(text, old.value.start, old.value.end, &written),
                None => inner.with(text, name, &written, indent, 2, newline),
            }
        }
    };
    checked(made, &wanted)
}

/// `text` without the entry `name`; as it is where there is none.
pub fn remove(text: &str, name: &str) -> Result<String, Unexpected> {
    if entry(text, name)?.is_none() {
        return Ok(text.to_owned());
    }
    let mut wanted = parse(text)?.ok_or(Unexpected)?;
    if let Some(servers) = wanted.get_mut(SERVERS).and_then(Value::as_object_mut) {
        servers.remove(name);
    }
    let outer = Object::read(text, text.find('{').ok_or(Unexpected)?)?;
    let servers = outer.member(SERVERS).ok_or(Unexpected)?;
    let inner = Object::read(text, servers.value.start)?;
    let at = inner
        .members
        .iter()
        .position(|member| member.key == name)
        .ok_or(Unexpected)?;
    let member = &inner.members[at];
    // With the comma before it; the first, with the one after; the only
    // one, with all the space the object held.
    let (start, end) = if at > 0 {
        (inner.members[at - 1].value.end, member.value.end)
    } else if let Some(next) = inner.members.get(1) {
        (member.start, next.start)
    } else {
        (inner.start + 1, inner.end - 1)
    };
    checked(splice(text, start, end, ""), &wanted)
}

/// The object `text` is, none where it is empty or only space.
fn parse(text: &str) -> Result<Option<Map<String, Value>>, Unexpected> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    if text.trim().is_empty() {
        return Ok(None);
    }
    match serde_json::from_str(text) {
        Ok(Value::Object(root)) => Ok(Some(root)),
        _ => Err(Unexpected),
    }
}

fn checked(made: String, wanted: &Map<String, Value>) -> Result<String, Unexpected> {
    if parse(&made)?.as_ref() == Some(wanted) {
        Ok(made)
    } else {
        Err(Unexpected)
    }
}

fn splice(text: &str, start: usize, end: usize, put: &str) -> String {
    format!("{}{put}{}", &text[..start], &text[end..])
}

/// `value` as an editor would lay it out `depth` levels in, its first line
/// without the indent.
fn pretty(value: &Value, indent: &str, depth: usize, newline: &str) -> String {
    let deep = format!("{newline}{}", indent.repeat(depth + 1));
    let close = format!("{newline}{}", indent.repeat(depth));
    let list = |open: &str, items: Vec<String>, shut: &str| {
        if items.is_empty() {
            format!("{open}{shut}")
        } else {
            let items = items.join(&format!(",{deep}"));
            format!("{open}{deep}{items}{close}{shut}")
        }
    };
    match value {
        Value::Object(map) => list(
            "{",
            map.iter()
                .map(|(key, value)| {
                    let key = Value::String(key.clone());
                    format!("{key}: {}", pretty(value, indent, depth + 1, newline))
                })
                .collect(),
            "}",
        ),
        Value::Array(items) => list(
            "[",
            items
                .iter()
                .map(|item| pretty(item, indent, depth + 1, newline))
                .collect(),
            "]",
        ),
        plain => plain.to_string(),
    }
}

/// Where an object of a valid text is, from its `{` to past its `}`.
struct Object {
    start: usize,
    end: usize,
    members: Vec<Member>,
}

struct Member {
    key: String,
    /// Where its key starts.
    start: usize,
    value: std::ops::Range<usize>,
}

impl Object {
    /// The object whose `{` is at `start` of `text`, which is valid JSON.
    fn read(text: &str, start: usize) -> Result<Self, Unexpected> {
        let bytes = text.as_bytes();
        let space = |mut at: usize| {
            while bytes.get(at).is_some_and(u8::is_ascii_whitespace) {
                at += 1;
            }
            at
        };
        if bytes.get(start) != Some(&b'{') {
            return Err(Unexpected);
        }
        let mut members = Vec::new();
        let mut at = space(start + 1);
        while bytes.get(at) == Some(&b'"') {
            let key_end = value_end(bytes, at)?;
            let key = serde_json::from_str(&text[at..key_end]).map_err(|_| Unexpected)?;
            let colon = space(key_end);
            if bytes.get(colon) != Some(&b':') {
                return Err(Unexpected);
            }
            let value = space(colon + 1);
            let end = value_end(bytes, value)?;
            members.push(Member {
                key,
                start: at,
                value: value..end,
            });
            at = space(end);
            if bytes.get(at) == Some(&b',') {
                at = space(at + 1);
            }
        }
        if bytes.get(at) != Some(&b'}') {
            return Err(Unexpected);
        }
        Ok(Self {
            start,
            end: at + 1,
            members,
        })
    }

    fn member(&self, key: &str) -> Option<&Member> {
        self.members.iter().find(|member| member.key == key)
    }

    /// What a member of the outermost object is indented by, where each is
    /// on a line of its own.
    fn indent<'a>(&self, text: &'a str) -> Option<&'a str> {
        let first = self.members.first()?;
        let line = text[..first.start].rfind('\n')? + 1;
        let indent = &text[line..first.start];
        (line > self.start && !indent.is_empty() && indent.trim().is_empty()).then_some(indent)
    }

    /// `text` with a member added after the last of this object, whose
    /// members are `depth` levels in.
    fn with(
        &self,
        text: &str,
        key: &str,
        value: &str,
        indent: &str,
        depth: usize,
        newline: &str,
    ) -> String {
        let line = format!("{newline}{}", indent.repeat(depth));
        let member = format!("{}: {value}", Value::String(key.to_owned()));
        match self.members.last() {
            Some(last) => splice(
                text,
                last.value.end,
                last.value.end,
                &format!(",{line}{member}"),
            ),
            None => {
                let close = format!("{newline}{}", indent.repeat(depth - 1));
                splice(
                    text,
                    self.start + 1,
                    self.end - 1,
                    &format!("{line}{member}{close}"),
                )
            }
        }
    }
}

/// Past the value that starts at `at` of valid JSON.
fn value_end(bytes: &[u8], at: usize) -> Result<usize, Unexpected> {
    let string = |mut at: usize| {
        at += 1;
        loop {
            match bytes.get(at).ok_or(Unexpected)? {
                b'\\' => at += 2,
                b'"' => return Ok(at + 1),
                _ => at += 1,
            }
        }
    };
    match bytes.get(at).ok_or(Unexpected)? {
        b'"' => string(at),
        b'{' | b'[' => {
            let mut at = at;
            let mut depth = 0_usize;
            loop {
                match bytes.get(at).ok_or(Unexpected)? {
                    b'"' => {
                        at = string(at)?;
                        continue;
                    }
                    b'{' | b'[' => depth += 1,
                    b'}' | b']' => {
                        depth -= 1;
                        if depth == 0 {
                            return Ok(at + 1);
                        }
                    }
                    _ => {}
                }
                at += 1;
            }
        }
        _ => {
            let rest = &bytes[at..];
            let length = rest
                .iter()
                .position(|byte| byte.is_ascii_whitespace() || b",}]".contains(byte))
                .unwrap_or(rest.len());
            Ok(at + length)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const NAME: &str = "assurance-forge";

    fn ours() -> Value {
        json!({ "command": r"C:\Program Files\Assurance Forge\af-mcp.exe" })
    }

    #[test]
    fn an_entry_is_added_after_the_others_and_nothing_else_moves() {
        let text = "{\n    \"z\": [1, 2,  3],\n    \"mcpServers\": {\n        \"b\": { \"command\": \"x}\\\"{\" }\n    },\n    \"a\": 1.50\n}\n";
        let made = set(text, NAME, &ours()).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(
            made,
            "{\n    \"z\": [1, 2,  3],\n    \"mcpServers\": {\n        \"b\": { \"command\": \"x}\\\"{\" },\n        \"assurance-forge\": {\n            \"command\": \"C:\\\\Program Files\\\\Assurance Forge\\\\af-mcp.exe\"\n        }\n    },\n    \"a\": 1.50\n}\n"
        );
        assert_eq!(entry(&made, NAME), Ok(Some(ours())));
        // Taken out again, the file is as it was.
        assert_eq!(remove(&made, NAME).as_deref(), Ok(text));
    }

    #[test]
    fn an_empty_file_and_one_without_servers_get_them() {
        for text in ["", " \n", "\u{feff}"] {
            let made = set(text, NAME, &ours()).unwrap_or_else(|e| panic!("{e:?}"));
            assert_eq!(entry(&made, NAME), Ok(Some(ours())), "{text:?}");
        }
        for text in [
            "{}",
            "{\r\n\t\"a\": 1\r\n}",
            "{\"mcpServers\":{}}",
            "\u{feff}{\"a\":{}}",
        ] {
            let made = set(text, NAME, &ours()).unwrap_or_else(|e| panic!("{text}: {e:?}"));
            assert_eq!(entry(&made, NAME), Ok(Some(ours())), "{text}");
            assert_eq!(made.contains("\r\n"), text.contains("\r\n"));
            assert!(!text.contains("\r\n") || !made.replace("\r\n", "").contains('\n'));
        }
    }

    #[test]
    fn an_entry_is_replaced_and_taken_out_wherever_it_is() {
        for text in [
            r#"{"mcpServers":{"assurance-forge":{"command":"old"},"b":{}}}"#,
            r#"{"mcpServers":{"b":{},"assurance-forge":{"command":"old"}}}"#,
            r#"{"mcpServers":{"b":{},"assurance-forge":{"command":"old"},"c":[]}}"#,
            r#"{"mcpServers": { "assurance-forge": {"command":"old"} } }"#,
        ] {
            let made = set(text, NAME, &ours()).unwrap_or_else(|e| panic!("{e:?}"));
            assert_eq!(entry(&made, NAME), Ok(Some(ours())), "{text}");
            let gone = remove(&made, NAME).unwrap_or_else(|e| panic!("{e:?}"));
            assert_eq!(entry(&gone, NAME), Ok(None), "{text}");
            assert_eq!(gone.contains("\"b\""), text.contains("\"b\""));
        }
    }

    #[test]
    fn what_is_not_as_expected_is_refused() {
        for text in [
            "[]",
            "{",
            "// a comment\n{}",
            r#"{"mcpServers":[]}"#,
            r#"{"mcpServers":null}"#,
            r#"{"mcpServers":{"a":1},"mcpServers":{}}"#,
        ] {
            assert_eq!(set(text, NAME, &ours()), Err(Unexpected), "{text}");
        }
        assert_eq!(remove("{}", NAME).as_deref(), Ok("{}"));
    }
}
