// codechi:test rit
use super::test_support::{first_of_kind, with_tree};
use super::vbnet_return_type;
use ::extract_base::tree_sitter::WalkSource;

/// The return type of the one method `declaration` declares.
fn return_of(declaration: &str) -> Option<String> {
    let source = format!("Class C\n    {declaration}\n    End Function\nEnd Class\n");
    let mut out = None;
    with_tree(&source, |root| out = vbnet_return_type(first_of_kind(root, "method_declaration"), &WalkSource::utf8(&source)));
    out
}

#[test]
fn zut_a_class_return_type_is_its_simple_name() {
    assert_eq!(return_of("Function Load() As Foo").as_deref(), Some("Foo"));
    assert_eq!(return_of("Function Qualified() As Ns.Foo").as_deref(), Some("Foo"));
    assert_eq!(return_of("Function Generic() As List(Of Foo)").as_deref(), Some("List"));
    assert_eq!(return_of("Function Nullable() As Foo?").as_deref(), Some("Foo"));
}

#[test]
fn zut_predefined_and_array_types_have_none() {
    assert_eq!(return_of("Function Primitive() As Integer"), None);
    assert_eq!(return_of("Function ArrayValue() As Foo()"), None);
}

#[test]
fn zut_a_sub_has_none() {
    let source = "Class C\n    Sub Go()\n    End Sub\nEnd Class\n";
    with_tree(source, |root| assert_eq!(vbnet_return_type(first_of_kind(root, "method_declaration"), &WalkSource::utf8(source)), None));
}
