// codechi:test zit
// Fork 4fdda779 languages/typescript.ts:108-143: `declare module 'x'` and `declare global` bodies export, unless
// the body holds an export declaration; `declare namespace` does not.
use super::is_ambient_export::is_ambient_export;
use super::parse_tsjs::{first_of_kind, parse};

fn interface_is_ambient_export(source: &str) -> bool {
    let tree = parse("typescript", source);
    is_ambient_export(first_of_kind(tree.root_node(), "interface_declaration"))
}

#[test]
fn module_and_global_bodies_export() {
    assert!(interface_is_ambient_export("declare module 'x' { interface X {} }"));
    assert!(interface_is_ambient_export("declare global { interface Window {} }"));
}

#[test]
fn export_declaration_in_body_turns_it_off() {
    assert!(!interface_is_ambient_export("declare module 'x' { interface X {} export {}; }"));
}

#[test]
fn namespaces_and_plain_declarations_do_not_export() {
    assert!(!interface_is_ambient_export("declare namespace N { interface X {} }"));
    assert!(!interface_is_ambient_export("interface X {}"));
}
