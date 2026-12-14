//! CommonJS `require('…')` as an import reference (the fork's `src/extraction/commonjs-requires.ts`), read from the
//! source after the kernel's extraction.

pub mod commonjs_require_refs;
mod strip_c_style_comments;
pub use commonjs_require_refs::commonjs_require_refs;
pub(crate) use strip_c_style_comments::strip_c_style_comments;
