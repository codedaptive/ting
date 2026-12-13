//! Explore's output limits. `maxFiles` bounds the source sections; zero falls back to the project default and a large
//! value is clamped. An answer over the budget is cut under the host's 25K inline limit and says that it was cut.
use serde_json::json;

use super::indexed_repo::IndexedRepo;
use super::tool_explore_calls::explore;

const INLINE_CAP: usize = 25_000;

fn source_sections(text: &str) -> usize {
    text.lines().filter(|line| line.starts_with("**`")).count()
}

/// The paths of the source sections in an answer, in the order they are shown.
fn source_paths(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|line| line.strip_prefix("**`"))
        .map(|rest| rest.split('`').next().unwrap_or_default().to_string())
        .collect()
}

const THREE_QUERY: &str = "alphaFlow betaFlow gammaFlow";

fn three_files(label: &str) -> IndexedRepo {
    IndexedRepo::new(
        label,
        &[
            ("src/alpha.ts", "export function alphaFlow() { return 1; }\n"),
            ("src/beta.ts", "export function betaFlow() { return 2; }\n"),
            ("src/gamma.ts", "export function gammaFlow() { return 3; }\n"),
        ],
    )
}

fn big_file(index: usize) -> String {
    let mut text = format!("export function bigFlow{index}() {{\n");
    for line in 0..300 {
        text.push_str(&format!(
            "  const value{line} = {index} * {line} + 1; // filler\n"
        ));
    }
    text.push_str("}\n");
    text
}

fn rit_max_files_bounds_the_source_sections_and_zero_or_large_values_fall_back_or_clamp() {
    let repo = IndexedRepo::new(
        "explore-max-files",
        &[
            ("src/a.ts", "export function alphaFlow() { return 1; }\n"),
            ("src/b.ts", "export function betaFlow() { return 2; }\n"),
        ],
    );
    for (max_files, expected) in [(1, 1), (0, 2), (99, 2)] {
        let answer = explore(&repo, json!({"query":"alphaFlow betaFlow","maxFiles":max_files}));
        assert_eq!(source_sections(&answer), expected, "maxFiles={max_files}: {answer}");
    }
}

fn rit_a_capped_answer_stays_under_the_inline_cap_and_says_what_it_cut() {
    let bodies: Vec<(String, String)> = (0..6)
        .map(|index| (format!("src/big{index}.ts"), big_file(index)))
        .collect();
    let files: Vec<(&str, &str)> = bodies
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    let repo = IndexedRepo::new("explore-capped", &files);
    let t = explore(
        &repo,
        json!({"query":"bigFlow0 bigFlow1 bigFlow2 bigFlow3 bigFlow4 bigFlow5"}),
    );
    assert!(
        t.chars().count() <= INLINE_CAP,
        "{} chars: {}",
        t.chars().count(),
        t.chars().take(400).collect::<String>()
    );
    assert!(
        t.contains("trimmed for size") || t.contains("output truncated to budget"),
        "{t}"
    );
    if t.contains("trimmed for size") {
        assert!(
            t.contains("run another `explore` with those exact names for their source."),
            "{t}"
        );
    }
    assert!(!t.contains("(or `node`)"), "{t}");
}

fn rit_actual_source_trimming_carries_the_safe_explore_only_trim_note() {
    // Pinned tools.ts:6945-7085 skeletonizes off-spine implementers, guaranteeing actual body elision here.
    // A lone 300-line callable can fit its reservation and is not evidence that trimming engaged.
    let repo = super::tool_explore_skeleton::skeleton_repo("explore-trim-text");
    let t = explore(&repo, json!({"query":super::tool_explore_skeleton::SKELETON_QUERY,"maxFiles":12}));
    assert!(t.contains("skeleton (signatures only"), "{t}");
    assert!(!t.contains("return input + 'beta';"), "{t}");
    assert!(t.contains("Some file sections were trimmed for size."), "{t}");
    assert!(t.contains("run another `explore` with those exact names for their source."), "{t}");
    assert!(!t.contains("(or `node`)"), "{t}");
}

// Pinned f2b04c92 tools.ts:858 cuts the admitted files with slice(0, maxFiles), which truncates 2.5 to 2: a fraction
// admits its floor, and the same files as the whole number below it.
fn fractional(label: &str, floor: usize, max_files: f64) {
    let repo = three_files(label);
    if floor == 2 {
        let three = explore(&repo, json!({"query": THREE_QUERY, "maxFiles": 3}));
        assert_eq!(source_paths(&three).len(), 3, "{three}");
    }
    let whole = explore(&repo, json!({"query": THREE_QUERY, "maxFiles": floor}));
    assert_eq!(source_paths(&whole).len(), floor, "{whole}");
    let actual = explore(&repo, json!({"query": THREE_QUERY, "maxFiles": max_files}));
    assert_eq!(source_paths(&actual), source_paths(&whole), "{actual}");
    assert_eq!(actual, whole);
}

// Pins are a separate cap: f2b04c92 src/search/query-paths.ts:398 stops at `pinned.length >= maxPins`, so 2.5 pins three named
// files, and the allocator's slice then shows two. The withheld pinned file is named under "Not shown above".
fn rit_pinned_paths_under_a_fractional_max_files_all_pin_and_only_the_floor_is_shown() {
    let repo = three_files("explore-fraction-pins");
    let query = "alphaFlow betaFlow gammaFlow src/alpha.ts src/beta.ts src/gamma.ts";
    let fractional = explore(&repo, json!({"query": query, "maxFiles": 2.5}));
    let shown = source_paths(&fractional);
    assert_eq!(shown.len(), 2, "{fractional}");
    let named = ["src/alpha.ts", "src/beta.ts", "src/gamma.ts"];
    let withheld: Vec<&str> = named
        .into_iter()
        .filter(|path| !shown.iter().any(|s| s.as_str() == *path))
        .collect();
    assert_eq!(withheld.len(), 1, "{fractional}");
    assert!(fractional.contains(&format!("- {}:", withheld[0])), "{fractional}");
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    rows!(cases, fractional;
        rit_a_fractional_max_files_admits_its_floor_and_the_same_files_as_that_whole_number: ("explore-fraction-two-and-a-half", 2, 2.5),
        rit_a_fractional_max_files_below_two_admits_one_file: ("explore-fraction-one-and-a-half", 1, 1.5),
    );
    scenarios!(cases;
        rit_max_files_bounds_the_source_sections_and_zero_or_large_values_fall_back_or_clamp,
        rit_a_capped_answer_stays_under_the_inline_cap_and_says_what_it_cut,
        rit_actual_source_trimming_carries_the_safe_explore_only_trim_note,
        rit_pinned_paths_under_a_fractional_max_files_all_pin_and_only_the_floor_is_shown,
    );
}
