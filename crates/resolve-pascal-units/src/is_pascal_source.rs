//! `is_pascal_source`: whether a path is a Pascal source file.

/// A `.pas`, `.dpr`, `.dpk`, `.lpr` or `.inc` file, whatever the extension's case (the fork's `PASCAL_SOURCE`,
/// pascal-scope.ts:950).
pub(crate) fn is_pascal_source(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    [".pas", ".dpr", ".dpk", ".lpr", ".inc"].iter().any(|ext| lower.ends_with(ext))
}
