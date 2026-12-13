//! Exact pinned fallback wording; the trimmed variants never promise complete source.
pub(crate) const EXPLORE_FALLBACK_NOTES: [[&str; 2]; 3] = [
    [
        "> (Trailing pointer list omitted for size. The source above is complete and verbatim — treat it as already Read. For anything this call did not cover, run another explore with the specific names rather than reading those files.)",
        "> (Trailing pointer list omitted for size. The source above is verbatim — treat it as already Read. For symbols its gap markers name, and anything else not covered, run another explore with those names rather than reading.)",
    ],
    [
        "\n\n> (Trailing notes omitted for size. The source above is complete and verbatim — treat it as already Read. For anything this call did not cover, run another explore with the specific names rather than reading those files.)",
        "\n\n> (Trailing notes omitted for size. The source above is verbatim — treat it as already Read. For symbols its gap markers name, and anything else not covered, run another explore with those names rather than reading.)",
    ],
    [
        "\n\n... (output truncated to budget; the source above is complete and verbatim — treat it as already Read. For any area not covered, run another explore with the specific names — do NOT Read these files.)",
        "\n\n... (output truncated to budget; the source above is verbatim — treat it as already Read. For names its gap markers list, or any area not covered, run another explore — do NOT Read these files.)",
    ],
];
