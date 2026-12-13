//! `OptionsMember`: the fork's `OptionsMember` (`src/extraction/vue-options-api.ts`).

/// One function-valued member of a Vue Options API component's options object, as offsets in UTF-16 units into
/// the script block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct OptionsMember {
    /// The member's key: `handleLogin`, `mounted`, `'form.email'` without its quotes.
    pub(crate) name: String,
    /// Where the member's key starts (its `async`, `get` or `set` included).
    pub(crate) start: usize,
    /// One past where its value ends: the comma after it, or the object's `}`.
    pub(crate) end: usize,
}
