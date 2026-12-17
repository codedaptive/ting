// codechi:test rit
use super::{
    build_explore_miss::build_explore_miss,
    explore_test_fixture::{gather, project},
};
#[test]
fn rit_a_miss_uses_checked_lowercase_words_and_proves_missing_code_names() {
    let fixture = project();
    let project = fixture.open();
    let mut g = gather();
    g.query = "ghostWidgetFactory".into();
    g.match_query = g.query.clone();
    let text = build_explore_miss(&project, &g).unwrap();
    assert!(
        text.contains("No lexical matches for checked words: `ghostwidgetfactory`."),
        "{text}"
    );
    assert!(
        text.contains("**Not in the index:** `ghostWidgetFactory`"),
        "{text}"
    );
}
