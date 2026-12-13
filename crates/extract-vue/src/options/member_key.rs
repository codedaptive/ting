//! `MemberKey`: what the head of an object-literal member is, as the fork's `objectMembers` head regex tells it.

/// The key of an object-literal member.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum MemberKey {
    /// A name or a quoted key (quotes removed).
    Named(String),
    /// A computed key, `[KEY]`: the head ends after its `[`.
    Computed,
    /// A spread, `...rest`: no member of its own.
    Spread,
}
