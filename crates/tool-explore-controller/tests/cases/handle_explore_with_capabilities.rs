use crate::explore_test_fixture::project;
use tool_explore_controller::handle_explore_with_capabilities;
#[test]
fn a_trusted_listing_does_not_bypass_required_query_validation() {
    let fixture = project();
    let answer = handle_explore_with_capabilities(
        &fixture.open(),
        &serde_json::Map::new(),
        None,
        true,
        &Default::default(),
    );
    assert!(answer.is_error);
    assert_eq!(answer.content[0].text, "Error: query must be a non-empty string");
}
