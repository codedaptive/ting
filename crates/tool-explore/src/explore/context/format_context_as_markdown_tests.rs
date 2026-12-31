// codechi:test rit
use super::expand_context_tests::n;
use super::*;
use ::shared::NodeKind;
use ::graph::graph::traversal::Subgraph;
#[test]
fn generated_entries_sort_last_and_related_generated_symbols_disappear() {
    let mut sub = Subgraph::default();
    for id in ["generated", "real", "noise"] {
        sub.insert(n(id, NodeKind::Function));
    }
    sub.roots = vec!["generated".into(), "real".into()];
    let c = build_task_context(
        "q",
        sub,
        &BuildContextOptions {
            include_code: false,
            ..Default::default()
        },
        &mut |_| panic!("no source"),
    )
    .unwrap();
    let md = format_context_as_markdown(&c, &|p| p != "src/real.rs");
    assert!(md.find("**real**").unwrap() < md.find("**generated**").unwrap());
    assert!(!md.contains("noise"));
    assert!(!md.contains("### Code"));
}
