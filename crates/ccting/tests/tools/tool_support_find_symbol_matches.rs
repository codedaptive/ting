// codechi:test rit
use ::shared::Node;
use ::shared::NodeKind;
use ::tool_support::handlers::test_graph::graph_project;
use ::tool_support::handlers::test_graph::symbol;

use ::tool_support::handlers::symbols::find_symbol_matches::find_symbol_matches;

fn ids(nodes: &[Node]) -> Vec<&str> {
    nodes.iter().map(|n| n.id.as_str()).collect()
}

#[test]
fn rit_a_bare_name_gives_every_exact_definition_keepers_first() {
    let nodes = [
        symbol("g", NodeKind::Function, "poll", "gen/poll.pb.go", 1),
        symbol("a", NodeKind::Method, "poll", "src/a.rs", 9),
        symbol("b", NodeKind::Method, "poll", "src/b.rs", 4),
    ];
    let project = graph_project("matches-exact", &nodes, &[]);
    assert_eq!(
        ids(&find_symbol_matches(&project.open(), "poll")),
        ["a", "b", "g"]
    );
}

#[test]
fn rit_a_bare_name_with_no_exact_match_takes_the_top_search_hit() {
    let nodes = [symbol(
        "a",
        NodeKind::Function,
        "harness_poll",
        "src/a.rs",
        9,
    )];
    let project = graph_project("matches-fuzzy", &nodes, &[]);
    assert_eq!(ids(&find_symbol_matches(&project.open(), "harness")), ["a"]);
}

#[test]
fn rit_a_qualified_name_with_no_match_is_nothing() {
    let nodes = [symbol("a", NodeKind::Function, "poll", "src/a.rs", 9)];
    let project = graph_project("matches-qualified", &nodes, &[]);
    assert!(find_symbol_matches(&project.open(), "Harness::poll").is_empty());
}
