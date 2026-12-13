use extract_preparse_common::mask::mask_cpp_code;

fn code(s: &str) -> Vec<u8> {
    mask_cpp_code(&s.encode_utf16().collect::<Vec<u16>>())
}

#[test]
fn comments_are_spaces_and_literals_are_placeholders() {
    let want = [&b"a"[..], &[b' '; 9], &[1, 1, 1], b" ", &[1, 1, 1]].concat();
    assert_eq!(code("a /* B */ \"C\" 'd'"), want);
}

#[test]
fn directives_with_continuations_are_spaces() {
    let want = [&[b' '; 19][..], b"\r\n", &[b' '; 6], b"\nint f();"].concat();
    assert_eq!(code("  #if !defined(X) \\\r\n  && Y\nint f();"), want);
    assert_eq!(code("x # y"), b"x # y".to_vec());
}
