// codechi:test zut
//! Lexical and source-position tests for macro-body calls.

use super::read_rust_macro_calls;

#[test]
fn ignores_escaped_strings_raw_and_byte_strings() {
    let source = r####"m!("fake() \" more()"; r#"raw()"#; r##"raw2() "# still()"##; b"byte()"; br#"raw_byte()"#; real());"####;
    let calls = read_rust_macro_calls(source);
    assert_eq!(
        calls
            .iter()
            .map(|call| call.name.as_str())
            .collect::<Vec<_>>(),
        ["real"]
    );
}

#[test]
fn distinguishes_char_literals_from_lifetimes() {
    let source = r"m!('('; '\''; b'x'; takes::<'a>(value); after());";
    let calls = read_rust_macro_calls(source);
    assert_eq!(
        calls
            .iter()
            .map(|call| call.name.as_str())
            .collect::<Vec<_>>(),
        ["takes", "after"]
    );
}

#[test]
fn ignores_line_nested_block_and_doc_comments() {
    let source = "m!(before(); // fake()\n /* outer() /* nested() */ still_fake() */\n /// doc_fake()\n //! inner_doc_fake()\n after());";
    let calls = read_rust_macro_calls(source);
    assert_eq!(
        calls
            .iter()
            .map(|call| call.name.as_str())
            .collect::<Vec<_>>(),
        ["before", "after"]
    );
}

#[test]
fn positions_use_utf16_columns_at_the_call_head() {
    let source = "é😀 m!(first());\n  m!(second());";
    let calls = read_rust_macro_calls(source);
    assert_eq!(
        calls
            .iter()
            .map(|call| (call.name.as_str(), call.line, call.column))
            .collect::<Vec<_>>(),
        [("first", 1, 7), ("second", 2, 5)]
    );
}

#[test]
fn chain_calls_share_the_head_and_other_calls_are_position_ordered() {
    let source = "m!(Foo::new().add(p).build(); later());";
    let calls = read_rust_macro_calls(source);
    assert!(calls
        .windows(2)
        .all(|pair| { (pair[0].line, pair[0].column) <= (pair[1].line, pair[1].column) }));
    let mut positions: Vec<_> = calls
        .iter()
        .map(|call| (call.line, call.column, call.name.as_str()))
        .collect();
    positions.sort();
    assert_eq!(
        positions,
        [
            (1, 3, "Foo::new"),
            (1, 3, "Foo::new().add"),
            (1, 3, "build"),
            (1, 30, "later"),
        ]
    );
}
