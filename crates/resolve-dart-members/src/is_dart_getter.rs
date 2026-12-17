//! `is_dart_getter`: is a Dart member a getter?

use std::sync::PoisonError;
use crate::accessor_tails::accessor_tails;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_text::is_js_word_char;
use resolve_base_text::rust_byte_column;
use shared_model::{Language, Node, NodeKind};
use shared_text::is_js_whitespace as is_js_space;

/// Whether the Dart method `n` is a getter, declared `get <name>`: a method its readers run (fork `isDartGetter`,
/// `name-matcher.ts:6263-6275`). Read from its declaration line from its column (UTF-16 units, as the fork's string
/// slice counts), joined with a space to the next line for a return type that wraps (`String\n  get title`). Kept in
/// `memo` per node id until `DartMemo::clear`; the file is read through `memo` with the chain memo's lock released.
pub fn is_dart_getter(n: &Node, ctx: &dyn ResolutionContext, memo: &ExactNameMemo) -> bool {
    if n.language != Language::Dart || n.kind != NodeKind::Method {
        return false;
    }
    if let Some(&known) = memo.dart.chain.lock().unwrap_or_else(PoisonError::into_inner).getters.get(&n.id) {
        return known;
    }
    let file = memo.file(ctx, &n.file_path);
    let lines = file.as_ref().map_or(&[][..], |file| &file.lines[..]);
    let line = (n.start_line as usize).checked_sub(1).and_then(|at| lines.get(at)).map_or("", String::as_str);
    let next = lines.get(n.start_line as usize).map_or("", String::as_str);
    let head = format!("{} {next}", &line[rust_byte_column(line, n.start_column)..]);
    let getter = accessor_tails(&head, "get", &n.name)
        .any(|rest| !rest.starts_with(is_js_word_char));
    memo.dart.chain.lock().unwrap_or_else(PoisonError::into_inner).getters.insert(n.id.clone(), getter);
    getter
}

/// Whether the Dart method `n` is a setter, declared `set <name>(…)`: no call or read runs it (fork `isDartSetter`,
/// `name-matcher.ts:6280-6290`). Read from its declaration line from its column (UTF-16 units, as the fork's string
/// slice counts). Kept in `memo` per node id until `DartMemo::clear`; the file is read through `memo` with the chain
/// memo's lock released.
pub fn is_dart_setter(n: &Node, ctx: &dyn ResolutionContext, memo: &ExactNameMemo) -> bool {
    if n.language != Language::Dart || n.kind != NodeKind::Method {
        return false;
    }
    if let Some(&known) = memo.dart.chain.lock().unwrap_or_else(PoisonError::into_inner).setters.get(&n.id) {
        return known;
    }
    let file = memo.file(ctx, &n.file_path);
    let line = file
        .as_ref()
        .and_then(|file| (n.start_line as usize).checked_sub(1).and_then(|at| file.lines.get(at)))
        .map_or("", String::as_str);
    let head = &line[rust_byte_column(line, n.start_column)..];
    let setter = accessor_tails(head, "set", &n.name).any(|rest| rest.trim_start_matches(is_js_space).starts_with('('));
    memo.dart.chain.lock().unwrap_or_else(PoisonError::into_inner).setters.insert(n.id.clone(), setter);
    setter
}
