//! `is_dart_keyword`: Dart's reserved, built-in and contextual words.

use crate::dart_reserved::is_dart_reserved;

/// The built-in and contextual words beside the reserved ones (fork `DART_KEYWORDS`, `dart-local-scope.ts:451-462`).
const DART_BUILT_INS: &[&[u8]] = &[
    b"abstract", b"as", b"async", b"await", b"base", b"covariant", b"deferred", b"export", b"extension", b"external",
    b"factory", b"get", b"hide", b"implements", b"import", b"interface", b"late", b"library", b"mixin", b"of", b"on",
    b"operator", b"part", b"required", b"sealed", b"set", b"show", b"static", b"sync", b"typedef", b"when", b"yield",
];

/// Whether `word` is a reserved, built-in or contextual word: one that never names a declaration's type or a
/// function there. Several are fine parameter names (json_generator's `R Function(DartType item) set`), so only
/// `is_dart_reserved` keeps a name from binding.
pub fn is_dart_keyword(word: &[u8]) -> bool {
    is_dart_reserved(word) || DART_BUILT_INS.contains(&word)
}
