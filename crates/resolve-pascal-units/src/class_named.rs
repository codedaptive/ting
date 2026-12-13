//! `class_named`: the class a Pascal type name names, seen from a file.

use std::sync::OnceLock;

use resolve_base_model::context::{file_lines, ResolutionContext};
use shared_model::{Node, NodeKind};
use regex::Regex;

use resolve_pascal_routines::{is_class_kind, line_text};
use resolve_pascal_outline::{PascalMemo, longest_declaration, pascal_named};
use crate::own_unit_files::own_unit_files;
use crate::used_unit_files::used_unit_files;

/// How many type aliases deep a class is followed (pascal-scope.ts:1024).
const MAX_ALIAS_DEPTH: u32 = 4;

fn line_comment_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"//.*$|\{[^}]*\}").expect("literal regex"))
}

fn alias_target_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?i)=\s*(?:\^|class\s+of\b)?\s*([A-Za-z_][\w.]*)\s*;").expect("literal regex"))
}

/// The class (or record or interface) the last dotted part of `type_name` names, as `from_file` sees it (the fork's
/// `classNamed`, pascal-scope.ts:1001-1037): declared in the unit's own files, else in the unit used last, else in
/// the one file that declares it; the longest such declaration. With none, a type alias of the name stands for the
/// class it names on its line, and so do a pointer type and a class reference type (`PVirtualNode =
/// ^TVirtualNode;`, `TSynLogClass = class of TSynLog;`), followed while `depth` is under four. Call with depth 0.
pub fn class_named(
    type_name: &str,
    from_file: &str,
    depth: u32,
    ctx: &dyn ResolutionContext,
    memo: &PascalMemo,
) -> Option<Node> {
    let simple = type_name.rsplit('.').next().unwrap_or(type_name).to_lowercase();
    let key = format!("{from_file}|{simple}");
    let hit = memo.class_by_name.borrow().get(&key).cloned();
    if let Some(hit) = hit {
        return hit;
    }
    let named = pascal_named(&simple, ctx, memo);
    let mut cls = longest_declaration(visible(named, is_class_kind, from_file, ctx, memo)).cloned();
    if cls.is_none() && depth < MAX_ALIAS_DEPTH {
        for alias in visible(named, |k| k == NodeKind::TypeAlias, from_file, ctx, memo) {
            let lines = file_lines(ctx, &alias.file_path).unwrap_or_default();
            let line = line_comment_re().replace_all(line_text(&lines, alias.start_line), "");
            let Some(target) = alias_target_re().captures(&line).map(|c| c[1].to_string()) else {
                continue;
            };
            cls = class_named(&target, &alias.file_path, depth + 1, ctx, memo);
            if cls.is_some() {
                break;
            }
        }
    }
    memo.class_by_name.borrow_mut().insert(key, cls.clone());
    cls
}

/// The nodes of the kinds `kinds` accepts that `from_file` sees: those of the first of its own unit files that has
/// any, else of the used unit nearest the end of its `uses`, else all of them when one file holds them all.
fn visible<'a>(
    named: &'a [Node],
    kinds: fn(NodeKind) -> bool,
    from_file: &str,
    ctx: &dyn ResolutionContext,
    memo: &PascalMemo,
) -> Vec<&'a Node> {
    let candidates: Vec<&Node> = named.iter().filter(|n| kinds(n.kind)).collect();
    let Some(first) = candidates.first() else {
        return candidates;
    };
    let in_file = |file: &String| -> Vec<&'a Node> {
        candidates.iter().copied().filter(|n| &n.file_path == file).collect()
    };
    let seen = own_unit_files(from_file, ctx, memo).iter().map(in_file).find(|there| !there.is_empty()).or_else(|| {
        used_unit_files(from_file, ctx, memo).iter().rev().map(in_file).find(|there| !there.is_empty())
    });
    if let Some(there) = seen {
        return there;
    }
    if candidates.iter().all(|n| n.file_path == first.file_path) {
        candidates
    } else {
        Vec::new()
    }
}
