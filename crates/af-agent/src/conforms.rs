//! Whether an answer is what its tool's output schema says (#1129): the
//! MCP specification has a client validate a tool's structured content
//! against the `outputSchema` the tool was listed with, and one that does
//! rejects an answer that is not. For the tests of every shell that
//! answers a tool (af-mcp on a file, the desktop over the link, af-api's
//! side of it), so each path is held to the one schema.
//!
//! It checks the part of JSON Schema that this crate's schemas use, as
//! schemars writes them: `$ref` into `$defs`, `type`, `enum`, `const`,
//! `allOf`, `anyOf`, `oneOf`, `properties`, `required`,
//! `additionalProperties`, `items`, `prefixItems`, the bounds of numbers,
//! strings and lists, and `true` and `false` as schemas. A schema with any
//! other keyword that asserts something is reported, not passed: a check
//! that cannot fail would say nothing.

use serde_json::{Map, Value};

/// The keywords that say something of a schema without asserting
/// anything of a value.
const ANNOTATIONS: &[&str] = &[
    "$schema",
    "$id",
    "$comment",
    "$defs",
    "definitions",
    "title",
    "description",
    "default",
    "examples",
    "deprecated",
    "readOnly",
    "writeOnly",
    // An annotation unless a validator is asked to assert it (2020-12).
    "format",
];

/// The keywords [`check`] asserts.
const CHECKED: &[&str] = &[
    "$ref",
    "type",
    "enum",
    "const",
    "allOf",
    "anyOf",
    "oneOf",
    "properties",
    "required",
    "additionalProperties",
    "items",
    "prefixItems",
    "minItems",
    "maxItems",
    "minLength",
    "maxLength",
    "minimum",
    "maximum",
    "exclusiveMinimum",
    "exclusiveMaximum",
];

/// The keywords of [`CHECKED`] that bound a number, a length or a count.
const BOUNDS: &[&str] = &[
    "minItems",
    "maxItems",
    "minLength",
    "maxLength",
    "minimum",
    "maximum",
    "exclusiveMinimum",
    "exclusiveMaximum",
];

/// Whether `value` is what `schema` says, `schema` the root its `$ref`s
/// point into: `Err` with each place it is not, by its JSON pointer.
///
/// # Errors
///
/// Each way `value` is not what `schema` says, and each keyword of
/// `schema` this does not check.
pub fn check(schema: &Value, value: &Value) -> Result<(), Vec<String>> {
    let mut wrong = Vec::new();
    at(schema, schema, value, "", &mut wrong);
    if wrong.is_empty() { Ok(()) } else { Err(wrong) }
}

/// [`check`] of `value` against the output schema of the tool `tool`.
///
/// # Errors
///
/// As [`check`]; a tool there is not is one error.
pub fn answer(tool: &str, value: &Value) -> Result<(), Vec<String>> {
    let Some(listed) = crate::tool(tool) else {
        return Err(vec![format!("no tool {tool}")]);
    };
    let schema = serde_json::to_value((listed.output)()).unwrap_or(Value::Null);
    check(&schema, value)
}

fn passes(root: &Value, schema: &Value, value: &Value) -> bool {
    let mut wrong = Vec::new();
    at(root, schema, value, "", &mut wrong);
    wrong.is_empty()
}

