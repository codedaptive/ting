//! A Python file's lines with comments and docstrings blanked.

use resolve_base_model::context::ResolutionContext;
use ::strip_comments::strip_comments::strip_comments_for_regex;
use ::strip_comments::strip_comments::CommentLang;

/// The lines of `file_path`, comments and docstrings blanked in place so every line keeps its index (fork
/// `pythonMemberLines`, name-matcher.ts:523-532). An unreadable file reads as one empty line.
pub fn python_member_lines(file_path: &str, ctx: &dyn ResolutionContext) -> Vec<String> {
    strip_comments_for_regex(
        &ctx.read_file(file_path).unwrap_or_default(),
        CommentLang::Python,
    )
    .split('\n')
    .map(String::from)
    .collect()
}
