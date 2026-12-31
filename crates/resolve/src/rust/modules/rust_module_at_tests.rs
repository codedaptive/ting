// codechi:test rit
use super::rust_module_at::rust_module_at;
use ::resolve_base::context::MemoryContext;
use crate::rust::RustCx;
use crate::rust::RustMemo;

#[test]
fn an_offset_in_nested_inline_modules_is_their_module() {
    let text = "fn a() {}\nmod outer { mod inner { fn b() {} } }\n";
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("src/x.rs", text);
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    assert_eq!(rust_module_at("src/x.rs", 2, cx).dir, "src/x");
    let m = rust_module_at("src/x.rs", text.find("fn b").unwrap_or(0), cx);
    assert_eq!((m.dir.as_str(), m.block), ("src/x/outer/inner", Some(1)));
}
