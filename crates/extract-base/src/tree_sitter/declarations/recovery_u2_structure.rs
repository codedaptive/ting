// codechi:test zit
//! Recovery U2, structure: the pinned ordinary type alias (`type_item` in Rust) creates its node and its value's
//! references, then does not skip its children, so a call in the value stays with the enclosing owner; the alias scope
//! is restored for the next declaration. An interface method signature is a method, a class-like owner.

use super::native_fixture::Native;
use super::observe::{extract_checked, kinds_named, node_named, refs_from};
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;

fn rust_aliases() -> Native {
    let mut native = Native::new("rust", Language::Rust);
    native.functions = &["function_item"];
    native.aliases = &["type_item"];
    native
}

// Guard, covered: an ordinary alias is a type alias node.
#[test]
fn recovery_u2_an_ordinary_alias_is_a_type_alias_node() {
    let result = extract_checked("src/test.rs", "type Buf = [u8; 2];", &rust_aliases());
    assert_eq!(kinds_named(&result, "Buf"), [NodeKind::TypeAlias]);
}

// Expected: the pinned ordinary alias returns skipChildren=false, so the call in `[u8; make()]` is visited under the
// file.
#[test]
fn recovery_u2_a_call_inside_an_ordinary_alias_value_stays_with_the_enclosing_owner() {
    let result = extract_checked(
        "src/test.rs",
        "fn make() -> usize { 1 } type Buf = [u8; make()];",
        &rust_aliases(),
    );
    assert_eq!(refs_from(&result, "test.rs", EdgeKind::Calls), ["make"]);
}

// Guard, covered: the alias scope is popped before the next declaration, so `after` is qualified by the file alone.
#[test]
fn recovery_u2_the_alias_scope_is_restored_for_the_next_declaration() {
    let result = extract_checked(
        "src/test.rs",
        "type Buf = [u8; 2]; fn after() {}",
        &rust_aliases(),
    );
    assert_eq!(
        node_named(&result, "after").map(|n| n.qualified_name.as_str()),
        Some("after")
    );
}

// Guard, covered: a method signature inside an interface, a class-like owner, mints a method.
#[test]
fn recovery_u2_a_method_signature_inside_an_interface_is_a_method() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.interfaces = &["interface_declaration"];
    native.methods = &["method_signature"];
    let result = extract_checked("src/test.ts", "interface I { m(): void; }", &native);
    assert_eq!(kinds_named(&result, "m"), [NodeKind::Method]);
}
