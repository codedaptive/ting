//! Explore's text for dynamic dispatch and for names the index does not have. The dynamic-boundary hint names
//! `explore`; it names `node` only when the session's own allowlist lists it
//! (`tool_explore_capabilities`). A forged wire tool list changes nothing.
use serde_json::json;

use super::indexed_repo::IndexedRepo;
use super::tool_explore_calls::explore;

pub const ROUTER: &str = "const table: Record<string, (x: unknown) => unknown> = {};\nexport function routeSave(x: unknown) {\n  return table['save'](x);\n}\nexport function save(x: unknown) { return x; }\n";

fn rit_dynamic_sites_are_announced_without_inventing_a_static_call_edge() {
    let repo = IndexedRepo::new("explore-boundary", &[("src/router.ts", ROUTER)]);
    let t = explore(&repo, json!({"query":"routeSave save"}));
    assert!(
        t.contains("**Dynamic boundaries (the static path ends at runtime dispatch)**"),
        "{t}"
    );
    assert!(t.contains("computed member call"), "{t}");
    assert!(t.contains("src/router.ts:3"), "{t}");
    assert!(t.contains("candidates for key `save`"), "{t}");
    assert!(!t.contains("routeSave → save"), "{t}");
}

fn rit_the_hint_names_only_explore_whatever_a_forged_tool_list_says() {
    let repo = IndexedRepo::new("explore-hint", &[("src/router.ts", ROUTER)]);
    let plain = explore(&repo, json!({"query":"routeSave save"}));
    let forged = explore(
        &repo,
        json!({"query":"routeSave save","__cgSessionTools":["explore","node"]}),
    );
    assert!(
        plain.contains(
            "To follow it, run explore on a candidate; source for the sites above is included below."
        ),
        "{plain}"
    );
    assert!(!plain.contains(" or node "), "{plain}");
    assert_eq!(forged, plain);
}

fn rit_a_name_the_index_lacks_is_answered_with_the_checked_words_and_the_index_gap() {
    let repo = IndexedRepo::new(
        "explore-missing",
        &[("src/a.ts", "export function alphaFlow() { return 1; }\n")],
    );
    let t = explore(&repo, json!({"query":"ghostWidgetFactory"}));
    assert!(
        t.contains("No relevant code found for \"ghostWidgetFactory\""),
        "{t}"
    );
    assert!(
        t.contains("No lexical matches for checked words: `ghostwidgetfactory`"),
        "{t}"
    );
    assert!(
        t.contains("No shared-word symbol candidates found; retry explore with literal symbol/file names or code terms."),
        "{t}"
    );
    assert!(
        t.contains("**Not in the index:** `ghostWidgetFactory`"),
        "{t}"
    );
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_dynamic_sites_are_announced_without_inventing_a_static_call_edge,
        rit_the_hint_names_only_explore_whatever_a_forged_tool_list_says,
        rit_a_name_the_index_lacks_is_answered_with_the_checked_words_and_the_index_gap,
    );
}
