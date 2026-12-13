//! `stem_variants`: the fork's `getStemVariants` (query-utils.ts).

use search_text::js_length;

/// Rough stems of `term` (lowercased) by English suffix, used as FTS prefixes so `caching` also finds `cache`:
/// - `-ing` (over 5): the base, base + `e`, and the base undoubled (`running` → run);
/// - `-tion`/`-sion` (over 5): drop `ion` (`eviction` → evict);
/// - `-ment` (over 6): drop it (`management` → manage);
/// - one of `-ies` → `y`, else `-es` → drop it, else `-s` (not `-ss`) → drop it (each over 4);
/// - `-ed` (not `-eed`, over 4): drop `d` and `ed`, and `-ied` (over 5) → `y`;
/// - `-er` (over 4): the base, base + `e`, and the base undoubled (`getter` → get).
///
/// Deduplicated in that order; variants under 3 characters and the term itself are dropped. Lengths are UTF-16
/// units.
pub fn stem_variants(term: &str) -> Vec<String> {
    let t = term.to_lowercase();
    let len = js_length(&t);
    let drop = |n: usize| t[..t.len() - n].to_string();
    let mut variants: Vec<String> = Vec::new();
    let mut add = |v: String| {
        if !variants.contains(&v) {
            variants.push(v);
        }
    };
    if t.ends_with("ing") && len > 5 {
        undoubled_forms(&drop(3), &mut add);
    }
    if (t.ends_with("tion") || t.ends_with("sion")) && len > 5 {
        add(drop(3));
    }
    if t.ends_with("ment") && len > 6 {
        add(drop(4));
    }
    if t.ends_with("ies") && len > 4 {
        add(drop(3) + "y");
    } else if t.ends_with("es") && len > 4 {
        add(drop(2));
    } else if t.ends_with('s') && !t.ends_with("ss") && len > 4 {
        add(drop(1));
    }
    if t.ends_with("ed") && !t.ends_with("eed") && len > 4 {
        add(drop(1));
        add(drop(2));
        if t.ends_with("ied") && len > 5 {
            add(drop(3) + "y");
        }
    }
    if t.ends_with("er") && len > 4 {
        undoubled_forms(&drop(2), &mut add);
    }
    variants
        .into_iter()
        .filter(|v| js_length(v) >= 3 && *v != t)
        .collect()
}

/// `base`, `base` + `e`, and `base` without its last letter when its last two UTF-16 code units are the same (the
/// fork's `base[base.length - 1] === base[base.length - 2]`). Equal units mean a doubled BMP character: an astral
/// character's two units are a high and a low surrogate, never equal, so it is never undoubled.
fn undoubled_forms(base: &str, add: &mut impl FnMut(String)) {
    add(base.to_string());
    add(format!("{base}e"));
    let units: Vec<u16> = base.encode_utf16().collect();
    if let [.., before, last] = units[..] {
        if last == before {
            let cut = base.char_indices().next_back().map_or(0, |(i, _)| i);
            add(base[..cut].to_string());
        }
    }
}
