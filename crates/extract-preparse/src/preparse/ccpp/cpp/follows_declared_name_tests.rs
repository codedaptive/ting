// codechi:test zut
use super::follows_declared_name;

fn check(code: &str) -> bool {
    follows_declared_name(code.as_bytes(), code.len() - 1)
}

#[test]
fn a_name_after_a_type_is_declared() {
    for code in ["port::CondVar cv", "int count_", "Foo* name", "Foo& name", "vector<int> items", "char *const p", "Type value"] {
        assert!(check(code), "{code}");
    }
}

#[test]
fn capitals_keywords_and_untyped_names_are_not() {
    for code in ["Foo DEFAULT", "return x", "f(a, b", "x", "a->b", "const value", "int 9lives", "Foo const"] {
        assert!(!check(code), "{code}");
    }
}
