//! `RawMember`: the fork's `RawMember` (`src/extraction/vue-options-api.ts`).

/// One named member of an object literal, as offsets in UTF-16 units into the script block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RawMember {
    /// The key, without quotes.
    pub(crate) name: String,
    /// Where the member starts.
    pub(crate) start: usize,
    /// Where the value starts: after the `:`, or at what follows the key of a method shorthand.
    pub(crate) value_at: usize,
    /// Where the member ends: its comma, or the object's closing `}`.
    pub(crate) end: usize,
    /// A method shorthand (`name(…) {…}`): no `:`, and a `(` after the key.
    pub(crate) shorthand: bool,
}
