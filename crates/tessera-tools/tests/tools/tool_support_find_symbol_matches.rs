use ::shared::Node;
use ::shared::NodeKind;
use ::tool_support::handlers::test_graph::graph_project;
use ::tool_support::handlers::test_graph::symbol;

use ::tool_support::handlers::symbols::find_symbol_matches::find_symbol_matches;

fn matches(label: &str, nodes: &[Node], query: &str, expected: &[&str]) {
    let project = graph_project(label, nodes, &[]);
    let found = find_symbol_matches(&project.open(), query);
    let ids: Vec<_> = found.iter().map(|node| node.id.as_str()).collect();
    assert_eq!(ids, expected);
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    rows!(cases, matches;
        rit_a_bare_name_gives_every_exact_definition_keepers_first: (
            "matches-exact",
            &[
                symbol("g", NodeKind::Function, "poll", "gen/poll.pb.go", 1),
                symbol("a", NodeKind::Method, "poll", "src/a.rs", 9),
                symbol("b", NodeKind::Method, "poll", "src/b.rs", 4),
            ],
            "poll", &["a", "b", "g"],
        ),
        rit_a_bare_name_with_no_exact_match_takes_the_top_search_hit: (
            "matches-fuzzy", &[symbol("a", NodeKind::Function, "harness_poll", "src/a.rs", 9)],
            "harness", &["a"],
        ),
        rit_a_qualified_name_with_no_match_is_nothing: (
            "matches-qualified", &[symbol("a", NodeKind::Function, "poll", "src/a.rs", 9)],
            "Harness::poll", &[],
        ),
    );
}
