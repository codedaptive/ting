//! Lexing pieces both of the fork's C++ scanners use (`cpp-brace-scopes.ts` and `cpp-macro-methods.ts`): comments
//! and raw strings, on a `js_view` with UTF-16 offsets (searching is `js::index_of`).

pub mod block_comment_end;
pub mod is_raw_string_prefix;
pub mod line_comment_end;
pub mod raw_string_end;
pub use block_comment_end::block_comment_end;
pub use is_raw_string_prefix::is_raw_string_prefix;
pub use line_comment_end::line_comment_end;
pub use raw_string_end::raw_string_end;
