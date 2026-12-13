//! `extract_python_re_exports`: a Python module's re-exports (fork `extractPythonReExports`, import-resolver.ts:2635-2644
//! at 4fdda779).

use super::python_from_imports::python_from_imports;
use resolve_base_model::types::ReExport;
use ::strip_comments::strip_comments::{strip_comments_for_regex, CommentLang};

/// A Python module's re-exports as the fork reads them: every `from X import` statement that starts a line, indented
/// ones included (in a `def`, a `class`, or a `try` or `if` block), though only one at module scope makes the name a
/// module attribute (`from .impl import foo` in a package `__init__.py` is how it publishes its API). Read over
/// comment- and docstring-blanked text, so an example in a docstring binds nothing. Per statement in source order: a
/// wildcard when the list holds `*`, then one named re-export per name, exported under its alias.
pub(super) fn extract_python_re_exports(content: &str) -> Vec<ReExport> {
    let mut out = Vec::new();
    for statement in python_from_imports(&strip_comments_for_regex(content, CommentLang::Python)) {
        if statement.star {
            out.push(ReExport::Wildcard { source: statement.source.clone() });
        }
        out.extend(statement.names.into_iter().map(|(name, alias)| ReExport::Named {
            exported_name: alias,
            original_name: name,
            source: statement.source.clone(),
        }));
    }
    out
}
