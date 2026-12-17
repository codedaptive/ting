// codechi:test zit
use super::cluster_header::cluster_header;
use crate::explore::source::ElidedSymbolRef;

fn ranked_symbols() -> Vec<String> {
    [
        "delta", "gamma", "beta", "alpha", "gamma", "beta", "alpha", "beta", "alpha", "alpha",
    ]
    .into_iter()
    .map(String::from)
    .collect()
}

#[test]
fn unlimited_header_uses_the_cap_and_counts_distinct_omissions() {
    assert_eq!(
        cluster_header("x.rs", &ranked_symbols(), &[], 3, None),
        "**`x.rs`** — alpha, beta, gamma, +1 more"
    );
}

#[test]
fn exact_length_limit_accepts_the_two_symbol_header() {
    // UTF-16 units: 13 for the prefix, 5 + 2 + 4 for names, 9 for the omission.
    assert_eq!(
        cluster_header("x.rs", &ranked_symbols(), &[], 3, Some(33)),
        "**`x.rs`** — alpha, beta, +2 more"
    );
}

#[test]
fn one_unit_below_two_symbol_header_uses_one_symbol() {
    assert_eq!(
        cluster_header("x.rs", &ranked_symbols(), &[], 3, Some(32)),
        "**`x.rs`** — alpha, +3 more"
    );
}

#[test]
fn impossibly_small_limit_still_returns_one_symbol() {
    assert_eq!(
        cluster_header("x.rs", &ranked_symbols(), &[], 3, Some(5)),
        "**`x.rs`** — alpha, +3 more"
    );
}

#[test]
fn elided_symbol_precedes_more_frequent_non_elided_symbol() {
    let symbols = ["noise(method)".into(), "noise(method)".into(), "noise(method)".into()];
    let elided = [ElidedSymbolRef {
        name: "wanted".into(),
        kind: "method".into(),
        start_line: 10,
    }];
    assert_eq!(
        cluster_header("x.rs", &symbols, &elided, 2, None),
        "**`x.rs`** — wanted(method), noise(method)"
    );
}

#[test]
fn length_limit_counts_utf16_units_not_utf8_bytes() {
    let symbols = ["é".into(), "é".into(), "z".into()];
    // 13 prefix units + 1 for é + 2 for ", " + 1 for z = 17; UTF-8 uses 20 bytes.
    assert_eq!(
        cluster_header("x.rs", &symbols, &[], 2, Some(17)),
        "**`x.rs`** — é, z"
    );
}
