//! What the C and C++ passes match on: the source with comments and literals masked (`mask_comments_and_literals`,
//! `mask_cpp_code`), its comment and literal lexemes, and the spans a pass blanks.

mod blank_spans;
mod cpp_lexemes;
mod mask_comments_and_literals;
mod mask_cpp_code;
mod push_run_tokens;
pub use blank_spans::blank_spans;
pub(crate) use cpp_lexemes::cpp_lexemes;
pub use mask_comments_and_literals::mask_comments_and_literals;
pub use mask_cpp_code::mask_cpp_code;
pub use push_run_tokens::push_run_tokens;
