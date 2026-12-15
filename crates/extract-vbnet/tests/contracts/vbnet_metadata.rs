//! Metadata pinned by running fork-extract on Metadata.vb; languages_vbnet.ts:25-44,90-101.
use ::shared_model::{NodeKind, Visibility};
use super::vbnet_support::{extract, node};

const SOURCE: &str = "Class Meta\n    private hidden As Integer\n    PROTECTED inherited As Integer\n    friend inside As Integer\n    Dim normal As Integer\n    Shared cache As Integer\n    Const Count As Integer = 1\n    Shared ReadOnly Limit As Integer = 2\n    Public Async Function Load() As Foo\n    End Function\n    Function Generic() As List(Of Foo)\n    End Function\n    Function Qualified() As Ns.Foo\n    End Function\n    Function Primitive() As Integer\n    End Function\n    Function ArrayValue() As Foo()\n    End Function\n    Sub Go()\n    End Sub\nEnd Class\n";

#[test]
fn member_modifiers_and_return_types_survive_extraction() {
    let r = extract(SOURCE);
    for (name, visibility) in [("hidden", Visibility::Private), ("inherited", Visibility::Protected), ("inside", Visibility::Internal), ("normal", Visibility::Public)] {
        assert_eq!(node(&r, NodeKind::Field, name).visibility, Some(visibility), "{name}");
    }
    assert_eq!(node(&r, NodeKind::Field, "cache").is_static, Some(true));
    assert_eq!(node(&r, NodeKind::Field, "hidden").is_static, Some(false));
    assert_eq!(node(&r, NodeKind::Field, "Limit").is_static, Some(true));
    let count = node(&r, NodeKind::Field, "Count");
    assert_eq!((count.signature.as_deref(), count.start_line, count.end_line), (Some("Const Count"), 7, 7));
    let limit = node(&r, NodeKind::Field, "Limit");
    assert_eq!((limit.signature.as_deref(), limit.start_line, limit.end_line), (Some("Shared Limit"), 8, 8));
    assert_eq!(node(&r, NodeKind::Method, "Load").is_async, Some(true));
    assert_eq!(node(&r, NodeKind::Method, "Go").is_async, Some(false));
    for (name, ty) in [("Load", Some("Foo")), ("Generic", Some("List")), ("Qualified", Some("Foo")), ("Primitive", None), ("ArrayValue", None), ("Go", None)] {
        assert_eq!(node(&r, NodeKind::Method, name).return_type.as_deref(), ty, "{name}");
    }
}
