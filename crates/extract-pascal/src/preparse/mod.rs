//! Pascal's pre-parse: blanks Delphi syntax the grammar has no rule for, offsets kept. A port of the fork's
//! `src/extraction/languages/pascal-preparse.ts`, scanning the source as UTF-16 code units so every offset is the one
//! JavaScript computes.

mod body;
mod branches;
mod comments;
mod conditionals;
mod declarations;
mod fields;
mod headers;
mod loops;
mod parameters;
mod pre_parse_pascal;
mod records;
mod scan_source;
mod statements;
mod statements_shape;
mod units;
mod words;
mod wrap_alternative_statements;

pub use pre_parse_pascal::pre_parse_pascal;
