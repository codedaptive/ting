//! `parse_json`: a whole JSON text, read as the fork reads Shopify theme JSON (npm `jsonc-parser`'s `parseTree`
//! with `allowTrailingComma`, any error discarding the tree) or a schema block (`JSON.parse`).

use super::{next_json_token, JsonToken};
use source_data::{JsonKind, JsonValue};

/// A container still open: its offset, and its children so far (an object's with the key of the value to come).
enum Open {
    Object(usize, Vec<(Vec<u16>, usize)>, Vec<u16>),
    Array(usize, Vec<usize>),
}

/// Every value of `units` read as one JSON value, children before their container, so the root is the last; None
/// when the text is not exactly one value or anything in it fails. With `jsonc` set, comments (`next_json_token`)
/// and a comma before a closing `}` or `]` are allowed, as the fork's `parseTree` options allow them; without it,
/// neither is (`JSON.parse`). A missing comma, a missing colon, a key that is not a string, an empty text and text
/// after the value all fail, as they are errors to both readers. Reads with its own stack, so no nesting depth
/// overflows it.
pub fn parse_json(units: &[u16], jsonc: bool) -> Option<Vec<JsonValue>> {
    let mut values: Vec<JsonValue> = Vec::new();
    let mut open: Vec<Open> = Vec::new();
    let next = |pos: usize| next_json_token(units, pos, jsonc);
    let (mut token, mut start, mut pos) = next(0)?;
    loop {
        // A value starts at `token`.
        let kind = match token {
            JsonToken::OpenBrace => {
                let (key, after_colon) = match next(pos)? {
                    (JsonToken::CloseBrace, _, end) => {
                        pos = end;
                        (None, 0)
                    }
                    (JsonToken::String(key), _, end) => (Some(key), colon_end(units, end, jsonc)?),
                    _ => return None,
                };
                match key {
                    Some(key) => {
                        open.push(Open::Object(start, Vec::new(), key));
                        (token, start, pos) = next(after_colon)?;
                        continue;
                    }
                    None => JsonKind::Object(Vec::new()),
                }
            }
            JsonToken::OpenBracket => match next(pos)? {
                (JsonToken::CloseBracket, _, end) => {
                    pos = end;
                    JsonKind::Array(Vec::new())
                }
                first => {
                    open.push(Open::Array(start, Vec::new()));
                    (token, start, pos) = first;
                    continue;
                }
            },
            JsonToken::String(text) => JsonKind::String(text),
            JsonToken::Number(text) => JsonKind::Number(text),
            JsonToken::True => JsonKind::Bool(true),
            JsonToken::False => JsonKind::Bool(false),
            JsonToken::Null => JsonKind::Null,
            _ => return None,
        };
        values.push(JsonValue { offset: start, kind });
        // A value just ended: hand it to its container, then close every container that ends after it.
        loop {
            let child = values.len() - 1;
            let Some(container) = open.last_mut() else {
                return (next(pos)?.0 == JsonToken::End).then_some(values);
            };
            match container {
                Open::Object(_, props, key) => props.push((std::mem::take(key), child)),
                Open::Array(_, items) => items.push(child),
            }
            let (mut after, _, mut end) = next(pos)?;
            if after == JsonToken::Comma {
                let after_start;
                (after, after_start, end) = next(end)?;
                let closes = matches!(
                    (&*container, &after),
                    (Open::Object(..), JsonToken::CloseBrace) | (Open::Array(..), JsonToken::CloseBracket)
                );
                if !(jsonc && closes) {
                    match (container, after) {
                        (Open::Object(_, _, key), JsonToken::String(next_key)) => {
                            *key = next_key;
                            (token, start, pos) = next(colon_end(units, end, jsonc)?)?;
                        }
                        (Open::Array(..), first) => (token, start, pos) = (first, after_start, end),
                        _ => return None,
                    }
                    break;
                }
            }
            pos = end;
            let value = match (open.pop(), after) {
                (Some(Open::Object(offset, props, _)), JsonToken::CloseBrace) => JsonValue {
                    offset,
                    kind: JsonKind::Object(props),
                },
                (Some(Open::Array(offset, items)), JsonToken::CloseBracket) => JsonValue {
                    offset,
                    kind: JsonKind::Array(items),
                },
                _ => return None,
            };
            values.push(value);
        }
    }
}

/// The end of the `:` that must follow a key ending at `pos`, or None.
fn colon_end(units: &[u16], pos: usize, jsonc: bool) -> Option<usize> {
    match next_json_token(units, pos, jsonc)? {
        (JsonToken::Colon, _, end) => Some(end),
        _ => None,
    }
}
