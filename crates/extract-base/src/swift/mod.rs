//! Swift's error-recovering language extractor, matching languages/swift.ts at 4fdda779.

mod extract_swift_return_type;
mod join_swift_composition_continuations;
mod swift_extractor;
mod swift_hooks;
mod swift_language;
mod swift_metadata;

pub use swift_extractor::SwiftExtractor;
