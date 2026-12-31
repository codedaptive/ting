// codechi:test rit
use super::initializer_of::initializer_of;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

#[test]
fn initializer_of_cases() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "a.ts",
        concat!(
            "value = condition ? ",
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "moreName : fallback"
        ),
    );
    let rows = [
        ("member", "owner.value", Some("= other"), None),
        ("no signature", "value", None, None),
        ("no prefix", "value", Some("other"), None),
        ("object", "value", Some("= { item: other }"), None),
        ("array", "value", Some("= [other]"), None),
        ("single quote", "value", Some("= 'other'"), None),
        ("double quote", "value", Some("= \"other\""), None),
        ("template", "value", Some("= `other`"), None),
        ("number", "value", Some("= 42"), None),
        ("new", "value", Some("= new Thing()"), None),
        ("short", "value", Some("= fns.join"), Some("fns.join")),
        (
            "cut-off open call",
            "value",
            Some(concat!(
                "= wrap(",
                "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                "..."
            )),
            None,
        ),
        (
            "cut-off conditional",
            "value",
            Some(concat!(
                "= condition ? ",
                "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                "..."
            )),
            Some(concat!(
                " condition ? ",
                "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                "moreName : fallback"
            )),
        ),
    ];
    for (label, qualified_name, signature, expected) in rows {
        let mut value = node("value", NodeKind::Constant, "value", qualified_name, "a.ts", Language::Typescript, 1);
        value.end_line = 1;
        value.signature = signature.map(str::to_owned);
        assert_eq!(initializer_of(&value, &ctx).as_deref(), expected, "{label}");
    }
}
