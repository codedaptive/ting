//! Jsx code for reference resolution.

mod jsx_code;
mod jsx_lexer;
mod jsx_lexer_blank;
mod jsx_lexer_c;
mod jsx_lexer_children;
mod jsx_lexer_close_element;
mod jsx_lexer_code;
mod jsx_lexer_code_frame;
mod jsx_lexer_code_rest;
mod jsx_lexer_code_slash;
mod jsx_lexer_ends_expression;
mod jsx_lexer_new;
mod jsx_lexer_open_element;
mod jsx_lexer_read;
mod jsx_lexer_reread;
mod jsx_lexer_starts_expression;
mod jsx_lexer_tag;
mod jsx_lexer_template;
mod jsx_lexer_top;

pub use jsx_code::jsx_code;
