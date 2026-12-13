//! `is_c_source_file`: is a path a C-family translation unit rather than a header?

/// The file extensions of a C-family translation unit (fork `C_SOURCE_EXT`, `name-matcher.ts:2718`).
const SOURCE_EXTENSIONS: [&str; 7] = ["c", "cc", "cpp", "cxx", "c++", "m", "mm"];

/// Whether `path` ends in a C-family source extension (fork `C_SOURCE_EXT`, `name-matcher.ts:2718`), in any case:
/// what such a file defines `static` or at file scope is its own, unlike a header's, which every file that includes it
/// holds.
pub fn is_c_source_file(path: &str) -> bool {
    path.rsplit_once('.')
        .is_some_and(|(_, ext)| SOURCE_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()))
}
