//! `MAX_REEXPORT_HOPS`: how far a barrel lookup follows (4fdda779 frameworks/react.ts:521-522).

/// A barrel can forward another barrel; a few hops settle it.
pub(crate) const MAX_REEXPORT_HOPS: usize = 4;
