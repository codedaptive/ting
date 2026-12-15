//! Pascal's grammar, configuration and hooks.

mod pascal_extractor;
mod pascal_grammar;
mod pascal_hooks;
mod pascal_language;
mod pascal_metadata;

pub use pascal_extractor::PascalExtractor;
pub use pascal_grammar::pascal_grammar;

mod preparse;

pub mod dfm;
