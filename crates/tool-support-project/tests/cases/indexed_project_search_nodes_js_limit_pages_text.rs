use super::*;

#[test]
fn a_text_hit_without_a_readable_sidecar_reads_l_as_the_like_sqlite_limit() {
    let project = wide("js-limit-like", false);
    // LIKE `%signIn%` with L under `LIMIT ?` (queries.ts:2291), uncaught: b (1.0), g (0.9, 11 long), a (0.9, 16
    // long); rescored b (+80), g (+26), a (+21).
    check(
        &project,
        "signIn",
        &[],
        &[
            // LIMIT 0: none; fuzzy stops at once (`0 >= 0`, :2026).
            (0.0, ok(&[])),
            // LIMIT -1: all three; slice(0, -1) drops the last.
            (-1.0, ok(&["b", "g"])),
            (f64::NAN, mismatch()),
            (f64::INFINITY, mismatch()),
            (f64::NEG_INFINITY, mismatch()),
            (2.5, mismatch()),
            (2.0, ok(&["b", "g"])),
        ],
    );
}

#[test]
fn a_fuzzy_only_typo_follows_the_js_cap_and_stop_rules() {
    let project = wide("js-limit-fuzzy", true);
    // `xeta`: no FTS hit, and LIKE's gate (queries.ts:2234-2240) answers [] with no SQL. Fuzzy at distance 1: beta,
    // meta, zeta (e m z), tied after rescoring. Cap slice(0, max(L * 2, 50)) (:2020-2021); stop `length >= L`
    // (:2026, :2048).
    check(
        &project,
        "xeta",
        &[],
        &[
            (0.0, ok(&[])),
            (-1.0, ok(&[])),
            // slice(0, NaN): no names looked up.
            (f64::NAN, ok(&[])),
            // Every name, never stopped, uncut.
            (f64::INFINITY, ok(&["e", "m", "z"])),
            // `0 >= -Infinity` at once.
            (f64::NEG_INFINITY, ok(&[])),
            // Stops at 3; slice(0, 2.5) keeps 2.
            (2.5, ok(&["e", "m"])),
            (2.0, ok(&["e", "m"])),
        ],
    );
}

#[test]
fn a_text_query_with_a_path_filter_reads_filtered_pages_and_never_errs() {
    let project = wide("js-limit-text-path", true);
    // FTS `"signIn"*` hits a b g; `path:src` keeps a b through readFilteredPage (queries.ts:2204) with max(L * 5,
    // 100); rescored b then a; then the cut (:1909).
    check(
        &project,
        "signIn path:src",
        &[],
        &[
            // A page of 100: two hits; slice(0, 0) is empty.
            (0.0, ok(&[])),
            (-1.0, ok(&["b"])),
            // NaN: every row, no error; uncut.
            (f64::NAN, ok(&["b", "a"])),
            (f64::INFINITY, ok(&["b", "a"])),
            // A page of 100; slice(0, -Infinity) is empty.
            (f64::NEG_INFINITY, ok(&[])),
            (2.5, ok(&["b", "a"])),
            (2.0, ok(&["b", "a"])),
        ],
    );
}

#[path = "indexed_project_search_nodes_js_limit_ranking.rs"]
mod ranking;
