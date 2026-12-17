// codechi:test zut
use super::script_blocks;

#[test]
fn finds_each_block_with_its_attributes_and_content_line() {
    let src = b"<template>\n</template>\n<script setup\n  lang=\"ts\">\nconst a = 1\n</script>\n<script>x</script>\n";
    let blocks = script_blocks(src);
    assert_eq!(blocks.len(), 2);
    assert_eq!(&src[blocks[0].attrs.clone()], b" setup\n  lang=\"ts\"");
    assert_eq!(&src[blocks[0].content.clone()], b"\nconst a = 1\n");
    assert_eq!(blocks[0].start_line, 3, "the line of the opening tag's `>`");
    assert_eq!(&src[blocks[1].attrs.clone()], b"");
    assert_eq!(&src[blocks[1].content.clone()], b"x");
    assert_eq!(blocks[1].start_line, 6);
}

#[test]
fn needs_a_space_before_attributes_and_takes_whitespace_before_the_closing_bracket() {
    let src = b"<script>a</script >";
    let blocks = script_blocks(src);
    assert_eq!(blocks.len(), 1, "`</script >` closes the block");
    assert_eq!(&src[blocks[0].content.clone()], b"a");
    assert!(script_blocks(b"<scripts>a</script>").is_empty());
    assert_eq!(script_blocks(b"<script></script>").len(), 1);
}

#[test]
fn a_self_closing_script_is_no_block_and_does_not_run_on_to_the_next_close() {
    let src = b"<script src=\"/a.js\" />\n<p>hi</p>\n<script>\nfoo()\n</script>";
    let blocks = script_blocks(src);
    assert_eq!(blocks.len(), 1);
    assert_eq!(&src[blocks[0].content.clone()], b"\nfoo()\n");
    assert_eq!(blocks[0].start_line, 2, "the line of the second script's `>`");
    assert!(script_blocks(b"<script is:inline set:html={x} />").is_empty());
}
