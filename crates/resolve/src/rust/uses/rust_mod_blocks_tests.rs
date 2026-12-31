// codechi:test zit
use super::rust_code_braces::rust_code_braces;
use super::rust_mod_blocks::rust_mod_blocks;

#[test]
fn nested_inline_modules_with_their_parents() {
    let text = "mod a { fn f() {} mod r#b { } }\nmod c;";
    let (blocks, balanced) = rust_mod_blocks(text, &|| rust_code_braces(text));
    assert!(balanced);
    let got: Vec<(&str, usize, usize, Option<usize>)> =
        blocks.iter().map(|b| (b.name.as_str(), b.open, b.close, b.parent)).collect();
    assert_eq!(got, [("a", 6, 30, None), ("b", 26, 28, Some(0))]);
}

#[test]
fn a_stray_or_unclosed_brace_unbalances_the_file() {
    let text = "mod a { } }";
    assert!(!rust_mod_blocks(text, &|| rust_code_braces(text)).1);
    let text = "mod a {";
    let (blocks, balanced) = rust_mod_blocks(text, &|| rust_code_braces(text));
    assert!(!balanced);
    assert_eq!(blocks[0].close, text.len());
    assert!(rust_mod_blocks("fn f() { }", &|| vec![7, 9]).1);
}
