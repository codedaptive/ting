// codechi:test rit
use super::super::vb_test_support::vb;
use super::is_vb_shared_member;
use ::resolve_base::context::MemoryContext;
use ::shared::NodeKind;

// Fork vbnet-receivers.ts:742, 1420-1436.
#[test]
fn zut_is_vb_shared_member_reads_kind_static_and_const() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "S.vb",
        "Public Const MAX As Integer = 3\nPrivate Const A As Integer = 1, B As Integer = 2\nConst X, Y As Integer\nConst MAXIMUM = 1\nPrivate count As Integer\nConst NAME$ = \"n\"\n",
    );
    // (name, kind, line, is_static, shared)
    let rows = [
        ("Run", NodeKind::Method, 1, Some(true), true),
        ("Run", NodeKind::Method, 1, None, false),
        ("Size", NodeKind::Property, 1, Some(false), false),
        ("Pi", NodeKind::Constant, 1, None, true),
        ("Red", NodeKind::EnumMember, 1, None, true),
        ("Inner", NodeKind::Class, 1, None, true),
        ("Point", NodeKind::Struct, 1, None, true),
        ("IShape", NodeKind::Interface, 1, None, true),
        ("Color", NodeKind::Enum, 1, None, true),
        ("Alias", NodeKind::TypeAlias, 1, None, true),
        ("Mod", NodeKind::Module, 1, None, false),
        ("MAX", NodeKind::Field, 1, Some(false), true),
        ("A", NodeKind::Field, 2, None, true),
        // fork bug, kept: a constant declared after another's initializer (`= 1, B`) is not seen as `Const`.
        ("B", NodeKind::Field, 2, None, false),
        ("Y", NodeKind::Field, 3, None, true),
        ("y", NodeKind::Field, 3, None, true),
        ("MAX", NodeKind::Field, 4, None, false),
        ("count", NodeKind::Field, 5, None, false),
        ("NAME", NodeKind::Field, 6, None, false),
    ];
    for (name, kind, line, is_static, want) in rows {
        let mut n = vb(name, kind, name, &format!("S::{name}"), "S.vb", line, line);
        n.is_static = is_static;
        assert_eq!(is_vb_shared_member(&n, &ctx), want, "{name} at {line}");
    }
}
