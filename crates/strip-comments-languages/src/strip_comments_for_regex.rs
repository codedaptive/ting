//! `strip_comments_for_regex`: blank a language's comments so a regex over the text cannot match inside one.

use super::comment_lang::CommentLang;
use super::strip_c_style::strip_c_style;
use super::strip_erlang::strip_erlang;
use super::strip_go::strip_go;
use super::strip_php::strip_php;
use super::strip_python::strip_python;
use super::strip_ruby::strip_ruby;
use super::strip_rust::strip_rust;

/// `content` with comments (and Python docstrings) replaced by spaces, keeping newlines. The result has the same
/// length in bytes, so a match offset in it is the same offset in `content`. A pragmatic scanner, not a parser: no
/// regex literals, f-string expressions or heredocs.
pub fn strip_comments_for_regex(content: &str, lang: CommentLang) -> String {
    match lang {
        CommentLang::Python => strip_python(content),
        CommentLang::Ruby => strip_ruby(content),
        CommentLang::Rust => strip_rust(content),
        CommentLang::Erlang => strip_erlang(content),
        CommentLang::Php => strip_php(content),
        CommentLang::Go => strip_go(content),
        CommentLang::JavaScript | CommentLang::TypeScript => strip_c_style(content, true),
        CommentLang::Java
        | CommentLang::CSharp
        | CommentLang::Swift
        | CommentLang::C
        | CommentLang::Cpp => strip_c_style(content, false),
    }
}
