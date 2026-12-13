//! `comment_lang`: which comment syntax the blanker reads for an index language.
//!
//! A plain table, tested through `code_name_spans_tests.rs` (`zut_code_name_spans_python_comment_and_string` for a
//! known language, `zut_code_name_spans_unknown_language_strings` for an unknown one).

use strip_comments::strip_comments::CommentLang;

/// The `CommentLang` whose comments `strip_comments_for_regex` blanks for a file of `language` (the index's
/// language name), the mapping tool-explore's dynamic scanner reads plus `erlang`; None for a language it does not
/// know, whose comments are then left in.
pub(super) fn comment_lang(language: &str) -> Option<CommentLang> {
    Some(match language {
        "python" => CommentLang::Python,
        "ruby" => CommentLang::Ruby,
        "rust" => CommentLang::Rust,
        "php" => CommentLang::Php,
        "go" => CommentLang::Go,
        "erlang" => CommentLang::Erlang,
        "javascript" | "jsx" => CommentLang::JavaScript,
        "typescript" | "tsx" | "vue" | "svelte" | "astro" | "arkts" => CommentLang::TypeScript,
        "java" | "kotlin" | "scala" | "dart" | "c" | "cpp" | "objc" | "objcpp" => CommentLang::Java,
        "csharp" => CommentLang::CSharp,
        "swift" => CommentLang::Swift,
        _ => return None,
    })
}
