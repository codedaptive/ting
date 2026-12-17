// codechi:test rit
//! `is_object_literal_owner`: a JS-family constant or variable initialized with an object literal.

use super::is_object_literal_owner::is_object_literal_owner;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
fn zut_is_object_literal_owner_by_kind_language_and_signature() {
    for (kind, language, signature, expected) in [
        (NodeKind::Constant, Language::Javascript, Some("= { a: 1 }"), true),
        (NodeKind::Variable, Language::Typescript, Some("=\n  {"), true),
        (NodeKind::Variable, Language::Vue, Some("={}"), true),
        (NodeKind::Constant, Language::Javascript, Some("= foo({})"), false),
        (NodeKind::Constant, Language::Javascript, Some(": T = {}"), false),
        (NodeKind::Constant, Language::Javascript, None, false),
        (NodeKind::Function, Language::Javascript, Some("= {"), false),
        (NodeKind::Constant, Language::Python, Some("= {"), false),
        (NodeKind::Constant, Language::Arkts, Some("= {"), false),
    ] {
        let mut n = node("n", kind, "n", "n", "a.js", language, 1);
        n.signature = signature.map(str::to_owned);
        assert_eq!(is_object_literal_owner(&n), expected, "{kind:?} {language:?} {signature:?}");
    }
}
