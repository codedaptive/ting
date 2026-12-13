//! `is_dart_reserved`: Dart's reserved words.

/// Dart's reserved words (fork `DART_RESERVED`, `dart-local-scope.ts:444-449`).
const DART_RESERVED: &[&[u8]] = &[
    b"assert", b"break", b"case", b"catch", b"class", b"const", b"continue", b"default", b"do", b"else", b"enum",
    b"extends", b"false", b"final", b"finally", b"for", b"if", b"in", b"is", b"new", b"null", b"rethrow", b"return",
    b"super", b"switch", b"this", b"throw", b"true", b"try", b"var", b"void", b"while", b"with",
];

/// Whether `word` is a reserved word: never a name a declaration binds.
pub fn is_dart_reserved(word: &[u8]) -> bool {
    DART_RESERVED.contains(&word)
}
