//! `vb_supertypes_of`: the types a VB.NET type's declarations inherit or implement.

use std::sync::LazyLock;

use resolve_base_model::context::ResolutionContext;
use shared_model::{Language, Node};
use regex::Regex;

use resolve_vbnet_source::{VB_TYPE_KINDS, vb_code_lines};
use resolve_vbnet_types::{VbType, read_vb_type, split_vb_args, vb_sited};

/// An attribute standing alone as a statement.
static ATTRIBUTE: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^<.*>$").ok());
/// A type declaration's own head.
static HEAD: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?i)\b(?:Class|Structure|Interface|Module)\s+[A-Za-z_]").ok());
/// A statement starting with the `Inherits` or `Implements` keyword.
static CLAUSE_KEYWORD: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?i)^(?:Inherits|Implements)\b").ok());
/// An `Inherits` or `Implements` clause and what it names.
static CLAUSE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?i)^(Inherits|Implements)\s+(.+)$").ok());

/// The types `t`'s declarations (every VB.NET class, structure or interface part of its qualified name, else `t`
/// itself) inherit or implement, in order: the `Inherits` / `Implements` statements opening each part's body, read
/// from its head line through at most 12 more lines, statements split at a `:` not followed by `=`, blank lines,
/// attributes, directives and the head skipped, stopping at the first other statement. Each is sited at the part's
/// file and start line; an `Implements` one is marked `implemented` (fork `supertypesOf`, vbnet-receivers.ts:519-552).
pub fn vb_supertypes_of(t: &Node, ctx: &dyn ResolutionContext) -> Vec<VbType> {
    let parts: Vec<Node> = ctx
        .get_nodes_by_qualified_name(&t.qualified_name)
        .into_iter()
        .filter(|n| n.language == Language::Vbnet && VB_TYPE_KINDS.contains(&n.kind))
        .collect();
    let parts = if parts.is_empty() { vec![t.clone()] } else { parts };
    let mut supers = Vec::new();
    for part in &parts {
        supers.extend(part_supertypes(part, ctx));
    }
    supers
}

/// The supertypes one declaration part's opening statements name.
fn part_supertypes(part: &Node, ctx: &dyn ResolutionContext) -> Vec<VbType> {
    let mut supers = Vec::new();
    let (Some(attribute), Some(head), Some(keyword), Some(clause)) =
        (ATTRIBUTE.as_ref(), HEAD.as_ref(), CLAUSE_KEYWORD.as_ref(), CLAUSE.as_ref())
    else {
        return supers;
    };
    let lines = vb_code_lines(&part.file_path, ctx);
    let start = part.start_line.saturating_sub(1) as usize;
    let end = lines.len().min(part.start_line as usize + 12).min(part.end_line as usize);
    for line in lines.get(start..end.max(start)).unwrap_or_default() {
        for statement in statements(line) {
            let s = statement.trim();
            if s.is_empty() || attribute.is_match(s) || s.starts_with('#') || (head.is_match(s) && !keyword.is_match(s)) {
                continue;
            }
            let Some(caps) = clause.captures(s) else {
                return supers;
            };
            let implemented = caps[1].eq_ignore_ascii_case("Implements");
            for sup in split_vb_args(&format!("({})", &caps[2]), 0).unwrap_or_default() {
                if let Some(read) = vb_sited(read_vb_type(&sup, 0), &part.file_path, part.start_line) {
                    supers.push(VbType { implemented, ..read });
                }
            }
        }
    }
    supers
}

/// `line` split at each `:` not followed by `=` (the fork's `/:(?!=)/`).
fn statements(line: &str) -> Vec<&str> {
    let bytes = line.as_bytes();
    let mut out = Vec::new();
    let mut from = 0;
    for (i, b) in bytes.iter().enumerate() {
        if *b == b':' && bytes.get(i + 1) != Some(&b'=') {
            out.push(&line[from..i]);
            from = i + 1;
        }
    }
    out.push(&line[from..]);
    out
}
