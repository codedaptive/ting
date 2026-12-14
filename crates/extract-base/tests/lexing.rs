use ::source_model::js::js_view;
use extract_base::cppmacro::{strip_cpp_template_args, text::*, NestedIntervals};

fn any(_: &[u8]) -> bool {
    true
}

fn short(d: &[u8]) -> bool {
    d.len() <= 2
}

fn end(text: &str, delimiter_ok: fn(&[u8]) -> bool) -> Option<usize> {
    let units: Vec<u16> = text.encode_utf16().collect();
    raw_string_end(&units, &js_view(&units), text.find('"').unwrap_or(0), delimiter_ok)
}

#[test]
fn raw_strings_require_matching_allowed_delimiters() {
    assert_eq!(end(r#"R"x(a)" })x" + 1"#, any), Some(12));
    assert_eq!(end(r#"R"(})" ;"#, any), Some(6));
    // Never closed: to the end.
    assert_eq!(end(r#"R"x(a"#, any), Some(5));

    assert_eq!(end(r#"R"abc"#, any), None);
    assert_eq!(end(r#"R"abc(x)abc""#, short), None);

    // `é` and `ü` share a view byte; the close is looked for in the units.
    assert_eq!(end("R\"é(a)ü\" b)é\"", any), Some(13));
}

#[test]
fn ends_past_the_close_or_at_the_end() {
    assert_eq!(block_comment_end(b"/* a */b", 2), 7);
    assert_eq!(block_comment_end(b"/*/ a", 2), 5);
}

#[test]
fn ends_at_the_newline_unless_a_backslash_continues_it() {
    assert_eq!(line_comment_end(b"// a\nb", 2), 4);
    assert_eq!(line_comment_end(b"// a\\\nb\nc", 2), 7);
    assert_eq!(line_comment_end(b"// a\\\r\nb\r\nc", 2), 9);
    assert_eq!(line_comment_end(b"// a", 2), 4);
}

#[test]
fn takes_the_five_prefixes_only() {
    for word in [&b"R"[..], b"u8R", b"uR", b"UR", b"LR"] {
        assert!(is_raw_string_prefix(word));
    }
    for word in [&b"r"[..], b"u8", b"xR", b"U8R", b""] {
        assert!(!is_raw_string_prefix(word));
    }
}

#[test]
fn template_stripping_removes_only_balanced_groups() {
    assert_eq!(strip_cpp_template_args("Base<int>"), "Base");
    assert_eq!(strip_cpp_template_args("ns::Tpl<Foo<int>>"), "ns::Tpl");
    assert_eq!(strip_cpp_template_args("Outer<int>::Inner"), "Outer::Inner");
    assert_eq!(strip_cpp_template_args("Read<int32_t, TYPE_INT32>"), "Read");
    assert_eq!(strip_cpp_template_args(" A <int> "), "A");

    assert_eq!(strip_cpp_template_args(" plain "), " plain ");
    assert_eq!(strip_cpp_template_args("a>b"), "a>b");
}

#[test]
fn refuses_empty_out_of_order_and_crossing_intervals() {
    let mut n = NestedIntervals::new();
    assert!(n.add(10, 20, 1));
    assert!(!n.add(30, 30, 2));
    assert!(!n.add(5, 8, 3));
    assert!(!n.add(10, 15, 4));
    assert!(!n.add(15, 25, 5));
    assert!(n.add(25, 26, 6));
    assert_eq!(n.at(16), [1]);
    assert!(n.at(25).is_empty());
}
