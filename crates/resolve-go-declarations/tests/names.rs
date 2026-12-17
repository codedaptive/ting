use resolve_go_declarations::*;
use std::collections::HashMap;

#[test]
fn windows_shrink_inward() {
    assert_eq!(go_window("éaé", 1, 4), "a");
    assert_eq!(go_window("éaé", 0, usize::MAX), "éaé");
    assert_eq!(go_window("abc", 3, 1), "");
    assert_eq!(go_window("", 5, 10), "");
}

#[test]
fn parameters_share_the_written_type() {
    for name in ["chan", "func", "interface", "map", "struct"] {
        assert!(is_go_type_keyword(name));
    }
    assert!(!is_go_type_keyword("string"));
    let mut names = HashMap::new();
    go_func_params("func f(a, b int, _ string) {}\nfunc g(int, pkg.T) {}", &mut names);
    assert_eq!(names.len(), 2);
    for name in ["a", "b"] {
        assert_eq!(names[name][0].type_.as_deref(), Some("int"));
        assert_eq!(names[name][0].kind, GoDeclKind::Param);
    }
}

#[test]
fn short_declarations_track_value_positions_and_scopes() {
    let mut names = HashMap::new();
    go_short_decls("a, b := pair()\nif c := pkg.T{}; ok { }\ncase d := <-ch:\n_ := bad()", &mut names);
    assert_eq!(names.len(), 4);
    assert_eq!(names["a"][0].callee.as_deref(), Some("pair"));
    assert_eq!(names["b"][0].value.unwrap().k, 1);
    assert_eq!(names["c"][0].kind, GoDeclKind::Header);
    assert_eq!(names["c"][0].type_.as_deref(), Some("pkg.T"));
    assert_eq!(names["d"][0].kind, GoDeclKind::Case);
}

#[test]
fn grouped_specs_skip_bracketed_values() {
    let mut names = HashMap::new();
    go_var_decls("var a T\nconst (\n b = f(\n not_a_name\n )\n c = 3\n)", &mut names);
    assert_eq!(names["a"][0].type_.as_deref(), Some("T"));
    assert!(names["b"][0].value.is_some());
    assert!(names.contains_key("c"));
    assert_eq!(names.len(), 3);
}

#[test]
fn missing_patterns_never_match() {
    let word = regex::Regex::new("^go$").ok();
    assert!(matches_pattern(&word, "go"));
    assert!(!matches_pattern(&word, "gopher"));
    assert!(!matches_pattern(&None, "go"));
}
