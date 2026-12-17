// codechi:test zut
use super::wrapped_name::wrapped_name;

// 4fdda779 frameworks/react.ts:638-665.

fn name(expression: &str) -> Option<String> {
    wrapped_name(expression)
}

#[test]
fn lone_argument() {
    assert_eq!(name(" observer(Login) ").as_deref(), Some("Login"));
}

#[test]
fn component_ahead_of_options() {
    assert_eq!(name("React.memo(TableBody, areEqual)").as_deref(), Some("TableBody"));
}

#[test]
fn several_arguments_without_a_component_hand_nothing() {
    assert_eq!(name("connect(mapState, mapDispatch)"), None);
}

#[test]
fn last_argument_list_and_nested_wrappers() {
    assert_eq!(name("connect(mapState)(Login)").as_deref(), Some("Login"));
    assert_eq!(name("withTranslation()(withRouter(Login))").as_deref(), Some("Login"));
}

#[test]
fn type_assertion_after_the_call() {
    assert_eq!(name("forwardRef(Combobox) as { x: 1 }").as_deref(), Some("Combobox"));
}

#[test]
fn anything_after_the_call_but_an_assertion_hands_nothing() {
    assert_eq!(name("observer(Login).extra"), None);
}

#[test]
fn no_call_hands_nothing() {
    assert_eq!(name("Login"), None);
    assert_eq!(name("observer()"), None);
}
