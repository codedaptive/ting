// codechi:test zit
use super::{fn_ref_rule, CaptureMode};
use ::shared::Language;
#[test]
fn only_value_containers_dispatch() {
    assert_eq!(
        fn_ref_rule(Language::Typescript, "arguments"),
        Some((CaptureMode::Args, None))
    );
    assert_eq!(
        fn_ref_rule(Language::Typescript, "variable_declarator"),
        Some((CaptureMode::Varinit, Some("value")))
    );
    assert_eq!(fn_ref_rule(Language::Typescript, "identifier"), None);
    assert_eq!(fn_ref_rule(Language::Erlang, "arguments"), None);
}
