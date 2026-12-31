// codechi:test zut
use super::rank_paths::rank_paths;

#[test]
fn ranks_in_locale_order() {
    let ranks = rank_paths(&["z.ts".into(), "b.ts".into(), "a.ts".into()]);
    assert_eq!((ranks["a.ts"], ranks["b.ts"], ranks["z.ts"]), (0, 1, 2));
}

// The fork's ICU collator calls `ab.ts` and `a\u{200d}b.ts` equal, so they share a rank there. `locale_compare`
// orders non-ASCII by code point after letters and never calls distinct strings equal: known difference 12.
// Here they take consecutive ranks in that order.
#[test]
fn a_zero_width_joiner_ranks_after_the_plain_spelling() {
    let ranks = rank_paths(&["z.ts".into(), "ab.ts".into(), "a\u{200d}b.ts".into()]);
    assert_eq!(
        (ranks["ab.ts"], ranks["a\u{200d}b.ts"], ranks["z.ts"]),
        (0, 1, 2)
    );
}
