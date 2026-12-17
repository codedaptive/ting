// codechi:test zit
//! Metadata pinned by running fork-extract on Metadata.vb; languages_vbnet.ts:25-44,90-101.
use ::shared::{NodeKind, Visibility};
use super::vbnet_support::{extract, node};

const SOURCE: &str = "Class Meta\n    private hidden As Integer\n    PROTECTED inherited As Integer\n    friend inside As Integer\n    Dim normal As Integer\n    Shared cache As Integer\n    Const Count As Integer = 1\n    Shared ReadOnly Limit As Integer = 2\n    Public Async Function Load() As Foo\n    End Function\n    Function Generic() As List(Of Foo)\n    End Function\n    Function Qualified() As Ns.Foo\n    End Function\n    Function Primitive() As Integer\n    End Function\n    Function ArrayValue() As Foo()\n    End Function\n    Sub Go()\n    End Sub\nEnd Class\n";

#[test]
fn zit_vbnet_visibility_modifiers_are_case_insensitive() {
    let r = extract(SOURCE);
    for (name, visibility) in [("hidden", Visibility::Private), ("inherited", Visibility::Protected), ("inside", Visibility::Internal), ("normal", Visibility::Public)] {
        assert_eq!(node(&r, NodeKind::Field, name).visibility, Some(visibility), "{name}");
    }
}

#[test]
fn zit_vbnet_shared_static_metadata() {
    let r = extract(SOURCE);
    assert_eq!(node(&r, NodeKind::Field, "cache").is_static, Some(true));
    assert_eq!(node(&r, NodeKind::Field, "hidden").is_static, Some(false));
    assert_eq!(node(&r, NodeKind::Field, "Limit").is_static, Some(true));
}

#[test]
fn zit_vbnet_const_and_shared_readonly_fields() {
    let r = extract(SOURCE);
    let count = node(&r, NodeKind::Field, "Count");
    assert_eq!((count.signature.as_deref(), count.start_line, count.end_line), (Some("Const Count"), 7, 7));
    let limit = node(&r, NodeKind::Field, "Limit");
    assert_eq!((limit.signature.as_deref(), limit.start_line, limit.end_line), (Some("Shared Limit"), 8, 8));
}

#[test]
fn zit_vbnet_async_method_metadata() {
    let r = extract(SOURCE);
    assert_eq!(node(&r, NodeKind::Method, "Load").is_async, Some(true));
    assert_eq!(node(&r, NodeKind::Method, "Go").is_async, Some(false));
}

#[test]
fn zit_vbnet_return_type_normalization() {
    let r = extract(SOURCE);
    for (name, ty) in [("Load", Some("Foo")), ("Generic", Some("List")), ("Qualified", Some("Foo")), ("Primitive", None), ("ArrayValue", None), ("Go", None)] {
        assert_eq!(node(&r, NodeKind::Method, name).return_type.as_deref(), ty, "{name}");
    }
}
