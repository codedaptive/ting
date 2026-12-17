use tool_explore_gather::ExploreGather;
use search_text::js_length;
use serde_json::Map;
use tool_explore_summary::build_explore_empty_answer;

fn gather() -> ExploreGather {
    ExploreGather {
        query: "alphaFlow".into(),
        match_query: "alphaFlow".into(),
        ..explore_render_fixtures::gather()
    }
}

#[test]
fn a_result_dropped_by_focus_answers_with_the_focus_text_and_no_source() {
    let project = project_fake::FakeProject::new("/fixture");
    let mut g = gather();
    g.focus_dropped = true;
    let focus = vec!["src/other".to_string()];
    let answer = build_explore_empty_answer(&project, &g, &Map::new(), Some(focus.as_slice()), &mut None).unwrap();
    let expected =
        "No results inside this session's focus (src/other). Pass scope: \"repo\" to search the whole repository.";
    assert_eq!(answer.text, expected);
    assert!(answer.emission.files.is_empty());
    assert_eq!(answer.emission.source_bytes, 0);
    assert_eq!(answer.emission.response_bytes, u64::try_from(js_length(expected)).unwrap());
    assert_eq!(answer.emission.query, "alphaFlow");
}

#[test]
fn a_miss_without_focus_explains_the_lexical_miss() {
    let node = graph_reader::contracts::rows::t_node("alphaFlow", shared_model::NodeKind::Function);
    let project = project_fake::FakeProject::with_rows("/fixture", &graph_data::StoreBatch {
        nodes: &[node], ..Default::default()
    }).unwrap();
    let answer = build_explore_empty_answer(&project, &gather(), &Map::new(), None, &mut None).unwrap();
    assert!(answer.text.contains("Matched indexed words: `alphaflow`"));
    assert!(answer.text.starts_with("No relevant code found for \"alphaFlow\""));
    assert!(answer.emission.files.is_empty());
}
