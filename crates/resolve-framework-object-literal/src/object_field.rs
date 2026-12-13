//! `ObjectField`: one field of an object literal (4fdda779 frameworks/object-literal.ts:77).
//! A type-only unit: it has no function of its own, so no sibling test.

/// A field's value text as written, from after its `:` to the `,` or the end that closes it, and the byte offset of
/// its key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObjectField<'s> {
    pub text: &'s str,
    pub at: usize,
}
