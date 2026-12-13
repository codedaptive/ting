//! The names a Python parameter list binds.

use std::sync::LazyLock;

use ::regex::Regex;

use super::python_top_level_parts;

/// Fork `^\s*\*{0,2}\s*([A-Za-z_]\w*)` (name-matcher.ts:915), `\w` ASCII as in JavaScript.
static PARAM: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^\s*\*{0,2}\s*([A-Za-z_][A-Za-z0-9_]*)").ok());

/// The names the parameter list `list` binds (fork `pythonParamNames`, name-matcher.ts:913-917): `a`, `*b`,
/// `c: int = 1`, `**d` give `a`, `b`, `c`, `d`; the bare `*` and `/` markers give nothing.
pub fn python_param_names(list: &str) -> Vec<String> {
    let Some(param) = PARAM.as_ref() else {
        return Vec::new();
    };
    python_top_level_parts(list)
        .into_iter()
        .filter_map(|p| Some(param.captures(p)?.get(1)?.as_str().to_string()))
        .collect()
}
