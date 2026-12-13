//! Direct repeated calls of explore re-serve their source. A call carries no session history, so nothing is
//! "already sent earlier".
use serde_json::json;

use super::indexed_repo::IndexedRepo;
use super::tool_explore_calls::explore;

const ALPHA: &str = "export function alphaFlow() { return 1; }\n";

fn rit_repeated_direct_calls_re_serve_the_same_source_every_time() {
    let repo = IndexedRepo::new("explore-repeat", &[("src/a.ts", ALPHA)]);
    let first = explore(&repo, json!({"query":"alphaFlow"}));
    let second = explore(&repo, json!({"query":"alphaFlow"}));
    assert!(
        first.contains("1\texport function alphaFlow() { return 1; }"),
        "{first}"
    );
    assert_eq!(second, first);
    assert!(!second.contains("Already sent earlier"), "{second}");
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_repeated_direct_calls_re_serve_the_same_source_every_time,
    );
}
