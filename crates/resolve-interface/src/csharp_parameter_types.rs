//! `csharp_parameter_types`: the parameter types a C# method declares, as overrides compare them (4fdda779,
//! override-parameters.ts:157-169, :278-301).

use crate::closing_bracket::closing_bracket;
use crate::csharp_parameter_list::csharp_parameter_list;
use crate::normalize_csharp_type::normalize_csharp_type;
use crate::split_parameters::split_parameters;
use crate::top_level_index::top_level_index;
use ::resolve_base_model::context::ResolutionContext;
use ::shared_model::Node;

/// The modifiers written before a parameter's type; `this`, `params` and `scoped` are no part of the type.
const MODIFIERS: [&str; 7] = ["this", "params", "scoped", "ref", "out", "in", "readonly"];

/// The parameter types `method` declares, read from its declaration (`csharp_parameter_list`), each normalized
/// (`normalize_csharp_type`); `None` when the list or one of its parameters can't be read.
pub(crate) fn csharp_parameter_types(
    method: &Node,
    ctx: &dyn ResolutionContext,
) -> Option<Vec<String>> {
    let list = csharp_parameter_list(method, ctx)?;
    split_parameters(&list)
        .into_iter()
        .map(|param| parameter_type(param).map(|t| normalize_csharp_type(&t)))
        .collect()
}

/// A parameter's type as written: past its attributes and the modifiers that are no part of it, keeping `ref`, `out`,
/// `in` and `readonly`, and before its name and default value.
fn parameter_type(param: &str) -> Option<String> {
    let mut p = param.trim();
    while p.starts_with('[') {
        p = p[closing_bracket(p.as_bytes(), 0)? + 1..].trim();
    }
    let b = p.as_bytes();
    let assign = top_level_index(b, |i| {
        b[i] == b'='
            && !i
                .checked_sub(1)
                .is_some_and(|k| matches!(b[k], b'=' | b'!' | b'<' | b'>'))
            && !matches!(b.get(i + 1), Some(b'=' | b'>'))
    });
    let p = assign.map_or(p, |a| p[..a].trim());
    let mut ty = without_name(p)?;
    let mut kept = Vec::new();
    while let Some((word, rest)) = ty.split_once(|c: char| c.is_ascii_whitespace()) {
        if !MODIFIERS.contains(&word) {
            break;
        }
        if !matches!(word, "this" | "params" | "scoped") {
            kept.push(word);
        }
        ty = rest.trim_start();
    }
    (!ty.is_empty()).then(|| kept.into_iter().chain([ty]).collect::<Vec<_>>().join(" "))
}

/// The text before a parameter's trailing name (`@`-prefixed or not), which whitespace must separate from it.
fn without_name(p: &str) -> Option<&str> {
    let word_start = p.len()
        - p.bytes()
            .rev()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == b'_')
            .count();
    if !p
        .as_bytes()
        .get(word_start)
        .is_some_and(|c| c.is_ascii_alphabetic() || *c == b'_')
    {
        return None;
    }
    let before = p[..word_start]
        .strip_suffix('@')
        .unwrap_or(&p[..word_start]);
    let ty = before.trim_end();
    (ty.len() < before.len() && !ty.is_empty()).then_some(ty)
}
