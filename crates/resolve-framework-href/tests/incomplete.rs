use resolve_framework_href::{nth_argument_text, read_string_at};

#[test]
fn unfinished_templates_run_to_the_end_but_open_quotes_are_rejected() {
    assert_eq!(read_string_at("é '/login'", 1), None);
    assert_eq!(read_string_at("é '/login'", 3).as_deref(), Some("/login"));
    assert_eq!(read_string_at("'/login", 0), None);
    assert_eq!(read_string_at("\u{60}/login", 0).as_deref(), Some("/login"));
}

#[test]
fn incomplete_calls_keep_nested_commas_and_skip_partial_characters() {
    let text = ["é; redirect(f(1, 2), '/login'"];
    assert_eq!(nth_argument_text(&text, 1, 1, "redirect", 1).unwrap().trim(), "'/login'");
    assert_eq!(nth_argument_text(&text, 1, 1, "redirect", 2), None);
}
