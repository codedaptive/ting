// codechi:test zit
use super::module_json::module_json;
use crate::test_support::{hit, module};

#[test]
fn keys_follow_the_fork_module_order_with_symbol_label_source() {
    let mut m = module("lib", vec![hit("x", "lib/x.rs")]);
    m.key = "lib/".into();
    m.from = vec!["src/a.rs".into()];
    assert_eq!(
        module_json(&m).to_string(),
        r#"{"label":"lib","labelSource":"symbol","key":"lib/","files":["lib/x.rs"],"symbols":[{"id":"x","name":"x","kind":"function","path":"lib/x.rs","span":"L1-L2","relation":"calls","depth":1}],"from":["src/a.rs"]}"#
    );
}
