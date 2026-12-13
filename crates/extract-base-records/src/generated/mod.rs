//! Generated-file detection, the fork's `src/extraction/generated-detection.ts`: the filename convention, the header
//! banner, and unnamed minified scripts, joined into the `generated` flag a `FileRecord` carries.

mod block_delims;
mod comment_leader;
mod detect_generated_file;
mod generated_content_patterns;
mod generated_stem;
mod has_generated_header;
pub use detect_generated_file::detect_generated_file;
pub use has_generated_header::has_generated_header;
