// codechi:test zit
//! Recovery U2, method classification: the pinned `classifyMethodNode` result decides the minted kind. A skip mints
//! nothing and leaves the children walked under the enclosing class; a method or a property mints its own kind.
//! All three are guards on covered behaviour.

use super::native_fixture::Native;
use super::observe::{extract_checked, kinds_named, refs_from};
use crate::tree_sitter::LanguageHooks;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::tree_sitter::Node;

struct Classify(Option<NodeKind>);
impl LanguageHooks for Classify {
    fn classify_method(&self, _node: Node) -> Option<NodeKind> {
        self.0
    }
}

fn classified(kind: Option<NodeKind>) -> Native {
    let mut native = Native::new("typescript", Language::Typescript);
    native.classes = &["class_declaration"];
    native.methods = &["method_definition"];
    native.hooks = Box::new(Classify(kind));
    native
}

const CLASS: &str = "class A { m() { target(); } }";

// Guard, covered: a skipped method mints nothing, and its body's call attributes to the enclosing class.
#[test]
fn recovery_u2_a_skipped_method_mints_nothing_and_its_calls_stay_with_the_class() {
    let result = extract_checked("src/test.ts", CLASS, &classified(None));
    assert!(kinds_named(&result, "m").is_empty());
    assert_eq!(refs_from(&result, "A", EdgeKind::Calls), ["target"]);
}

// Guard, covered: a method classification mints a method under the class.
#[test]
fn recovery_u2_a_method_classification_mints_a_method() {
    let result = extract_checked("src/test.ts", CLASS, &classified(Some(NodeKind::Method)));
    assert_eq!(kinds_named(&result, "m"), [NodeKind::Method]);
}

// Guard, covered: a property classification mints a property, not a method.
#[test]
fn recovery_u2_a_property_classification_mints_a_property() {
    let result = extract_checked("src/test.ts", CLASS, &classified(Some(NodeKind::Property)));
    assert_eq!(kinds_named(&result, "m"), [NodeKind::Property]);
}
