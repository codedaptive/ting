//! `vb_type_parameters_of`: the type parameters a VB.NET declaration's head names.

use std::sync::LazyLock;

use resolve_base_model::context::ResolutionContext;
use shared_model::Node;
use regex::Regex;

use resolve_vbnet_source::vb_code_lines;
use resolve_vbnet_types::{VbType, read_vb_type, split_vb_args, vb_sited};

/// What the fork's head pattern looks ahead for: `(Of` after the name.
static OF_AHEAD: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"(?i)^\(\s*Of\b").ok());
/// One parameter: `Of T`, `In T`, `Out T As {New, Entity}`; `[0-9A-Za-z_]` is the fork's ASCII `\w`.
static PARAM: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"(?i)^(?:Of\s+)?(?:In\s+|Out\s+)?([A-Za-z_][0-9A-Za-z_]*)(?:\s+As\s+(.+))?$").ok()
});
/// A constraint that names no type.
static NOT_A_TYPE: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"(?i)^(?:New|Class|Structure)$").ok());

/// The type parameters `n`'s head names (`Class Repo(Of T As Entity)`), read from the code of its head line and the
/// two after it joined by spaces, in declaration order, each lowercased with its first type constraint sited at `n`'s
/// file and start line, `None` when it has none (`New`, `Class` and `Structure` are not types); a repeated name keeps
/// its first place and its last constraint (fork `typeParametersOf` and `readTypeParameters`,
/// vbnet-receivers.ts:1071-1097).
pub fn vb_type_parameters_of(n: &Node, ctx: &dyn ResolutionContext) -> Vec<(String, Option<VbType>)> {
    let mut params: Vec<(String, Option<VbType>)> = Vec::new();
    let (Some(param), Some(not_a_type)) = (PARAM.as_ref(), NOT_A_TYPE.as_ref()) else {
        return params;
    };
    let lines = vb_code_lines(&n.file_path, ctx);
    let start = (n.start_line.saturating_sub(1) as usize).min(lines.len());
    let code = lines[start..(start + 3).min(lines.len())].join(" ");
    let Some(open) = list_open(&code, &n.name) else {
        return params;
    };
    for p in split_vb_args(&code, open).unwrap_or_default() {
        let Some(caps) = param.captures(&p) else {
            continue;
        };
        let written = caps.get(2).map_or("", |m| m.as_str());
        let written = written.strip_prefix('{').unwrap_or(written);
        let written = written.strip_suffix('}').unwrap_or(written);
        let constraint = written
            .split(',')
            .map(str::trim)
            .find(|c| !c.is_empty() && !not_a_type.is_match(c))
            .and_then(|c| vb_sited(read_vb_type(c, 0), &n.file_path, n.start_line));
        let name = caps[1].to_lowercase();
        match params.iter_mut().find(|(seen, _)| *seen == name) {
            Some(entry) => entry.1 = constraint,
            None => params.push((name, constraint)),
        }
    }
    params
}

/// The byte offset of the `(` of the `(Of` list after the first `Class|Structure|Interface|Module|Function|Sub <name>`
/// in `code` that one follows: each match the look-ahead rejects is retried one byte on, as the JS regex engine does.
fn list_open(code: &str, name: &str) -> Option<usize> {
    let head = Regex::new(&format!(
        r"(?i)\b(?:Class|Structure|Interface|Module|Function|Sub)\s+{}\s*",
        regex::escape(name)
    ))
    .ok()?;
    let ahead = OF_AHEAD.as_ref()?;
    let mut from = 0;
    while let Some(m) = head.find_at(code, from) {
        if ahead.is_match(&code[m.end()..]) {
            return Some(m.end());
        }
        from = m.start() + 1;
    }
    None
}
