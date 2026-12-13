//! `scala_supertypes_of`: the simple names a Scala type extends or mixes in.

use std::sync::LazyLock;

use regex::Regex;

use crate::scala_type_kinds::SCALA_TYPE_KINDS;
use resolve_base_model::context::file_lines;
use resolve_base_model::context::ResolutionContext;
use shared_model::Language;

/// The `extends` clause of a flattened declaration head.
static EXTENDS: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"(?-u:\b)extends(?-u:\b)(.*)$").ok());
/// One (dotted) type name in the clause.
static TYPE_NAME: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"[A-Za-z_][0-9A-Za-z_.]*").ok());

/// A declaration's head with type and value arguments dropped, up to its body (`{`) or definition (`=`).
fn flat_head(text: &str) -> String {
    let mut depth = 0u32;
    let mut flat = String::new();
    for ch in text.chars() {
        match ch {
            '[' | '(' => depth += 1,
            ']' | ')' => depth = depth.saturating_sub(1),
            '{' | '=' if depth == 0 => break,
            _ if depth == 0 => flat.push(ch),
            _ => {}
        }
    }
    flat
}

/// The simple names every Scala declaration of `type_name` extends or mixes in, in order (fork `scalaSupertypesOf`,
/// `name-matcher.ts:7829-7857`): its head is read from its first line and the 12 after it, `with` and `derives`
/// dropped, and `type_name` itself never listed. Repeats are kept.
pub fn scala_supertypes_of(type_name: &str, ctx: &dyn ResolutionContext) -> Vec<String> {
    let (Some(extends), Some(type_name_re)) = (EXTENDS.as_ref(), TYPE_NAME.as_ref()) else {
        return Vec::new();
    };
    let mut names = Vec::new();
    for decl in ctx.get_nodes_by_name(type_name) {
        if decl.language != Language::Scala || !SCALA_TYPE_KINDS.contains(&decl.kind) {
            continue;
        }
        let from = decl.start_line.saturating_sub(1) as usize;
        let text = file_lines(ctx, &decl.file_path)
            .unwrap_or_default()
            .iter()
            .skip(from)
            .take(13)
            .cloned()
            .collect::<Vec<_>>()
            .join(" ");
        let flat = flat_head(&text);
        let Some(clause) = extends.captures(&flat).and_then(|c| c.get(1)) else {
            continue;
        };
        for m in type_name_re.find_iter(clause.as_str()) {
            let simple = m.as_str().rsplit('.').next().unwrap_or_default();
            if simple != "with" && simple != "derives" && simple != type_name {
                names.push(simple.to_owned());
            }
        }
    }
    names
}
