// codechi:test zit
//! `read_jsonc_file` reads through the context and demands an object.

use super::read_jsonc_file::read_jsonc_file;
use crate::context::MemoryContext;

#[test]
fn reads_an_object_with_comments() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("a/tsconfig.json", "{ // c\n \"x\": \"y\", }");
    assert_eq!(
        read_jsonc_file(&ctx, "a/tsconfig.json")
            .unwrap()
            .get("x")
            .unwrap()
            .as_str(),
        Some("y")
    );
}

#[test]
fn a_missing_broken_or_non_object_file_is_none() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("bad.json", "{ not json");
    ctx.add_disk_file("list.json", "[1]");
    assert!(read_jsonc_file(&ctx, "missing.json").is_none());
    assert!(read_jsonc_file(&ctx, "bad.json").is_none());
    assert!(read_jsonc_file(&ctx, "list.json").is_none());
}
