// codechi:test rit
use super::build_explore_empty_answer::build_explore_empty_answer;
use super::explore_test_fixture::{gather, project};
use ::search::search::js_length;
use serde_json::Map;

#[test]
fn rit_a_result_dropped_by_focus_answers_with_the_focus_text_and_no_source() {
    let fixture = project();
    let project = fixture.open();
    let mut g = gather();
    g.focus_dropped = true;
    let focus = vec!["src/other".to_string()];
    let answer =
        build_explore_empty_answer(&project, &g, &Map::new(), Some(focus.as_slice()), &mut None)
            .unwrap();
    let expected = "No results inside this session's focus (src/other). Pass scope: \"repo\" to search the whole repository.";
    assert_eq!(answer.text, expected);
    assert!(answer.emission.files.is_empty());
    assert_eq!(answer.emission.source_bytes, 0);
    assert_eq!(
        answer.emission.response_bytes,
        u64::try_from(js_length(expected)).unwrap()
    );
    assert_eq!(answer.emission.query, "alphaFlow");
}

#[test]
fn rit_a_miss_without_focus_explains_the_lexical_miss() {
    let fixture = project();
    let project = fixture.open();
    let answer =
        build_explore_empty_answer(&project, &gather(), &Map::new(), None, &mut None).unwrap();
    assert!(answer
        .text
        .starts_with("No relevant code found for \"alphaFlow\""));
    assert!(answer.emission.files.is_empty());
}
