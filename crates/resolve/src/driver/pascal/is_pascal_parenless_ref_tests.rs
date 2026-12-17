// codechi:test rit
use super::is_pascal_parenless_ref;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language, ReferenceKind};

#[test]
fn zut_is_pascal_parenless_ref() {
    let references = ReferenceKind::Edge(EdgeKind::References);
    let rows = [
        (Language::Pascal, references, "{call@TFoo}.Before", true),
        (Language::Pascal, references, "{args}.A.B", true),
        (Language::Pascal, ReferenceKind::Edge(EdgeKind::Calls), "{call@TFoo}.Before", false),
        (Language::Pascal, ReferenceKind::FunctionRef, "{call@TFoo}.Before", false),
        (Language::Typescript, references, "{call@TFoo}.Before", false),
        (Language::Pascal, references, "Before", false),
    ];
    for (language, kind, name, expected) in rows {
        let r = uref("caller", name, kind, "u.pas", language, 1);
        assert_eq!(is_pascal_parenless_ref(&r), expected, "{language:?} {kind:?} {name}");
    }
}
