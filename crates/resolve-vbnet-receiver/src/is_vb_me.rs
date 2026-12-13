//! `is_vb_me`: whether a receiver is `Me`, `MyClass` or `MyBase`.

/// Whether `name` is `Me`, `MyClass` or `MyBase`, case aside (the fork's `/^(?:Me|MyClass|MyBase)$/i`,
/// vbnet-receivers.ts:1162, 1461, 1509, 1661).
pub fn is_vb_me(name: &str) -> bool {
    ["Me", "MyClass", "MyBase"].iter().any(|me| name.eq_ignore_ascii_case(me))
}
