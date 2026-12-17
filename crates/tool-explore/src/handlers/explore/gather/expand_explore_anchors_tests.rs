// codechi:test rit
use super::super::rendering::explore_render_fixture_tests::gather;
use super::expand_explore_anchors::expand_explore_anchors;
use ::shared::Language;
use ::shared::NodeKind;
use ::tool_support::project::test_project::file_record;
use ::tool_support::project::test_project::node;
use ::tool_support::project::test_project::TestProject;
use ::search::search::paths::QueryLineAnchor;

fn anchor(start: u32, end: u32) -> QueryLineAnchor {
    QueryLineAnchor {
        file: "src/a.ts".into(),
        start,
        end,
    }
}

/// One function `f` at lines 10 to 12 of `src/a.ts`.
fn project_with_f(label: &str) -> TestProject {
    let mut f = node("f", NodeKind::Function, "src/a.ts", Language::Typescript);
    f.start_line = 10;
    f.end_line = 12;
    TestProject::with_rows(
        label,
        &[f],
        &[],
        &[file_record("src/a.ts", Language::Typescript, 1)],
        false,
    )
}

#[test]
fn rit_a_point_inside_a_function_seeds_it_exactly_and_a_point_outside_gets_a_window() {
    let fixture = project_with_f("anchors-point");
    let project = fixture.open();
    let mut g = gather();
    g.anchors = vec![anchor(11, 11), anchor(3, 3)];
    expand_explore_anchors(&project, &mut g);
    assert!(g.exact_ids.contains("f"));
    assert!(g.subgraph.contains("f"));
    let spans: Vec<(u32, u32)> = g.anchor_spans["src/a.ts"]
        .iter()
        .map(|s| (s.start, s.end))
        .collect();
    assert_eq!(spans, [(1, 18)]);
}

#[test]
fn rit_a_range_keeps_its_own_lines_and_is_not_an_exact_seed() {
    let fixture = project_with_f("anchors-range");
    let project = fixture.open();
    let mut g = gather();
    g.anchors = vec![anchor(20, 25)];
    expand_explore_anchors(&project, &mut g);
    assert!(g.exact_ids.is_empty());
    let spans: Vec<(u32, u32)> = g.anchor_spans["src/a.ts"]
        .iter()
        .map(|s| (s.start, s.end))
        .collect();
    assert_eq!(spans, [(20, 25)]);
}
