// codechi:test rit
use super::collect_decorator_names::collect_decorator_names;
use super::test_support::with_first;
use ::extract_base::tree_sitter::WalkSource;

fn names(source: &str, kind: &str) -> Vec<String> {
    with_first(source, kind, |node| collect_decorator_names(node, &WalkSource::utf8(source)))
}

// decorators written on the declaration itself, in order.
#[test]
fn zut_direct_decorators_are_collected_in_order() {
    assert_eq!(names("@Entry\n@Component\nstruct Screen {}\n", "struct_declaration"), ["Entry", "Component"]);
}

// a call decorator is named by its callee.
#[test]
fn zut_a_call_decorator_is_named_by_its_callee() {
    assert_eq!(names("struct S { @Prop @Watch('x') v: string = '' }\n", "public_field_definition"), ["Prop", "Watch"]);
}

// `@Component` before `export struct X` sits on the export statement, so it is a preceding sibling.
#[test]
fn zut_a_preceding_sibling_decorator_is_collected() {
    assert_eq!(names("@Component export struct Exported {}\n", "struct_declaration"), ["Component"]);
}

// an earlier declaration's decorators never leak into an undecorated one after it.
#[test]
fn zut_an_earlier_declarations_decorators_never_leak_in() {
    let source = "struct S {\n  @Builder renderItem() {}\n  plain() {}\n}\n";
    let per_method = with_first(source, "struct_body", |body| {
        body.named_children(&mut body.walk())
            .filter(|n| n.kind() == "method_definition")
            .map(|method| collect_decorator_names(method, &WalkSource::utf8(source)))
            .collect::<Vec<_>>()
    });
    assert_eq!(per_method, [vec!["Builder".to_string()], vec![]]);
}
