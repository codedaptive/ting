//! `BASE_PREFIX`: how every base tier file's name starts.

/// The start of a base tier file's name, followed by the generation and `.db` (`base_path`). `remove_base_files`
/// finds a sidecar's base files by it.
pub(super) const BASE_PREFIX: &str = "ccting-search-base-";
