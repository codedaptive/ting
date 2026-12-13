//! `go_type_param_list`: the type parameters a Go `[…]` list declares.

use std::collections::HashMap;
use std::sync::LazyLock;

use regex::Regex;

use crate::go_split_top_level::go_split_top_level;

/// One part of the list: a name, then its constraint, if written (fork line 27765).
static PARAM: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?s)^\s*([A-Za-z_][A-Za-z0-9_]*)\s*(.*?)\s*$").ok());

/// Each type parameter the list text `inner` declares, with its constraint as written: `T any`,
/// `K comparable, V Validator`, `A, B Number` (both are `Number`s); a name no constraint follows has `""` (fork
/// `goTypeParamList`, `src/resolution/name-matcher.ts:27756-27774`).
pub fn go_type_param_list(inner: &str) -> HashMap<String, String> {
    let mut params = HashMap::new();
    let mut pending = Vec::new();
    for part in go_split_top_level(inner, ",") {
        let Some(found) = PARAM.as_ref().and_then(|re| re.captures(part)) else { continue };
        let (Some(name), Some(constraint)) = (found.get(1), found.get(2)) else { continue };
        pending.push(name.as_str().to_string());
        if constraint.as_str().is_empty() {
            continue;
        }
        for name in pending.drain(..) {
            params.insert(name, constraint.as_str().to_string());
        }
    }
    for name in pending {
        params.insert(name, String::new());
    }
    params
}
