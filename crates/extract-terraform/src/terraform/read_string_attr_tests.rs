// codechi:test rit
use super::read_string_attr;
use super::test_support::*;
use ::extract_base::tree_sitter::WalkSource;

fn read(source: &str, name: &str) -> Option<String> {
    with_first(source, "body", |body| {
        // The first body is the config file's; the block's own body is its only block child's.
        let block = body.named_child(0).unwrap();
        let inner = block.named_children(&mut block.walk()).find(|c| c.kind() == "body").unwrap();
        read_string_attr(inner, name, &WalkSource::utf8(source))
    })
}

#[test]
fn a_direct_string_attribute_gives_its_text() {
    assert_eq!(read("p {\n  alias = \"east\"\n}\n", "alias").as_deref(), Some("east"));
    assert_eq!(read("p {\n  alias = \"\"\n}\n", "alias").as_deref(), Some(""));
}

#[test]
fn the_first_attribute_of_the_name_decides_even_when_it_is_not_a_string() {
    assert_eq!(read("p {\n  alias = var.a\n  alias = \"east\"\n}\n", "alias"), None);
}

#[test]
fn a_missing_attribute_or_one_in_a_nested_block_gives_none() {
    assert_eq!(read("p {\n  region = \"x\"\n}\n", "alias"), None);
    assert_eq!(read("p {\n  inner {\n    alias = \"east\"\n  }\n}\n", "alias"), None);
}
