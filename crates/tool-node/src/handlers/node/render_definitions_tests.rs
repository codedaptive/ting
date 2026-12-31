// codechi:test rit
use ::shared::Node;
use ::shared::NodeKind;
use ::tool_support::handlers::test_graph::source_project;
use ::tool_support::handlers::test_graph::symbol;

use super::render_definitions::render_definitions;

/// A project with every poll's file on disk as indexed.
fn polls_project(label: &str, nodes: &[Node]) -> ::tool_support::project::test_project::TestProject {
    let sources: Vec<(String, &str)> = nodes
        .iter()
        .map(|n| (n.file_path.clone(), "fn poll() {}\n"))
        .collect();
    let borrowed: Vec<(&str, &str)> = sources.iter().map(|(p, t)| (p.as_str(), *t)).collect();
    source_project(label, &borrowed, nodes, &[])
}

fn shown_files<'a>(shown: &[&'a Node]) -> Vec<&'a str> {
    shown.iter().map(|n| n.file_path.as_str()).collect()
}

fn polls(count: usize) -> Vec<Node> {
    (0..count)
        .map(|i| Node {
            end_line: 1,
            ..symbol(
                &format!("p{i:02}"),
                NodeKind::Method,
                "poll",
                &format!("src/p{i:02}.rs"),
                1,
            )
        })
        .collect()
}

#[test]
fn without_code_every_definition_is_listed_by_place() {
    let nodes = polls(2);
    let project = source_project("definitions-list", &[], &nodes, &[]);
    let opened = project.open();
    let (text, shown) = render_definitions(&opened, &::tool_support::folder::sparse_top_of(&::shared::git::default_vcs(), project.root()), "poll", &nodes, false);
    assert_eq!(shown_files(&shown), ["src/p00.rs", "src/p01.rs"]);
    assert_eq!(
        text,
        "**2 definitions named \"poll\"**\n\nRe-query with `includeCode: true` to get every body in one call — no need to pick one first.\n\n\
         - `poll` (method) — src/p00.rs:1\n- `poll` (method) — src/p01.rs:1"
    );
}

#[test]
fn rit_with_code_up_to_sixteen_bodies_come_whole_and_the_rest_are_listed() {
    let nodes = polls(18);
    let project = polls_project("definitions-code", &nodes);
    let opened = project.open();
    let (text, shown) = render_definitions(&opened, &::tool_support::folder::sparse_top_of(&::shared::git::default_vcs(), project.root()), "poll", &nodes, true);
    assert_eq!(shown.len(), 18);
    assert!(text.starts_with("**18 definitions named \"poll\"**\nReturning 16 in full; 2 more listed below — pick the one you need (no Read required).\n\n**poll** (method)"), "{text}");
    assert_eq!(text.matches("\n\n---\n\n").count(), 15);
    assert!(text.contains("```rust\n1\tfn poll() {}\n```"), "{text}");
    assert!(text.ends_with(
        "**Other definitions**\n- `poll` (method) — src/p16.rs:1\n- `poll` (method) — src/p17.rs:1\n\n\
         > Need one of these in full? Call node again with `file` (e.g. `\"p16.rs\"`) or `line` — do NOT Read it."
    ), "{text}");
}

#[test]
fn with_code_a_definition_folded_past_the_list_is_not_shown() {
    let nodes = polls(40);
    let project = polls_project("definitions-folded", &nodes);
    let opened = project.open();
    let (text, shown) = render_definitions(&opened, &::tool_support::folder::sparse_top_of(&::shared::git::default_vcs(), project.root()), "poll", &nodes, true);
    assert!(text.contains("- … +4 more"), "{text}");
    assert_eq!(shown.len(), 36);
    assert_eq!(shown_files(&shown[34..]), ["src/p34.rs", "src/p35.rs"]);
}