fn at(root: &Value, schema: &Value, value: &Value, path: &str, wrong: &mut Vec<String>) {
    let schema = match schema {
        Value::Bool(true) => return,
        Value::Bool(false) => {
            wrong.push(format!("{path}: no value is allowed here"));
            return;
        }
        Value::Object(schema) => schema,
        other => {
            wrong.push(format!("{path}: not a schema: {other}"));
            return;
        }
    };
    for (keyword, given) in schema {
        if !ANNOTATIONS.contains(&keyword.as_str()) && !CHECKED.contains(&keyword.as_str()) {
            wrong.push(format!("{path}: keyword {keyword} is not checked"));
        }
        // A bound that is no number (draft 4's boolean exclusiveMinimum)
        // is not checked either.
        if BOUNDS.contains(&keyword.as_str()) && !given.is_number() {
            wrong.push(format!("{path}: keyword {keyword} is not checked: {given}"));
        }
    }
    if let Some(reference) = schema.get("$ref") {
        match reference
            .as_str()
            .and_then(|reference| resolved(root, reference))
        {
            Some(target) => at(root, target, value, path, wrong),
            None => wrong.push(format!("{path}: $ref {reference} names nothing")),
        }
    }
    if let Some(kinds) = schema.get("type") {
        let named = match kinds {
            Value::String(kind) => is(kind, value),
            Value::Array(kinds) => kinds
                .iter()
                .filter_map(Value::as_str)
                .any(|kind| is(kind, value)),
            _ => false,
        };
        if !named {
            wrong.push(format!("{path}: {value} is not of type {kinds}"));
            return;
        }
    }
    if let Some(allowed) = schema.get("enum").and_then(Value::as_array)
        && !allowed.iter().any(|each| same(each, value))
    {
        wrong.push(format!("{path}: {value} is not one of {allowed:?}"));
    }
    if let Some(constant) = schema.get("const")
        && !same(constant, value)
    {
        wrong.push(format!("{path}: {value} is not {constant}"));
    }
    if let Some(all) = schema.get("allOf").and_then(Value::as_array) {
        for each in all {
            at(root, each, value, path, wrong);
        }
    }
    if let Some(any) = schema.get("anyOf").and_then(Value::as_array)
        && !any.iter().any(|each| passes(root, each, value))
    {
        wrong.push(format!("{path}: {value} is none of anyOf"));
    }
    if let Some(one) = schema.get("oneOf").and_then(Value::as_array) {
        let matched = one.iter().filter(|each| passes(root, each, value)).count();
        if matched != 1 {
            wrong.push(format!("{path}: {value} is {matched} of oneOf, not one"));
        }
    }
    match value {
        Value::Object(fields) => object(root, schema, fields, path, wrong),
        Value::Array(items) => array(root, schema, items, path, wrong),
        Value::String(text) => {
            let length = u64::try_from(text.chars().count()).unwrap_or(u64::MAX);
            bounded(schema, "minLength", "maxLength", length, path, wrong);
        }
        Value::Number(number) => {
            if let Some(number) = number.as_f64() {
                number_bounds(schema, number, path, wrong);
            }
        }
        _ => {}
    }
}

fn object(
    root: &Value,
    schema: &Map<String, Value>,
    fields: &Map<String, Value>,
    path: &str,
    wrong: &mut Vec<String>,
) {
    if let Some(required) = schema.get("required").and_then(Value::as_array) {
        for name in required.iter().filter_map(Value::as_str) {
            if !fields.contains_key(name) {
                wrong.push(format!("{path}: {name} is required and missing"));
            }
        }
    }
    let properties = schema.get("properties").and_then(Value::as_object);
    for (name, field) in fields {
        let inner = format!("{path}/{name}");
        if let Some(property) = properties.and_then(|properties| properties.get(name)) {
            at(root, property, field, &inner, wrong);
        } else if let Some(extra) = schema.get("additionalProperties") {
            at(root, extra, field, &inner, wrong);
        }
    }
}

fn array(
    root: &Value,
    schema: &Map<String, Value>,
    items: &[Value],
    path: &str,
    wrong: &mut Vec<String>,
) {
    let prefix = schema
        .get("prefixItems")
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice);
    for (index, item) in items.iter().enumerate() {
        let inner = format!("{path}/{index}");
        if let Some(first) = prefix.get(index) {
            at(root, first, item, &inner, wrong);
        } else if let Some(rest) = schema.get("items") {
            at(root, rest, item, &inner, wrong);
        }
    }
    let count = u64::try_from(items.len()).unwrap_or(u64::MAX);
    bounded(schema, "minItems", "maxItems", count, path, wrong);
}

fn bounded(
    schema: &Map<String, Value>,
    least: &str,
    most: &str,
    count: u64,
    path: &str,
    wrong: &mut Vec<String>,
) {
    if let Some(least) = schema.get(least).and_then(Value::as_u64)
        && count < least
    {
        wrong.push(format!("{path}: {count} is under {least}"));
    }
    if let Some(most) = schema.get(most).and_then(Value::as_u64)
        && count > most
    {
        wrong.push(format!("{path}: {count} is over {most}"));
    }
}

fn number_bounds(schema: &Map<String, Value>, number: f64, path: &str, wrong: &mut Vec<String>) {
    let bound = |keyword: &str| schema.get(keyword).and_then(Value::as_f64);
    if bound("minimum").is_some_and(|least| number < least)
        || bound("exclusiveMinimum").is_some_and(|least| number <= least)
        || bound("maximum").is_some_and(|most| number > most)
        || bound("exclusiveMaximum").is_some_and(|most| number >= most)
    {
        wrong.push(format!("{path}: {number} is out of its bounds"));
    }
}

