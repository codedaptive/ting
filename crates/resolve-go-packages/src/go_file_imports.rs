//! `go_file_imports`: the names a Go file's imports bind.

use std::collections::HashSet;
use std::sync::LazyLock;

use regex::Regex;
use ::strip_comments::strip_comments::{strip_comments_for_regex, CommentLang};

use crate::go_import::GoImport;

// Compile errors yield no match: the file then has no imports.
// `import "path"` or `import name "path"`.
static SINGLE: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| {
    Regex::new(r#"(?-u:\b)import\s+(?:([A-Za-z_][A-Za-z0-9_]*)[ \t]*)?["']([^"']+)["']"#)
});
// `import ( ... )`, its specs captured.
static BLOCK: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"(?-u:\b)import\s*\(\s*([^)]+)\s*\)"));
// One spec of a block: an optional name (or `.`) and the path.
static SPEC: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r#"(?:([A-Za-z_][A-Za-z0-9_]*|\.)[ \t]*)?["']([^"']+)["']"#));
// A line opening another top-level declaration, which ends the imports.
static DECLARATION: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"(?m)^(?:func|type|var|const)(?-u:\b)"));
// The leading identifier characters of a path element.
static IDENTIFIER: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"^[\p{L}\p{Nd}_]*"));

/// An import spec as written: its name (`None` when unaliased, `.` for a dot import) and its path.
type Spec = (Option<String>, String);

/// The names `content`'s imports bind, in the fork's order (fork `src/resolution/import-resolver.ts:2326-2375`,
/// `extractGoImports`): each import's alias, else its path's last element, dropping an unaliased import's name that
/// another import is given explicitly; a dot import in an import block is listed under its last element, while a
/// single-line `import . "path"` binds nothing (`import-resolver.ts:2334` takes only an identifier as the name, `:2343`
/// also accepts `.`); then the names goimports assumes (`assumed_imports`). Only the text before the first other
/// top-level declaration is read, with its comments blanked.
pub(crate) fn go_file_imports(content: &str) -> Vec<GoImport> {
    let specs = go_import_specs(&strip_comments_for_regex(&content[..go_imports_end(content)], CommentLang::Go));
    let explicit: HashSet<&str> =
        specs.iter().filter_map(|(name, _)| name.as_deref()).filter(|n| *n != "." && *n != "_").collect();
    let mut mappings: Vec<GoImport> = specs
        .iter()
        .filter_map(|(name, source)| {
            let named = name.as_deref().filter(|n| *n != ".");
            let local_name = named.unwrap_or_else(|| source.rsplit('/').next().unwrap_or(source));
            (named.is_some() || !explicit.contains(local_name))
                .then(|| GoImport { local_name: local_name.to_string(), source: source.clone() })
        })
        .collect();
    let bound: HashSet<String> = mappings.iter().map(|m| m.local_name.clone()).collect();
    mappings.extend(assumed_imports(&specs, &bound));
    mappings
}

/// The single imports, then each block's specs (fork `src/resolution/import-resolver.ts:2333-2348`).
fn go_import_specs(code: &str) -> Vec<Spec> {
    let capture = |c: regex::Captures| (c.get(1).map(|m| m.as_str().to_string()), c[2].to_string());
    let mut specs = Vec::new();
    if let Ok(single) = SINGLE.as_ref() {
        specs.extend(single.captures_iter(code).map(capture));
    }
    if let (Ok(block), Ok(spec)) = (BLOCK.as_ref(), SPEC.as_ref()) {
        for found in block.captures_iter(code) {
            specs.extend(spec.captures_iter(&found[1]).map(capture));
        }
    }
    specs
}

/// For each unaliased import, the name goimports assumes for its path, when no binding has it and no other unaliased
/// import assumes it too, in first-assumed order (fork `src/resolution/import-resolver.ts:2363-2373`).
fn assumed_imports(specs: &[Spec], bound: &HashSet<String>) -> Vec<GoImport> {
    let mut assumed: Vec<(String, Vec<&str>)> = Vec::new();
    for (_, source) in specs.iter().filter(|(name, _)| name.is_none()) {
        let name = go_assumed_package_name(source);
        if name.is_empty() || bound.contains(&name) {
            continue;
        }
        match assumed.iter_mut().find(|(n, _)| *n == name) {
            Some((_, sources)) => sources.push(source),
            None => assumed.push((name, vec![source])),
        }
    }
    assumed
        .into_iter()
        .filter_map(|(local_name, sources)| match sources[..] {
            [source] => Some(GoImport { local_name, source: source.to_string() }),
            _ => None,
        })
        .collect()
}

/// Where a Go file's imports end: at its first line opening with `func`, `type`, `var` or `const` outside a block
/// comment (fork `src/resolution/import-resolver.ts:2381-2387`, `goImportsEnd`).
fn go_imports_end(content: &str) -> usize {
    let Ok(declaration) = DECLARATION.as_ref() else {
        return content.len();
    };
    declaration
        .find_iter(content)
        .map(|m| m.start())
        .find(|&at| content[..at].rfind("/*") <= content[..at].rfind("*/"))
        .unwrap_or(content.len())
}

/// The package name goimports assumes for an import path: its last element that is not a major version, without a
/// `go-` prefix, cut where an identifier cannot go on (fork `src/resolution/import-resolver.ts:2396-2402`,
/// `goAssumedPackageName`).
fn go_assumed_package_name(import_path: &str) -> String {
    let is_version =
        |e: &str| e.strip_prefix('v').is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()));
    let mut elements = import_path.rsplit('/');
    let last = elements.next().unwrap_or(import_path);
    let base = match elements.next() {
        Some(previous) if is_version(last) => previous,
        _ => last,
    };
    let base = base.strip_prefix("go-").unwrap_or(base);
    IDENTIFIER
        .as_ref()
        .ok()
        .and_then(|identifier| identifier.find(base))
        .map_or_else(String::new, |m| m.as_str().to_string())
}
