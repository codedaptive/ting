// codechi:test zut
use super::jsx_code;

// The fork uses UTF-16 offsets; these ASCII examples have identical byte and UTF-16 offsets.
#[test]
fn blanks_line_comments_and_preserves_newlines() {
    // 4fdda779 jsx-code.ts:109-125,254-260
    assert_eq!(jsx_code("// <A/>\n<E/>").as_deref(), Some("       \n<E/>"));
}

#[test]
fn blanks_block_comments_and_preserves_newlines() {
    // 4fdda779 jsx-code.ts:109-125,262-267
    assert_eq!(jsx_code("/* <B/>\n */\n<E/>").as_deref(), Some("       \n   \n<E/>"));
}

#[test]
fn blanks_string_contents_but_preserves_quotes() {
    // 4fdda779 jsx-code.ts:290-297
    assert_eq!(jsx_code("const x = \"<C/>\";\n<E/>").as_deref(), Some("const x = \"    \";\n<E/>"));
}

#[test]
fn blanks_template_text_but_keeps_delimiters() {
    // 4fdda779 jsx-code.ts:392-417
    assert_eq!(jsx_code("const x = `<D/>`;\n<E/>").as_deref(), Some("const x = `    `;\n<E/>"));
}

#[test]
fn preserves_jsx_children_and_expression() {
    // 4fdda779 jsx-code.ts:489-517
    assert_eq!(jsx_code("return <E>Hello {x}</E>;").as_deref(), Some("return <E>Hello {x}</E>;"));
}

#[test]
fn returns_none_for_unterminated_comment() {
    // 4fdda779 jsx-code.ts:188-195,262-265
    assert_eq!(jsx_code("const x = 1; /* open"), None);
}
