//! Php receiver for reference resolution.

mod php_receiver_guesses;
mod php_this_property_call;


mod language;
pub use language::PhpResolver;
mod php_exact_name_filter;
