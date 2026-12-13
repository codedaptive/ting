//! `SVELTE_RUNES`: the fork's `SVELTE_RUNES` (`src/extraction/svelte-extractor.ts`).

/// Svelte 5's runes: compiler builtins, not functions, so no reference to them is kept.
pub(crate) const SVELTE_RUNES: [&str; 8] =
    ["$props", "$state", "$derived", "$effect", "$bindable", "$inspect", "$host", "$snippet"];
