//! The JS pattern check: grep-core.ts's `new RegExp` check of a pattern, before the regex search runs it.

mod js_pattern_error;
mod regexp_atom_escape;
mod regexp_capture_name;
mod regexp_character_class;
mod regexp_character_escape;
mod regexp_close_group;
mod regexp_current;
mod regexp_group;
mod regexp_hex_escape;
mod regexp_identifier;
mod regexp_interval_quantifier;
mod regexp_open_group;
mod regexp_parse;
mod regexp_parser;
mod regexp_quantifier;
mod regexp_scan_captures;
mod regexp_unicode_escape;

pub use js_pattern_error::js_pattern_error;
