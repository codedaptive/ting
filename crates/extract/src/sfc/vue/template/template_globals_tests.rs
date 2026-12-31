// codechi:test zut
use super::TEMPLATE_GLOBALS;

#[test]
fn holds_vue_s_allow_list_once_each() {
    let mut names = TEMPLATE_GLOBALS.to_vec();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), TEMPLATE_GLOBALS.len());
    assert!(["Math", "JSON", "Date", "console"].iter().all(|g| TEMPLATE_GLOBALS.contains(g)));
}
