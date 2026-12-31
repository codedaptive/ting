// codechi:test rit
//! Port of resolution.test.ts `preferCallSiteFile` cases: the call site's own file first, order kept.

use super::prefer_call_site_file;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

fn named(id: &str, file: &str) -> ::shared::Node {
    node(
        id,
        NodeKind::Function,
        "f",
        &format!("{file}::f"),
        file,
        Language::Python,
        1,
    )
}

fn ids(nodes: &[::shared::Node]) -> Vec<&str> {
    nodes.iter().map(|n| n.id.as_str()).collect()
}

#[test]
fn the_call_sites_file_moves_to_the_front() {
    let out = prefer_call_site_file(
        vec![
            named("a", "a.py"),
            named("b", "b.py"),
            named("c", "c.py"),
            named("b2", "b.py"),
        ],
        "b.py",
    );
    assert_eq!(ids(&out), ["b", "b2", "a", "c"]);
}

#[test]
fn no_change_without_a_same_file_candidate_or_with_one_candidate() {
    assert_eq!(
        ids(&prefer_call_site_file(
            vec![named("a", "a.py"), named("c", "c.py")],
            "b.py"
        )),
        ["a", "c"]
    );
    assert_eq!(
        ids(&prefer_call_site_file(vec![named("a", "a.py")], "a.py")),
        ["a"]
    );
    assert!(prefer_call_site_file(Vec::new(), "a.py").is_empty());
}
