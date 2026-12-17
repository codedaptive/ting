// codechi:test rit
use super::test_support::{first_of_kind, with_tree};
use super::vb_receiver_path;
use ::extract_base::tree_sitter::WalkSource;

/// The receiver path of the `initializer` of the declaration `Dim v = <expression>` in a method body.
fn path_of(expression: &str) -> Option<String> {
    let source = format!("Class C\n    Sub M()\n        Dim v = {expression}\n    End Sub\nEnd Class\n");
    let mut out = None;
    with_tree(&source, |root| {
        let initializer = first_of_kind(root, "variable_declarator").child_by_field_name("initializer").unwrap();
        out = vb_receiver_path(initializer, &WalkSource::utf8(&source));
    });
    out
}

#[test]
fn zut_names_and_self_keywords() {
    assert_eq!(path_of("x").as_deref(), Some("x"));
    assert_eq!(path_of("Me").as_deref(), Some("Me"));
    assert_eq!(path_of("MyBase").as_deref(), Some("MyBase"));
    assert_eq!(path_of("MyClass").as_deref(), Some("MyClass"));
    assert_eq!(path_of("(x)").as_deref(), Some("x"));
}

#[test]
fn zut_member_chains_join_with_dots() {
    assert_eq!(path_of("Me._h.Title").as_deref(), Some("Me._h.Title"));
    assert_eq!(path_of("user.Settings").as_deref(), Some("user.Settings"));
}

#[test]
fn zut_written_types_are_braced() {
    assert_eq!(path_of("DirectCast(o, Holder)").as_deref(), Some("{Holder}"));
    assert_eq!(path_of("New Holder()").as_deref(), Some("{Holder}"));
    assert_eq!(path_of("New Holder With {.X = 1}").as_deref(), Some("{Holder}"));
}

#[test]
fn zut_dotnet_and_builtin_types_have_no_path() {
    assert_eq!(path_of("DirectCast(o, System.Windows.Forms.Control)"), None);
    assert_eq!(path_of("DirectCast(o, String)"), None);
    assert_eq!(path_of("New Sites.Holder"), None);
}

#[test]
fn zut_calls_and_indexes_have_no_path() {
    assert_eq!(path_of("Me.Box(1).Size"), None);
    assert_eq!(path_of("Foo(Of Integer)()"), None);
    assert_eq!(path_of("1"), None);
}

#[test]
fn zut_a_with_member_reads_through_its_block() {
    let source = "Class C\n    Sub M(x As Holder)\n        With x.Inner\n            .Value = 1\n        End With\n    End Sub\nEnd Class\n";
    with_tree(source, |root| {
        let read = first_of_kind(root, "with_member_access_expression");
        assert_eq!(vb_receiver_path(read, &WalkSource::utf8(source)).as_deref(), Some("x.Inner.Value"));
    });
}
