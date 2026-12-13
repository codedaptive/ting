//! A Python file's lines with comments and docstrings blanked, or none for an unreadable file.

use resolve_base_model::context::ResolutionContext;
use ::strip_comments::strip_comments::{strip_comments_for_regex, CommentLang};

/// The lines of `file_path` with comments and docstrings blanked in place, or `None` when the file cannot be read
/// (fork `pythonLines`, name-matcher.ts:27879-27887, without its memo). Unlike `resolve_base`'s `python_member_lines`,
/// which reads an unreadable file as one empty line, this keeps the fork's `null`.
pub fn python_lines(ctx: &dyn ResolutionContext, file_path: &str) -> Option<Vec<String>> {
    let source = ctx.read_file(file_path)?;
    Some(strip_comments_for_regex(&source, CommentLang::Python).split('\n').map(String::from).collect())
}
