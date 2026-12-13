//! The parse check (SPEC-ting-xiu A3): whether a file parses with the grammar, pre-parse pass and encoding the
//! indexer would use for it, with each error's position.

mod check_parse;
mod parse_check;
mod parse_check_answer;
mod parse_error;
mod parse_input;
mod unsupported_reason;
pub use parse_check::parse_check;
pub use parse_check_answer::ParseCheckAnswer;
pub use parse_error::ParseError;
pub use unsupported_reason::UnsupportedReason;
