// codechi:test rit
//! The type arguments a head gives a supertype.

use super::head_type_arguments::head_type_arguments;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

fn args(text: &str, sup: &str) -> Vec<String> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a/A.cs", text);
    let cls = node(
        "c",
        NodeKind::Class,
        "A",
        "A",
        "a/A.cs",
        Language::Csharp,
        1,
    );
    head_type_arguments(&cls, sup, &ctx)
}

#[test]
fn simple_names_of_the_arguments_given_to_the_named_supertype() {
    assert_eq!(
        args(
            "class A : IntegrationTest<Queries.DatabaseInitializer>, IOther<X> {",
            "IntegrationTest"
        ),
        ["DatabaseInitializer"]
    );
    assert_eq!(
        args("class A : B, IOther<List<X>, Y> {", "IOther"),
        ["List", "Y"]
    );
    assert_eq!(args("class A extends Base<T> {", "Base"), ["T"]);
}

mod integration {
    use super::*;

    #[test]
    fn zit_pin_regex_once_supertype_names_are_escaped_and_distinct() {
        assert_eq!(args("class A : BaseXName<Wrong>, Base.Name<Right> {", "Base.Name"), ["Right"]);
        assert_eq!(args("class A : First<X>, Second<Y> {", "First"), ["X"]);
        assert_eq!(args("class A : First<X>, Second<Y> {", "Second"), ["Y"]);
    }

    #[test]
    fn zit_pin_regex_once_extends_has_ascii_left_boundary() {
        assert_eq!(args("class A _extends Base<Wrong> éextends Base<Right> {", "Base"), ["Right"]);
    }
}

#[test]
fn a_supertype_without_arguments_or_not_named() {
    assert!(args("class A : Base {", "Base").is_empty());
    assert!(args("class A : Base<T> {", "Other").is_empty());
}
