//! The rules of Xiu's B1 `references` (server spec rule 59): the places where a symbol's own name is
//! written (`find_references`, as `Place`s), read over orphans' seams with orphans' use, guess and test rules, and the
//! pure text tests they stand on (`name_span`, `word_in_name`, `code_name_spans`).

mod binds_alias;
mod code_name_spans;
mod comment_lang;
mod declared_name;
mod find_ident;
mod find_references;
mod name_span;
mod place;
mod test_name_places;
mod use_places;
mod utf16_len;
mod word_in_name;

pub use code_name_spans::code_name_spans;
pub use find_references::find_references;
pub use name_span::name_span;
pub use place::Place;
pub use word_in_name::word_in_name;
