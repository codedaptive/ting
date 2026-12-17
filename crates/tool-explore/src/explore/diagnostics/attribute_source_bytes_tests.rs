// codechi:test zut
use super::*;
#[test]
fn attributes_only_fenced_source_under_file_headers_and_counts_utf16() {
    let text = "**`a.rs`** — alpha\n\n```rust\n1\t😀\n2\t```\n```\n\n**`b.rs`**\n```\n3\tx\n```";
    let n = attribute_source_bytes(text);
    assert_eq!(n["a.rs"], "1\t😀\n2\t```".encode_utf16().count());
    assert_eq!(n["b.rs"], 3);
}
#[test]
fn a_final_cut_counts_only_delivered_chars() {
    assert_eq!(attribute_source_bytes("**`a`**\n```\n1\tx")["a"], 3);
    assert!(attribute_source_bytes("```\nsource without a file header\n```").is_empty());
}
