//! Dart lexer for reference resolution.

mod blank_dart_literals;
mod blank_type_arguments;
mod dart_keywords;
mod dart_reserved;
mod is_space;
mod is_word_char;
mod lexer;
mod lexer_blank;
mod lexer_in_code;
mod lexer_in_string;
mod lexer_interpolation_brace;
mod skip_space;
mod token;
mod token_before;
mod trim_space;
mod type_arguments_end;

pub use blank_dart_literals::blank_dart_literals;
pub use blank_type_arguments::blank_type_arguments;
pub use dart_keywords::is_dart_keyword;
pub use dart_reserved::is_dart_reserved;
pub use is_word_char::is_word_char;
pub use skip_space::skip_space;
pub use token::Token;
pub use token_before::token_before;
pub use trim_space::trim_space;
