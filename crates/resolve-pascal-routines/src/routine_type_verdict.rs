//! `routine_type_verdict`: whether a written Pascal type is a routine's.

use std::collections::HashMap;
use std::sync::OnceLock;

use resolve_base_model::context::{file_lines, ResolutionContext};
use shared_model::{Node, NodeKind};
use regex::Regex;

use resolve_pascal_outline::{PascalMemo, blank_pascal_comments, pascal_name_index, pascal_named};
use crate::is_class_kind::is_class_kind;

/// How many aliases deep a type name is followed (pascal-scope.ts:1147).
const MAX_ALIAS_DEPTH: u32 = 3;
/// How many lines from its first a type declaration is read for the text after its `=` (pascal-scope.ts:1203).
const ALIAS_LINES: usize = 3;

/// The RTL's routine types whose names don't say so, lowercased (the fork's `RTL_PROCEDURAL_TYPES`,
/// pascal-scope.ts:67-73).
const RTL_PROCEDURAL_TYPES: [&str; 7] =
    ["tproc", "tfunc", "tpredicate", "tcomparison", "tthreadprocedure", "tlistsortcompare", "tstringlistsortcompare"];

/// The System unit's value types, lowercased, which hold no routine (the fork's `SYSTEM_VALUE_TYPES`,
/// pascal-scope.ts:1156-1163).
const SYSTEM_VALUE_TYPES: [&str; 48] = [
    "boolean", "bytebool", "wordbool", "longbool", "integer", "cardinal", "shortint", "smallint", "longint",
    "longword", "int8", "int16", "int32", "int64", "uint8", "uint16", "uint32", "uint64", "byte", "word", "dword",
    "nativeint", "nativeuint", "single", "double", "extended", "real", "currency", "comp", "char", "ansichar",
    "widechar", "string", "ansistring", "widestring", "unicodestring", "shortstring", "rawbytestring", "utf8string",
    "pchar", "pansichar", "pwidechar", "pointer", "variant", "olevariant", "tdatetime", "tdate", "ttime",
];

/// A routine type written out: `procedure(...) of object`, `function: T`, `reference to procedure` (the fork's
/// `PROCEDURAL_TYPE`, pascal-scope.ts:1211-1212).
fn procedural_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?i)^(?:reference\s+to\s+)?(?:procedure|function)\b").expect("literal regex"))
}

fn type_name_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?i)^(?:type\s+)?([A-Za-z_][\w.]*)").expect("literal regex"))
}

/// The names Delphi gives its routine types (`TNotifyEvent`, `TWndMethod`), lowercased (pascal-scope.ts:1150).
fn rtl_named_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^t\w*(?:event|proc|method|callback)$").expect("literal regex"))
}

/// Whether `text`, a written type, is a routine's (the fork's `routineTypeVerdict`, pascal-scope.ts:1138-1154):
/// `Some(true)` when written out as one, or named by a project type alias whose text after `=` is one (followed
/// while `depth` is at most three), `Some(false)` for any other type the project declares; for a name the project
/// does not declare as a type, `Some(true)` when the RTL's names say it is one, `Some(false)` for one of the System
/// unit's value types, else `None`. `None` too for text that names no type (`array of TFoo` is read as `array`).
/// Call with depth 0.
pub fn routine_type_verdict(text: &str, depth: u32, ctx: &dyn ResolutionContext, memo: &PascalMemo) -> Option<bool> {
    if procedural_re().is_match(text) {
        return Some(true);
    }
    let written = type_name_re().captures(text)?;
    let type_name = written[1].rsplit('.').next().unwrap_or_default().to_lowercase();
    if type_name.is_empty() || depth > MAX_ALIAS_DEPTH {
        return None;
    }
    let types = types_named(&type_name, ctx, memo);
    if types.is_empty() {
        if RTL_PROCEDURAL_TYPES.contains(&type_name.as_str()) || rtl_named_re().is_match(&type_name) {
            return Some(true);
        }
        return SYSTEM_VALUE_TYPES.contains(&type_name.as_str()).then_some(false);
    }
    Some(types.iter().any(|t| {
        t.kind == NodeKind::TypeAlias
            && routine_type_verdict(&aliased_type_text(t, ctx), depth + 1, ctx, memo) == Some(true)
    }))
}

/// The project's Pascal types `lower` names, generic ones by the name before their parameters (`TSetParams<T: class>`
/// for `tsetparams`) (the fork's `typesNamed`, pascal-scope.ts:1165-1194).
fn types_named<'m>(lower: &str, ctx: &dyn ResolutionContext, memo: &'m PascalMemo) -> Vec<&'m Node> {
    let is_type = |n: &Node| n.kind == NodeKind::TypeAlias || is_class_kind(n.kind);
    let generic = memo.generic_types.get_or_init(|| {
        let mut generic: HashMap<String, Vec<Node>> = HashMap::new();
        for n in pascal_name_index(ctx, memo).values().flatten().filter(|n| is_type(n)) {
            if let Some(open) = n.name.find('<').filter(|&open| open > 0) {
                generic.entry(n.name[..open].trim().to_lowercase()).or_default().push(n.clone());
            }
        }
        generic
    });
    pascal_named(lower, ctx, memo).iter().filter(|n| is_type(n)).chain(generic.get(lower).into_iter().flatten()).collect()
}

/// What a type declaration says after its `=`, which may start on the next line (`procedure(...) of object` for
/// `TOnHelper =` above it), comments blanked; `""` when nothing follows within three lines (the fork's
/// `aliasedTypeText`, pascal-scope.ts:1196-1209).
fn aliased_type_text(alias: &Node, ctx: &dyn ResolutionContext) -> String {
    let lines = file_lines(ctx, &alias.file_path).unwrap_or_default();
    let start = usize::try_from(alias.start_line.saturating_sub(1)).unwrap_or(usize::MAX);
    let mut text = String::new();
    for line in lines.iter().skip(start).take(ALIAS_LINES) {
        text.push(' ');
        text.push_str(&blank_pascal_comments(line));
        if let Some(eq) = text.find('=') {
            let aliased = text[eq + 1..].trim();
            if !aliased.is_empty() {
                return aliased.to_string();
            }
        }
    }
    String::new()
}
