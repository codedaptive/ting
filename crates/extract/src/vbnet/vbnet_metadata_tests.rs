// codechi:test rit
use super::test_support::{all_of_kind, with_tree};
use super::VbnetExtractor;
use ::extract_base::tree_sitter::MetadataHooks;
use ::shared::Visibility;
use ::extract_base::tree_sitter::WalkSource;

const FIELDS: &str = "Class C\n    private A As Integer\n    PROTECTED B As Integer\n    friend C As Integer\n    Dim D As Integer\n    Protected Friend E As Integer\n    Private Protected F As Integer\n    Shared G As Integer\n    Const H As Integer = 1\n    Shared ReadOnly I As Integer = 2\n    ReadOnly J As Integer = 3\nEnd Class\n";

/// `read` over each field declaration of `FIELDS`, in order.
fn per_field<T>(read: impl Fn(::tree_sitter::Node) -> T) -> Vec<T> {
    let mut out = Vec::new();
    with_tree(FIELDS, |root| out = all_of_kind(root, "field_declaration").into_iter().map(read).collect());
    out
}

#[test]
fn zut_visibility_from_case_insensitive_modifiers() {
    use Visibility::*;
    assert_eq!(
        per_field(|n| VbnetExtractor.visibility_in(n, &WalkSource::utf8(FIELDS))),
        [Some(Private), Some(Protected), Some(Internal), Some(Public), Some(Protected), Some(Private), Some(Public), Some(Public), Some(Public), Some(Public)]
    );
}

#[test]
fn zut_shared_is_static() {
    let statics = per_field(|n| VbnetExtractor.is_static_in(n, &WalkSource::utf8(FIELDS)));
    assert_eq!(statics, [false, false, false, false, false, false, true, false, true, false].map(Some));
}

#[test]
fn zut_const_or_shared_readonly_is_const() {
    let consts = per_field(|n| VbnetExtractor.is_const_in(n, &WalkSource::utf8(FIELDS)));
    assert_eq!(consts, [false, false, false, false, false, false, false, true, true, false]);
}

#[test]
fn zut_async_methods() {
    let source = "Class C\n    Public ASYNC Function Load() As Foo\n    End Function\n    Sub Go()\n    End Sub\nEnd Class\n";
    with_tree(source, |root| {
        let flags: Vec<_> =
            all_of_kind(root, "method_declaration").into_iter().map(|n| VbnetExtractor.is_async_in(n, &WalkSource::utf8(source))).collect();
        assert_eq!(flags, [Some(true), Some(false)]);
    });
}

#[test]
fn zut_return_type_is_the_normalized_as_clause() {
    let source = "Class C\n    Function Generic() As List(Of Foo)\n    End Function\nEnd Class\n";
    with_tree(source, |root| {
        let method = all_of_kind(root, "method_declaration")[0];
        assert_eq!(VbnetExtractor.return_type(method, &WalkSource::utf8(source)).as_deref(), Some("List"));
    });
}
