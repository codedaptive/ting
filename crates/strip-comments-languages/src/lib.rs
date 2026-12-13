//! Blanking comments and Python docstrings so a regex over source text cannot match inside them (fork
//! `src/resolution/strip-comments.ts`). Every function returns text of the same byte length, newlines kept, so a
//! match offset in the result is the same offset in the source. Shared by the language resolvers, name matching and
//! the framework scanners.

mod blank_range;
mod byte_at;
mod comment_lang;
mod into_text;
mod skip_block;
mod skip_line;
mod skip_quoted;
mod strip_c_style;
pub mod strip_comments_for_regex;
mod strip_erlang;
mod strip_go;
mod strip_php;
mod strip_python;
mod strip_ruby;
mod strip_rust;
pub use comment_lang::CommentLang;
pub use strip_comments_for_regex::strip_comments_for_regex;
