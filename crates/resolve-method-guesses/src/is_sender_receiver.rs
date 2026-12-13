//! `is_sender_receiver`: is a receiver the sender itself?

/// Whether `receiver` is the sender itself, case aside (fork name-matcher.ts:25432,
/// `/^(?:self|self\.class|this|super|weak_?self|strong_?self)$/i`): `self`, `self.class`, `this`, `super`, `weakSelf`,
/// `weak_self`, `strongSelf` or `strong_self`. The untyped-receiver languages let such a receiver take the one method
/// of a name.
pub(crate) fn is_sender_receiver(receiver: &str) -> bool {
    matches!(
        receiver.to_ascii_lowercase().as_str(),
        "self" | "self.class" | "this" | "super" | "weakself" | "weak_self" | "strongself" | "strong_self"
    )
}