/// Whether two values are equal as JSON Schema has it: numbers by their
/// value, so `1` is `1.0`, as `integer` takes `1.0`; lists and objects by
/// what they hold.
fn same(one: &Value, other: &Value) -> bool {
    match (one, other) {
        (Value::Number(one), Value::Number(other)) => match (one.as_i64(), other.as_i64()) {
            (Some(one), Some(other)) => one == other,
            _ => match (one.as_u64(), other.as_u64()) {
                (Some(one), Some(other)) => one == other,
                _ => one
                    .as_f64()
                    .zip(other.as_f64())
                    .is_some_and(|(one, other)| one == other),
            },
        },
        (Value::Array(one), Value::Array(other)) => {
            one.len() == other.len() && one.iter().zip(other).all(|(one, other)| same(one, other))
        }
        (Value::Object(one), Value::Object(other)) => {
            one.len() == other.len()
                && one
                    .iter()
                    .all(|(name, field)| other.get(name).is_some_and(|each| same(field, each)))
        }
        _ => one == other,
    }
}

/// The schema a `$ref` of `root` names: `#` or a JSON pointer from it.
fn resolved<'a>(root: &'a Value, reference: &str) -> Option<&'a Value> {
    let pointer = reference.strip_prefix('#')?;
    if pointer.is_empty() {
        return Some(root);
    }
    root.pointer(pointer)
}

fn is(kind: &str, value: &Value) -> bool {
    match kind {
        "null" => value.is_null(),
        "boolean" => value.is_boolean(),
        "object" => value.is_object(),
        "array" => value.is_array(),
        "string" => value.is_string(),
        "number" => value.is_number(),
        "integer" => {
            value.is_i64()
                || value.is_u64()
                || value
                    .as_f64()
                    .is_some_and(|number| number.is_finite() && number.fract() == 0.0)
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::check;
    use serde_json::json;

    #[test]
    fn a_value_is_checked_against_what_its_schema_asserts() {
        let schema = json!({
            "type": "object",
            "properties": {
                "of": { "$ref": "#/$defs/Of" },
                "count": { "type": "integer", "minimum": 0 },
                "name": { "type": ["string", "null"] },
                "kind": { "enum": ["a", "b"] },
                "list": { "type": "array", "items": { "type": "string" } }
            },
            "required": ["of", "count"],
            "additionalProperties": false,
            "$defs": {
                "Of": {
                    "type": "object",
                    "properties": { "case": { "type": "string" } },
                    "required": ["case"]
                }
            }
        });
        let good =
            json!({ "of": { "case": "c" }, "count": 2, "name": null, "kind": "a", "list": ["x"] });
        assert_eq!(check(&schema, &good), Ok(()));
        for (bad, says) in [
            (json!({ "count": 1 }), "of is required"),
            (json!({ "of": {}, "count": 1 }), "case is required"),
            (
                json!({ "of": { "case": "c" }, "count": -1 }),
                "out of its bounds",
            ),
            (
                json!({ "of": { "case": "c" }, "count": 1.5 }),
                "not of type",
            ),
            (
                json!({ "of": { "case": "c" }, "count": 1, "kind": "c" }),
                "not one of",
            ),
            (
                json!({ "of": { "case": "c" }, "count": 1, "list": [1] }),
                "/list/0",
            ),
            (
                json!({ "of": { "case": "c" }, "count": 1, "more": 1 }),
                "/more",
            ),
        ] {
            let wrong = check(&schema, &bad).err().unwrap_or_default();
            assert!(
                wrong.iter().any(|each| each.contains(says)),
                "{bad}: {wrong:?}"
            );
        }
    }

    #[test]
    fn enum_and_const_compare_numbers_by_their_value() {
        assert_eq!(check(&json!({ "enum": [1, 2] }), &json!(1.0)), Ok(()));
        assert_eq!(check(&json!({ "const": 2.0 }), &json!(2)), Ok(()));
        assert_eq!(
            check(&json!({ "const": { "a": [1] } }), &json!({ "a": [1.0] })),
            Ok(())
        );
        assert!(check(&json!({ "enum": [1, 2] }), &json!(1.5)).is_err());
        assert!(check(&json!({ "const": [1] }), &json!([1, 1])).is_err());
        assert!(check(&json!({ "const": 1 }), &json!("1")).is_err());
    }

    #[test]
    fn a_keyword_not_checked_is_said_not_passed() {
        let schema = json!({ "type": "string", "pattern": "^a" });
        let wrong = check(&schema, &json!("b")).err().unwrap_or_default();
        assert!(
            wrong.iter().any(|each| each.contains("pattern")),
            "{wrong:?}"
        );
        let schema = json!({ "type": "integer", "minimum": 0, "exclusiveMinimum": true });
        let wrong = check(&schema, &json!(0)).err().unwrap_or_default();
        assert!(
            wrong.iter().any(|each| each.contains("exclusiveMinimum")),
            "{wrong:?}"
        );
    }
}
