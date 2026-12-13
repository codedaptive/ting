//! `RawStrings`: a C++ source with its raw string literals masked, and what restoring them needs.

/// The result of the fork's `maskCppRawStrings` (`languages/c-cpp.ts`, #1505): `masked` is the source with each raw
/// literal (`R"x(…)x"`, any prefix) turned to NUL units, line endings kept, so no scan reads macro-shaped text or a
/// `)x"` closer in a raw body. `RawStrings::restore` puts the literals back after the passes ran.
pub struct RawStrings {
    /// The source with the raw literals masked; the source itself when it has none.
    pub masked: Vec<u16>,
    /// The source as given.
    pub(crate) original: Vec<u16>,
    /// The `[start, end)` offsets of each raw literal.
    pub(crate) spans: Vec<(usize, usize)>,
}
