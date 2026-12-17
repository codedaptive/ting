// codechi:test rit
use super::{go_ref_line, GoPackages};
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};

#[test]
fn a_utf16_column_becomes_a_byte_offset_into_the_line() {
    // Columns are UTF-16 units: the emoji is 2 units and 4 bytes, so unit 7 (the `.`) is byte 9.
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.go", "package a\n// 😀 x.Y\n");
    let mut r = uref("caller", "Y", EdgeKind::References.into(), "a.go", Language::Go, 2);
    r.column = 7;
    assert_eq!(go_ref_line(&r, &ctx, &GoPackages::default()), Some(("// 😀 x.Y".to_string(), 9)));
}

#[test]
fn a_line_the_file_lacks_or_line_zero_reads_nothing() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.go", "package a\n");
    let past = uref("caller", "Y", EdgeKind::References.into(), "a.go", Language::Go, 3);
    let zero = uref("caller", "Y", EdgeKind::References.into(), "a.go", Language::Go, 0);
    assert_eq!(go_ref_line(&past, &ctx, &GoPackages::default()), None);
    assert_eq!(go_ref_line(&zero, &ctx, &GoPackages::default()), None);
}
