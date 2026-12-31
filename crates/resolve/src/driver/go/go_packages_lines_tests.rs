// codechi:test rit
use super::GoPackages;
use ::resolve_base::context::MemoryContext;

#[test]
fn splits_lines_stripping_cr_and_preserves_final_empty_line() {
    // Fork name-matcher.ts:26751.
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("mux.go", "package chi\r\nfunc f() {}\n");
    let packages = GoPackages::default();
    assert_eq!(packages.lines(&ctx, "mux.go").unwrap().as_ref(), &["package chi", "func f() {}", ""]);
    assert!(packages.lines(&ctx, "missing.go").is_none());
}
