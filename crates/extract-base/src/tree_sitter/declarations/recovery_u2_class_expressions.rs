// codechi:test zit
//! Recovery U2, class expressions: the pinned extractClass gives a `class` expression (not a declaration) its head as
//! its signature, `class Named extends Base`, and never exports it by its own name (`isExported` is false even under an
//! export statement). The fixture configures the export ancestor as the metadata hook it needs.

use super::native_fixture::{ExportAncestor, Native};
use super::observe::{extract_checked, node_named};
use ::shared::Language;

fn class_expressions() -> Native {
    let mut native = Native::new("typescript", Language::Typescript);
    native.classes = &["class"];
    native
}

// Expected: the pinned class expression carries its head, the text up to its body, as its signature.
#[test]
fn recovery_u2_a_class_expression_signature_is_its_head_up_to_the_body() {
    let result = extract_checked(
        "src/test.ts",
        "const K = class Named extends Base {};",
        &class_expressions(),
    );
    assert_eq!(
        node_named(&result, "Named").and_then(|n| n.signature.as_deref()),
        Some("class Named extends Base")
    );
}

// Expected: the pinned class expression is not exported by its own name, so the flag is false even under an export.
#[test]
fn recovery_u2_an_exported_class_expression_is_still_not_exported_by_its_name() {
    let mut native = class_expressions();
    native.metadata = Box::new(ExportAncestor);
    let result = extract_checked("src/test.ts", "export const K = class Named {};", &native);
    assert_eq!(
        node_named(&result, "Named").map(|n| n.is_exported),
        Some(Some(false))
    );
}
