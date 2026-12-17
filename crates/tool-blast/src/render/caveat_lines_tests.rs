// codechi:test zit
use super::caveat_lines::caveat_lines;
use crate::test_support::{hit, report};

#[test]
fn a_clean_report_has_no_caveats() {
    assert!(caveat_lines(&report()).is_empty());
}

#[test]
fn deleted_unindexed_and_marked_dependents_each_get_a_line() {
    let mut r = report();
    r.deleted = vec!["a.rs".into(), "b.rs".into()];
    r.unindexed = vec!["x.xyz".into()];
    for id in ["p", "q"] {
        let mut h = hit(id, "lib/p.rs");
        h.questionable = true;
        r.impacted.push(h);
    }
    r.impacted.push(hit("certain", "lib/c.rs"));
    assert_eq!(caveat_lines(&r), [
        "⚠️ 2 deleted files (a.rs, b.rs) — their dependents cannot be computed from a graph built at this commit, since the files are gone from it.",
        "⚠️ 1 changed file not in the graph (x.xyz) — no parser claims the extension, or the index predates the file.",
        "2 dependents reached only through name-matched calls are marked questionable; strict (`--strict`, or `strict: true` over MCP) leaves them out.",
    ]);
}

#[test]
fn one_marked_dependent_is_singular() {
    let mut r = report();
    let mut h = hit("p", "lib/p.rs");
    h.questionable = true;
    r.impacted.push(h);
    assert_eq!(caveat_lines(&r), [
        "1 dependent reached only through name-matched calls is marked questionable; strict (`--strict`, or `strict: true` over MCP) leaves it out.",
    ]);
}
