//! `swift_module_name`: the name Swift code must `import` for a SwiftPM target directory.

use crate::c99_allowed_ranges::C99_ALLOWED_RANGES;
use crate::c99_non_initial_digits::C99_NON_INITIAL_DIGITS;
use crate::in_ranges::in_ranges;

/// The name Swift code must `import` for a SwiftPM target in `directory`: SwiftPM's c99name, computed as
/// `spm_mangledToC99ExtendedIdentifier` does. Two steps over the Unicode scalars: every scalar outside
/// `C99_ALLOWED_RANGES` becomes `_`; then, if the first scalar is in `C99_NON_INITIAL_DIGITS`, it is replaced by `_`
/// (not prefixed, so `1abc` gives `_abc`). Only the first scalar is examined. No normalization is applied, so a
/// precomposed `ï` (U+00EF) is kept but `i` followed by a combining diaeresis (U+0308) becomes `i_`.
/// `mcp-benchmarker` gives `mcp_benchmarker`, `a.b c` gives `a_b_c`, `naïve+x` gives `naïve_x`, `a½b` gives `a_b`,
/// `aⅣb` stays.
pub fn swift_module_name(directory: &str) -> String {
    let mut scalars: Vec<char> = directory
        .chars()
        .map(|c| {
            if in_ranges(c as u32, &C99_ALLOWED_RANGES) {
                c
            } else {
                '_'
            }
        })
        .collect();
    if let Some(first) = scalars.first_mut() {
        if in_ranges(*first as u32, &C99_NON_INITIAL_DIGITS) {
            *first = '_';
        }
    }
    scalars.into_iter().collect()
}
