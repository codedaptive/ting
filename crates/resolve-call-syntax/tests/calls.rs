use resolve_call_syntax::*;
use shared_model::Language;

#[test]
fn script_wrappers_are_language_specific() {
    for lang in [Language::Javascript, Language::Jsx, Language::Typescript, Language::Tsx,
                 Language::Astro, Language::Vue, Language::Svelte] {
        assert!(is_js_family(lang));
        assert!(is_receiver_less_at("(go as F)()", 1, "go", lang));
        assert!(is_receiver_less_at("if (ok) go!()", 8, "go", lang));
    }
    for lang in [Language::Go, Language::Arkts] {
        assert!(!is_js_family(lang));
        assert!(!is_receiver_less_at("(go as F)()", 1, "go", lang));
    }
}

#[test]
fn bare_calls_require_the_name_and_an_opener() {
    for rest in ["(", " <T>", " ?. (", "?.<T>"] {
        assert!(opens_call(rest));
    }
    for rest in ["", "?", ".(", "?.value"] {
        assert!(!opens_call(rest));
    }
    for (text, offset, expected) in [
        ("go()", 0, true), ("return go()", 7, true), ("x.go()", 2, false),
        ("longgo()", 4, false), ("go", 0, false), ("no()", 0, false),
    ] {
        assert_eq!(is_receiver_less_at(text, offset, "go", Language::Go), expected);
    }
}

#[test]
fn arguments_respect_nested_commas() {
    assert!(split_top_level(" ").is_empty());
    assert_eq!(split_top_level(r#"a, f(a,b), A<B,C>, [x,y], "a,b", "#),
        ["a", "f(a,b)", "A<B,C>", "[x,y]", r#""a,b""#]);
    assert_eq!(split_top_level("x < y, z"), ["x < y", "z"]);
}

#[test]
fn balanced_lists_respect_word_and_column_boundaries() {
    assert!(is_cpp_word_char('_') && is_cpp_word_char('7') && is_cpp_word_char('z'));
    assert!(!is_cpp_word_char('é') && !is_cpp_word_char('$'));
    assert_eq!(cpp_paren_list_in("af(1) f<T>(g(2))", 0, "f").as_deref(), Some("g(2)"));
    assert_eq!(cpp_paren_list_in("af(1)", 1, "f").as_deref(), Some("1"));
    assert_eq!(cpp_paren_list_in("f(", 0, "f"), None);
    assert_eq!(cpp_paren_list_in("é f()", 1, "f"), None);
    assert_eq!(cpp_paren_list_in("f()", 100, "f"), None);
}

#[test]
fn file_search_stops_at_twelve_lines() {
    let mut lines = vec![String::new(); 11];
    lines.extend(["f(12)".into(), "g(13)".into()]);
    let read = |line, name| cpp_paren_list_after(Some(&lines), line, 0, name);
    assert_eq!(cpp_paren_list_after(None, 1, 0, "f"), None);
    assert_eq!(read(0, "f").as_deref(), Some("12"));
    assert_eq!(read(1, "g"), None);
    assert_eq!(read(2, "g").as_deref(), Some("13"));
    assert_eq!(read(14, "g"), None);
}

#[test]
fn only_adjacent_property_decorators_count() {
    use shared_model::NodeKind::{Function, Method};
    let read = || Some(["@functools.cached_property", "@other", "def read(): pass", "", "def run(): pass"]
        .map(String::from).into());
    assert!(!is_python_property(Language::Python, Method, 3, || None));
    assert!(is_python_property(Language::Python, Method, 3, read));
    assert!(!is_python_property(Language::Python, Method, 5, read));
    assert!(!is_python_property(Language::Go, Method, 3, || panic!("foreign source read")));
    assert!(!is_python_property(Language::Python, Function, 3, || panic!("function source read")));
}
