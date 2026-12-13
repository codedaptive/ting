//! `LIQUID_TAGS`: the fork's pattern for one complete braced Liquid tag.

use std::sync::LazyLock;

use regex::bytes::Regex;

use ::source_files::js::js_regex;

/// `/\{%[-]?\s*(\w+|#)([\s\S]*?)[-]?%\}/g` of `LiquidExtractor.silentRegions` and `findTagOccurrences`: a tag from
/// `{%` to the first `%}`, its name (a word, or `#` for an inline comment) in group 1 and the rest of its body in
/// group 2, without a `-` that trims the close. None only if the pattern failed to compile (its tests compile it).
pub(crate) static LIQUID_TAGS: LazyLock<Option<Regex>> =
    LazyLock::new(|| js_regex(r"\{%[-]?\s*(\w+|#)([\s\S]*?)[-]?%\}", ""));
