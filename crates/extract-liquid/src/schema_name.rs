//! `schema_name`: the name the fork's `extractSchema` gives a `{% schema %}` block.

use ::source_files::liquid::json::js_truthy;
use ::source_files::liquid::json::js_value_string;
use ::source_files::liquid::json::parse_json;
use ::source_files::liquid::json::JsonKind;
use ::source_files::liquid::json::JsonValue;

/// The name of the schema whose body is `content`, as the fork reads it with `JSON.parse`: the root object's `name`
/// (the last one when the key repeats, as `JSON.parse` keeps) when it is a non-empty string; for a translation object
/// its `en` when truthy, else its first value in JavaScript's property order (`object_values_first`) when truthy;
/// for an array its first element when truthy. A picked value that is not a string is written as a template literal
/// writes it (`js_value_string`). `schema` when the body is not strict JSON, the root is not an object, or no name is
/// found.
pub(crate) fn schema_name(content: &[u16]) -> String {
    let fallback = || "schema".to_string();
    let Some(values) = parse_json(content, false) else { return fallback() };
    let Some(root) = values.last() else { return fallback() };
    let Some(name) = last_property(root, "name").filter(|&at| js_truthy(&values[at])) else { return fallback() };
    let picked = match &values[name].kind {
        JsonKind::String(text) => return String::from_utf16_lossy(text),
        JsonKind::Object(props) => last_property(&values[name], "en")
            .filter(|&at| js_truthy(&values[at]))
            .or_else(|| object_values_first(props).filter(|&at| js_truthy(&values[at]))),
        JsonKind::Array(items) => items.first().copied().filter(|&at| js_truthy(&values[at])),
        _ => None,
    };
    picked.map_or_else(fallback, |at| js_value_string(&values, at))
}

/// The value of `key` in the object `value` as `JSON.parse` keeps it (the last of repeated keys), or None.
fn last_property(value: &JsonValue, key: &str) -> Option<usize> {
    let JsonKind::Object(props) = &value.kind else { return None };
    let key: Vec<u16> = key.encode_utf16().collect();
    props.iter().rev().find(|(k, _)| *k == key).map(|(_, at)| *at)
}

/// `Object.values(object)[0]` for the object with `props` as `JSON.parse` builds it: keys in the order first written
/// (a repeated key keeps its first place and its last value), except that array-index keys (`0` to `4294967294`
/// written without a leading zero) come first, smallest first.
fn object_values_first(props: &[(Vec<u16>, usize)]) -> Option<usize> {
    let array_index = |key: &[u16]| -> Option<u64> {
        let text = String::from_utf16(key).ok()?;
        let n: u64 = text.parse().ok()?;
        (n < u64::from(u32::MAX) && n.to_string() == text).then_some(n)
    };
    let indexed = props.iter().filter_map(|(k, _)| array_index(k).map(|n| (n, k)));
    let first_key = indexed.min_by_key(|(n, _)| *n).map(|(_, k)| k);
    let key = first_key.or_else(|| props.first().map(|(k, _)| k))?;
    props.iter().rev().find(|(k, _)| k == key).map(|(_, at)| *at)
}
