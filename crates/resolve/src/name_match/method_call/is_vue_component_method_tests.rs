// codechi:test rit
//! Methods a Vue Options API component declares for itself.

use super::is_vue_component_method::is_vue_component_method;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

fn vue(kind: NodeKind, qualified: &str, file: &str) -> bool {
    let name = qualified.rsplit("::").next().unwrap();
    is_vue_component_method(&node("m", kind, name, qualified, file, Language::Javascript, 5))
}

#[test]
fn zut_a_method_named_after_its_vue_file_is_the_components() {
    // name-matcher.ts:25612-25615: `<basename>::<name>` in a `.vue` file.
    assert!(vue(NodeKind::Method, "index::handleLogin", "index.vue"));
    assert!(vue(NodeKind::Method, "Login::submit", "src/views/Login.vue"));
}

#[test]
fn zut_another_owner_file_or_kind_is_not() {
    assert!(!vue(NodeKind::Method, "Form::handleLogin", "index.vue"));
    assert!(!vue(NodeKind::Method, "index::handleLogin", "index.js"));
    assert!(!vue(NodeKind::Function, "index::handleLogin", "index.vue"));
    assert!(!vue(NodeKind::Method, "views::index::handleLogin", "src/views/index.vue"));
}
