// codechi:test zit
use super::area_json::area_json;
use crate::blast::AreaTests;
use crate::test_support::area;

#[test]
fn keys_follow_the_fork_area_order_with_symbol_label_source() {
    let mut a = area("core", AreaTests::Stale);
    a.files = vec!["src/a.rs".into()];
    a.seeds = 2;
    a.test_files = vec!["tests/a.rs".into()];
    a.reached = 1;
    a.behavioural = 2;
    a.unreached = vec!["g".into()];
    a.seed_names = vec!["f".into(), "g".into()];
    assert_eq!(
        area_json(&a).to_string(),
        r#"{"label":"core","labelSource":"symbol","key":"core/","files":["src/a.rs"],"seeds":2,"tests":"stale","testFiles":["tests/a.rs"],"changedTestFiles":[],"reached":1,"behavioural":2,"unreached":["g"],"seedNames":["f","g"]}"#
    );
}
