//! Use the shared resolver blanker, with the pinned dynamic scanner's language mapping.
use ::strip_comments::strip_comments::CommentLang;
pub(super) fn boundary_comment_lang(language: &str) -> Option<CommentLang> {
    Some(match language {
        "python" => CommentLang::Python,
        "ruby" => CommentLang::Ruby,
        "rust" => CommentLang::Rust,
        "php" => CommentLang::Php,
        "go" => CommentLang::Go,
        "javascript" | "jsx" => CommentLang::JavaScript,
        "typescript" | "tsx" | "vue" | "svelte" | "astro" | "arkts" => CommentLang::TypeScript,
        "java" | "kotlin" | "scala" | "dart" | "c" | "cpp" | "objc" | "objcpp" => CommentLang::Java,
        "csharp" => CommentLang::CSharp,
        "swift" => CommentLang::Swift,
        _ => return None,
    })
}
