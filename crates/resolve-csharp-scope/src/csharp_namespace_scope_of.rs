//! `csharp_namespace_scope_of`: the namespaces a C# file's code runs in and the ones it imports.

use std::sync::{Arc, LazyLock};

use crate::csharp_global_usings::csharp_global_usings;
use resolve_csharp_memo::CsharpNamespaceScope;
use crate::csharp_parent_dir::csharp_parent_dir;
use crate::csharp_project_usings::csharp_project_usings;
use crate::is_static_word::is_static_word;
use crate::remember::remember;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use ::strip_comments::strip_comments::{strip_comments_for_regex, CommentLang};
use regex::Regex;

// Fork `name-matcher.ts:8058`, and `8065` without its `(?!static\b)` (`is_static_word`); JavaScript's ASCII `\w`
// written out, and its `\s` at a line start with U+FEFF added: JavaScript's `\s` matches a file's byte-order mark and
// Rust's does not, so a first line `\u{feff}using X;` counts. A compile error finds nothing.
static NAMESPACE: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"(?m)^[\s\x{FEFF}]*namespace\s+([A-Za-z0-9_.]+)"));
static USING: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| {
    Regex::new(r"(?m)^[\s\x{FEFF}]*(?:global\s+)?using\s+(?:([A-Za-z_][A-Za-z0-9_]*)\s*=\s*)?([A-Za-z0-9_.]+)\s*;")
});

/// Fork `csharpNamespaceScope` (`name-matcher.ts:8052-8072`): `file`'s `namespace` declarations; the namespaces it
/// imports (the project's `<Using>`s, `csharp_project_usings`, or outside any project every file's `global using`,
/// then its own `using X;`); and its `using Alias = X;`. Comments are blanked first, as the fork's Java-style
/// `stripCommentsForRegex`. Files are read through `memo`; the answer is kept there per file.
pub fn csharp_namespace_scope_of(
    file: &str,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> Arc<CsharpNamespaceScope> {
    remember(&memo.csharp.namespace_scopes, file.to_owned(), || {
        let (Ok(namespace), Ok(using)) = (&*NAMESPACE, &*USING) else {
            return Arc::default();
        };
        let read = memo.file(ctx, file);
        let text = strip_comments_for_regex(read.as_deref().map_or("", |f| f.text.as_str()), CommentLang::Java);
        let project = csharp_project_usings(csharp_parent_dir(file), ctx, memo);
        let mut scope = CsharpNamespaceScope {
            namespaces: namespace.captures_iter(&text).filter_map(|c| Some(c.get(1)?.as_str().to_owned())).collect(),
            usings: project.0.clone(),
            ..CsharpNamespaceScope::default()
        };
        if !project.1 {
            scope.usings.extend(csharp_global_usings(None, ctx, memo).iter().cloned());
        }
        for found in using.captures_iter(&text) {
            let (alias, target) = (found.get(1).map(|m| m.as_str()), found.get(2).map_or("", |m| m.as_str()));
            if is_static_word(alias.unwrap_or(target)) {
                continue;
            }
            if let Some(alias) = alias {
                scope.aliases.insert(alias.to_owned(), target.to_owned());
            } else {
                scope.usings.insert(target.to_owned());
            }
        }
        Arc::new(scope)
    })
}
