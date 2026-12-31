// codechi:test rit
use super::explore_seed_substrings::explore_seed_substrings;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::tool_support::project::test_project::node;
use ::tool_support::project::test_project::TestProject;

fn named(name: &str, path: &str) -> Node {
    Node {
        name: name.into(),
        ..node(name, NodeKind::Function, path, Language::Typescript)
    }
}

#[test]
fn rit_camel_substrings_keep_longer_or_boundary_matches_shortest_first_and_at_most_three() {
    let nodes = [
        named("parseWork", "src/a.ts"),
        named("parseWorkItem", "src/a.ts"),
        named("myParseWork", "src/a.ts"),
        named("exParseWorkThing", "src/a.ts"),
        named("parseworkish", "src/a.ts"),
        named("parseWorkHelperLonger", "src/a.ts"),
    ];
    let fixture = TestProject::with_rows("seed-substrings", &nodes, &[], &[], false);
    let found = explore_seed_substrings(&fixture.open(), "parseWork", None).unwrap();
    let names: Vec<&str> = found.iter().map(|n| n.name.as_str()).collect();
    assert_eq!(names, ["myParseWork", "parseworkish", "parseWorkItem"]);
}

#[test]
fn rit_matches_outside_the_focus_are_left_out() {
    let nodes = [named("otherParseWork", "lib/other.ts")];
    let fixture = TestProject::with_rows("seed-substrings-focus", &nodes, &[], &[], false);
    let project = fixture.open();
    let focus = vec!["src".to_string()];
    assert!(
        explore_seed_substrings(&project, "parseWork", Some(focus.as_slice()))
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        explore_seed_substrings(&project, "parseWork", None)
            .unwrap()
            .len(),
        1
    );
}
