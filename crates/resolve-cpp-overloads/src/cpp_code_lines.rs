//! `cpp_code_lines`: a C or C++ file's lines with its comments blanked.

use resolve_base_model::context::ResolutionContext;
use ::strip_comments::strip_comments::{strip_comments_for_regex, CommentLang};

/// The lines of the file `path`, split at each `\n`, with C++ comments blanked so a declaration in a comment reads as
/// none; line `n` is at index `n - 1`. None when the file cannot be read.
pub fn cpp_code_lines(path: &str, ctx: &dyn ResolutionContext) -> Option<Vec<String>> {
    let code = strip_comments_for_regex(&ctx.read_file(path)?, CommentLang::Cpp);
    Some(code.split('\n').map(str::to_owned).collect())
}
