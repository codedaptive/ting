use ::tool_nav::handlers::impact::handle_impact;
use ::shared::EdgeKind;
use ::shared::NodeKind;
use ::tool_support::handlers::test_graph::edge;
use ::tool_support::handlers::test_graph::graph_project;
use ::tool_support::handlers::test_graph::symbol;
use serde_json::json;

fn rit_nav_rework_traverses_through_outside_nodes_before_partitioning_the_full_radius() {
    let nodes = [
        symbol("root", NodeKind::Function, "root", "src/root.rs", 1),
        symbol("middle", NodeKind::Function, "middle", "lib/middle.rs", 2),
        symbol("top", NodeKind::Function, "top", "src/top.rs", 3),
    ];
    let edges = [
        edge("middle", "root", EdgeKind::Calls),
        edge("top", "middle", EdgeKind::Calls),
    ];
    let project = graph_project("impact-focus-chain", &nodes, &edges);
    let args = json!({"symbol":"root", "depth":2, "__cgSessionFocus":["src"]});
    let result = handle_impact(&project.open(), args.as_object().unwrap(), None);
    assert!(!result.is_error, "{}", result.content[0].text);
    assert_eq!(result.content[0].text, "**Impact: \"root\" affects 2 symbols**\n\n**src/root.rs:**\nroot:1\n\n**src/top.rs:**\ntop:3\n\n## Outside focus (1)\n\n**lib/middle.rs:**\nmiddle:2\n\nComplete.\nIndex: no revision write 1");
    let args = json!({"symbol":"root", "depth":1, "__cgSessionFocus":["src"]});
    let result = handle_impact(&project.open(), args.as_object().unwrap(), None);
    assert!(result.content[0]
        .text
        .starts_with("**Impact: \"root\" affects 1 symbols**"));
    assert!(!result.content[0].text.contains("top:3"));
}

fn rit_nav_rework_ambiguity_and_file_narrowing_partition_each_definition_separately() {
    let nodes = [
        symbol("a", NodeKind::Function, "shared", "src/a.rs", 1),
        symbol("b", NodeKind::Function, "shared", "lib/b.rs", 2),
    ];
    let project = graph_project("impact-focus-groups", &nodes, &[]);
    let opened = project.open();
    let args = json!({"symbol":"shared", "__cgSessionFocus":["src"]});
    let result = handle_impact(&opened, args.as_object().unwrap(), None);
    let text = &result.content[0].text;
    assert!(
        text.contains(
            "No impact found in the index for \"shared (lib/b.rs:2)\"\n\n## Outside focus (1)"
        ),
        "{text}"
    );
    assert!(
        text.contains("**Impact: \"shared (src/a.rs:1)\" affects 1 symbols**"),
        "{text}"
    );
    let args = json!({"symbol":"shared", "file":"lib/b.rs", "__cgSessionFocus":["src"]});
    let result = handle_impact(&opened, args.as_object().unwrap(), None);
    assert_eq!(result.content[0].text, "No impact found in the index for \"shared\"\n\n## Outside focus (1)\n\n**lib/b.rs:**\nshared:2\n\nComplete.\nIndex: no revision write 1");
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_nav_rework_traverses_through_outside_nodes_before_partitioning_the_full_radius,
        rit_nav_rework_ambiguity_and_file_narrowing_partition_each_definition_separately,
    );
}
