//! `segment_lookup_variants`: the fork's `segmentLookupVariants` (identifier-segments.ts, #1145).

use search_text::js_length;

/// The prose minimum of `extract_prose_candidates`: no variant is shorter.
const MIN_PROSE_CHARS: usize = 4;

/// `word` and its light plural folds, keyed on English spelling:
/// - `-xes`/`-shes`/`-sses`/`-zzes` (unambiguous): strip 2 only (`classes` → class, never `classe`);
/// - `-ches`/`-ses`/`-zes`/`-oes` (ambiguous: patches vs caches): strip 2 and strip 1, the lookup decides;
/// - any other `-s` but `-ss`: strip 1 only (`services` → service); `-ss` is a singular (`class`).
///
/// A strip that would leave fewer than 4 UTF-16 units is not made.
pub fn segment_lookup_variants(word: &str) -> Vec<String> {
    let mut variants = vec![word.to_string()];
    let len = js_length(word);
    let can_strip2 = len >= MIN_PROSE_CHARS + 2;
    let can_strip1 = len >= MIN_PROSE_CHARS + 1;
    let strip = |n: usize| word[..word.len() - n].to_string();
    if ["xes", "shes", "sses", "zzes"]
        .iter()
        .any(|end| word.ends_with(end))
    {
        if can_strip2 {
            variants.push(strip(2));
        }
    } else if ["ches", "ses", "zes", "oes"]
        .iter()
        .any(|end| word.ends_with(end))
    {
        if can_strip2 {
            variants.push(strip(2));
        }
        if can_strip1 {
            variants.push(strip(1));
        }
    } else if word.ends_with('s') && !word.ends_with("ss") && can_strip1 {
        variants.push(strip(1));
    }
    variants
}
