use resolve_jsx_code::jsx_code;

#[test]
fn blanks_line_comments_and_preserves_newlines() {
    // 4fdda779 jsx-code.ts:109-125,254-260
    assert_eq!(jsx_code("// <A/>\n<E/>").as_deref(), Some("       \n<E/>"));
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
