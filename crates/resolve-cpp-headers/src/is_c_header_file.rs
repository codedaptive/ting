//! `is_c_header_file`: whether a path is a C or C++ header.

/// The header extensions of the fork's `HEADER_FILE` (`/\.(?:h|hh|hpp|hxx)$/i`, c-macro-renames.ts:37).
const HEADER_EXTENSIONS: [&str; 4] = ["h", "hh", "hpp", "hxx"];

/// Whether `path` ends in `.h`, `.hh`, `.hpp` or `.hxx`, in any case.
pub(crate) fn is_c_header_file(path: &str) -> bool {
    path.rsplit_once('.')
        .is_some_and(|(_, ext)| HEADER_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()))
}
