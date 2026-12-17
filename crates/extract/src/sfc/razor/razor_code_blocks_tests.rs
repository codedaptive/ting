// codechi:test zut
use super::razor_code_blocks;

fn blocks(src: &[u8]) -> Vec<(&[u8], u32)> {
    razor_code_blocks(src).into_iter().map(|(r, line)| (&src[r], line)).collect()
}

#[test]
fn finds_code_functions_and_razor_blocks() {
    let src = b"<h1>x</h1>\n@code {\n  int a;\n}\n@functions{ void F() { } }\n@{ var t = \"}\"; }\n";
    assert_eq!(blocks(src), [(&b"\n  int a;\n"[..], 1), (&b" void F() { } "[..], 4), (&b" var t = \"}\"; "[..], 5)]);
}

#[test]
fn an_unclosed_block_is_skipped_and_a_nested_one_not_found_twice() {
    assert_eq!(blocks(b"@code { open\n@{ x }"), [(&b" x "[..], 1)]);
    assert_eq!(blocks(b"@{ @{ y } }"), [(&b" @{ y } "[..], 0)]);
    assert!(blocks(b"@codex { }").is_empty());
}
