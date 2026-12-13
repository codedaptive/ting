//! `is_type_body`: does a brace open a class, mixin, enum or extension body?

use std::sync::OnceLock;

use regex::bytes::Regex;

/// Whether the `{` at offset `brace` opens a class, mixin, enum or extension body (fork `isTypeBody`,
/// `dart-local-scope.ts:380-386`): the text since the last `;`, `{` or `}` before it is such a head, annotations and
/// modifiers allowed. The pattern is the fork's `TYPE_BODY_HEAD`, its classes ASCII as JavaScript's are.
pub fn is_type_body(code: &[u8], brace: usize) -> bool {
    static TYPE_BODY_HEAD: OnceLock<Regex> = OnceLock::new();
    let head = TYPE_BODY_HEAD.get_or_init(|| {
        Regex::new(
            r"(?-u)^\s*(?:@[\w$.]+(?:\s*\((?:[^()]|\([^()]*\))*\))?\s*)*(?:(?:abstract|base|final|sealed|interface|mixin|augment)\s+)*(?:class|mixin|enum|extension)\b",
        )
        .expect("valid regex")
    });
    let from = code[..brace].iter().rposition(|&b| matches!(b, b';' | b'{' | b'}')).map_or(0, |p| p + 1);
    head.is_match(&code[from..brace])
}
