//! Extract one language with cancellation, deferral recovery and Rust macro references.

mod extract_language_source;
mod extract_language_source_with;
pub use extract_language_source::extract_language_source;
pub use extract_language_source_with::extract_language_source_with;
