//! `objc_class_files`: the files declaring an Objective-C class, as a call in one file sees them.

use regex::Regex;

use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_model::context::file_lines;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;
use shared_model::NodeKind;

/// Whether `line` declares the class itself (fork `@interface\s+Name\b(?!\s*\()`, name-matcher.ts:8605): an
/// `@interface` head that is no category's or class extension's `(…)`.
fn declares_itself(own: &Regex, line: &str) -> bool {
    own.find_iter(line)
        .any(|m| !line[m.end()..].trim_start().starts_with('('))
}

/// The files declaring the Objective-C class `name`, the calling file first (fork `objcClassFiles`,
/// name-matcher.ts:8589-8616), each once in node order. When more than one file declares the class itself (an
/// `@interface Name` within a class node's lines), they are namesakes in separate targets, like each SDWebImage demo
/// app's `ViewController`, and only the files in the calling file's own directory (not a subdirectory of it) are the
/// ones the call means. The fork keeps the answer in a per-context memo (`OBJC_CLASS_FILES`), a cache only: this
/// reads the files on every call.
pub(crate) fn objc_class_files(name: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Vec<String> {
    let dir = &r.file_path[..r.file_path.rfind('/').map_or(0, |cut| cut + 1)];
    let decls: Vec<_> = ctx
        .get_nodes_by_name(name)
        .into_iter()
        .filter(|n| n.kind == NodeKind::Class && n.language == Language::Objc)
        .collect();
    let Some(own) = cached_regex(&format!(r"@interface\s+{}(?-u:\b)", regex::escape(name))) else {
        return Vec::new();
    };
    let mut primary: Vec<&str> = Vec::new();
    for decl in &decls {
        let lines = file_lines(ctx, &decl.file_path).unwrap_or_default();
        let from = usize::try_from(decl.start_line).unwrap_or(0).saturating_sub(1);
        let to = usize::try_from(decl.end_line).unwrap_or(0).min(lines.len());
        let span = lines.get(from..to).unwrap_or_default();
        if span.iter().any(|l| declares_itself(&own, l)) && !primary.contains(&decl.file_path.as_str()) {
            primary.push(&decl.file_path);
        }
    }
    let in_dir = |file: &str| file.strip_prefix(dir).is_some_and(|rest| !rest.contains('/'));
    let mut files: Vec<String> = Vec::new();
    for decl in &decls {
        if !files.contains(&decl.file_path) && (primary.len() < 2 || in_dir(&decl.file_path)) {
            files.push(decl.file_path.clone());
        }
    }
    files.sort_by_key(|file| *file != r.file_path);
    files
}
