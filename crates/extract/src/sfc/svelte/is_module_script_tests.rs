// codechi:test zut
use super::is_module_script;

#[test]
fn context_module_and_a_bare_module_attribute_are_module_scripts() {
    assert!(is_module_script(br#" context="module""#));
    assert!(is_module_script(b" context = 'module'"));
    assert!(is_module_script(b" module"));
    assert!(is_module_script(b" lang=\"ts\" module "));
    assert!(is_module_script(b"module=true"));
}

#[test]
fn other_attributes_are_instance_scripts() {
    assert!(!is_module_script(b""));
    assert!(!is_module_script(br#" lang="ts""#));
    assert!(!is_module_script(b" data-module"));
    assert!(!is_module_script(b" modules"));
    assert!(!is_module_script(br#" context="client""#));
}
