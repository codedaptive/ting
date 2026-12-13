//! `kotlin_file_scope`: a Kotlin file's `package` and what its `import`s bring in, read from its header.

use crate::exact_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use std::collections::HashSet;
use std::sync::{Arc, PoisonError};

/// A Kotlin file's `package` and what its `import`s bring in: whole names, and the packages of star imports.
#[derive(Debug, Default)]
pub struct KotlinFileScope {
    pub pkg: String,
    pub imports: HashSet<String>,
    pub stars: HashSet<String>,
}

/// The file's scope (fork `kotlinFileScope`, name-matcher.ts:9120-9136), read from its text with block comments turned
/// to a space and backticks dropped: the first `package` line's name, and each `import a.b.C` (`as` alias and `;`
/// allowed, a trailing `//` comment too) or `import a.b.*`. An unreadable file has an empty scope. The scope is kept
/// in `memo` per file (fork `KOTLIN_FILE_SCOPES`, :9109), so each file is read once until `memo` is cleared.
pub fn kotlin_file_scope(file: &str, ctx: &dyn ResolutionContext, memo: &ExactNameMemo) -> Arc<KotlinFileScope> {
    if let Some(known) = memo.kotlin_file_scopes.lock().unwrap_or_else(PoisonError::into_inner).get(file) {
        return Arc::clone(known);
    }
    let scope = Arc::new(read_kotlin_file_scope(file, ctx));
    memo.kotlin_file_scopes.lock().unwrap_or_else(PoisonError::into_inner).insert(file.to_owned(), Arc::clone(&scope));
    scope
}

/// The file's scope as its text gives it now.
fn read_kotlin_file_scope(file: &str, ctx: &dyn ResolutionContext) -> KotlinFileScope {
    let text = drop_block_comments(&ctx.read_file(file).unwrap_or_default()).replace('`', "");
    let mut scope = KotlinFileScope { pkg: package_of(&text).unwrap_or_default(), ..KotlinFileScope::default() };
    for (path, star) in text.split('\n').filter_map(import_of) {
        let into = if star { &mut scope.stars } else { &mut scope.imports };
        into.insert(path.to_string());
    }
    scope
}

/// Each closed `/* … */` replaced by one space; an unclosed `/*` is left as written.
fn drop_block_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find("/*") {
        let Some(close) = rest[open + 2..].find("*/") else { break };
        out.push_str(&rest[..open]);
        out.push(' ');
        rest = &rest[open + 2 + close + 2..];
    }
    out.push_str(rest);
    out
}

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// The leading run of word characters and dots, and what follows it.
fn dotted_run(s: &str) -> (&str, &str) {
    let end = s.find(|c: char| !(is_word(c) || c == '.')).unwrap_or(s.len());
    s.split_at(end)
}

/// The fork's `/^\s*package\s+([\w.]+)/m`: the first line start from which, past any whitespace, `package`, more
/// whitespace and a dotted name follow.
fn package_of(text: &str) -> Option<String> {
    std::iter::once(0).chain(text.match_indices('\n').map(|(i, _)| i + 1)).find_map(|at| {
        let after = text[at..].trim_start().strip_prefix("package")?;
        let name = after.trim_start();
        let (run, _) = dotted_run(name);
        (name.len() < after.len() && !run.is_empty()).then(|| run.to_string())
    })
}

/// The fork's `/^\s*import\s+([\w.]+?)(\.\*)?(?:\s+as\s+\w+)?\s*;?\s*(?:\/\/.*)?$/m` on one line: the imported path
/// and whether it was a star import.
fn import_of(line: &str) -> Option<(&str, bool)> {
    let after = line.trim_start().strip_prefix("import")?;
    let body = after.trim_start();
    if body.len() == after.len() {
        return None;
    }
    let (run, rest) = dotted_run(body);
    let (path, star, rest) = match (rest.strip_prefix('*'), run.strip_suffix('.')) {
        (Some(rest), Some(path)) if !path.is_empty() => (path, true, rest),
        _ => (run, false, rest),
    };
    (!path.is_empty() && is_import_tail(rest)).then_some((path, star))
}

/// What may follow an import's path: an optional `as Alias` after whitespace, whitespace, an optional `;`,
/// whitespace and an optional `//` comment, to the line's end.
fn is_import_tail(rest: &str) -> bool {
    let trimmed = rest.trim_start();
    let rest = match trimmed.strip_prefix("as") {
        Some(alias) if trimmed.len() < rest.len() && alias.trim_start().len() < alias.len() => {
            let name = alias.trim_start();
            let end = name.find(|c: char| !is_word(c)).unwrap_or(name.len());
            if end == 0 {
                return false;
            }
            &name[end..]
        }
        _ => rest,
    };
    let rest = rest.trim_start();
    let rest = rest.strip_prefix(';').unwrap_or(rest).trim_start();
    rest.is_empty() || rest.starts_with("//")
}
