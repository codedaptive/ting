// codechi:test zit
//! `read_default_export`: named, anonymous and expression defaults.

use super::default_value::DefaultValue;
use super::read_default_export::read_default_export;

fn named(name: &str, name_at: usize, declared: bool) -> Option<DefaultValue> {
    Some(DefaultValue::Named {
        name: name.into(),
        name_at,
        declared,
    })
}

#[test]
fn a_function_or_class_declaration_gives_its_name_and_where_it_starts() {
    assert_eq!(
        read_default_export("function Vans() {}", 0),
        named("Vans", 9, true)
    );
    assert_eq!(
        read_default_export("async function* gen() {}", 0),
        named("gen", 16, true)
    );
    assert_eq!(
        read_default_export("abstract class Store {}", 0),
        named("Store", 15, true)
    );
}

#[test]
fn a_function_class_or_arrow_without_a_name_is_anonymous() {
    for code in [
        "function () {}",
        "class {}",
        "class extends Base {}",
        "x => x",
        "async y => y",
        "(a, b) => a",
        "(a): JSX.Element => a",
    ] {
        assert_eq!(
            read_default_export(code, 0),
            Some(DefaultValue::Anonymous),
            "{code}"
        );
    }
}

#[test]
fn a_binding_alone_on_its_line_is_named_but_not_declared() {
    assert_eq!(read_default_export("Home;\n", 0), named("Home", 0, false));
    assert_eq!(read_default_export("Home", 0), named("Home", 0, false));
}

#[test]
fn any_other_expression_is_neither() {
    for code in [
        "memo(Card)",
        "new Service()",
        "{ a: 1 }",
        "(Foo)",
        "Foo.bar;\n",
    ] {
        assert_eq!(read_default_export(code, 0), None, "{code}");
    }
}

#[test]
fn reads_from_the_given_offset() {
    assert_eq!(
        read_default_export("export default Home;", 15),
        named("Home", 15, false)
    );
}
