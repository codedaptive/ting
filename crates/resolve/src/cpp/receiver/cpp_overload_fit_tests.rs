// codechi:test rit
//! `cpp_overload_fit`: the argument count against the parameters, then each string literal against its parameter.

use super::cpp_overload_fit::cpp_overload_fit;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

const TEXT: &str = "void f(int a, int b);
void f(const std::vector<std::string> &arguments);
void f(const char* fmt, T&&... args);
void f(std::string s);
void f(int n);
void f(const std::wstring& w);
void f(const S& s);
void f(Slice key);
void f(void);
void f(int a, int b = 0);
void f(std::string* value);";

#[test]
fn zut_cpp_overload_fit() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("f.hpp", TEXT);
    let mut failures = Vec::new();
    for (row, kind, file, line, args, want) in [
        ("two for two", NodeKind::Function, "f.hpp", 1, vec!["argc", "argv"], 0),
        ("two for one", NodeKind::Function, "f.hpp", 2, vec!["argc", "argv"], -3),
        ("one for two", NodeKind::Function, "f.hpp", 1, vec!["x"], -3),
        ("one for two, one with a default", NodeKind::Function, "f.hpp", 10, vec!["x"], 0),
        ("a literal to a char pointer, a pack after", NodeKind::Function, "f.hpp", 3, vec![r#""{}""#, "1", "2"], 3),
        ("a literal to a string", NodeKind::Function, "f.hpp", 4, vec![r#""x""#], 3),
        ("a literal to a number", NodeKind::Function, "f.hpp", 5, vec![r#""x""#], -3),
        ("a narrow literal to a wide string", NodeKind::Function, "f.hpp", 6, vec![r#""x""#], -2),
        ("a wide literal to a wide string", NodeKind::Function, "f.hpp", 6, vec![r#"L"x""#], 3),
        ("a literal to a short template parameter", NodeKind::Function, "f.hpp", 7, vec![r#""x""#], 1),
        ("a literal to a class of another name", NodeKind::Function, "f.hpp", 8, vec![r#""x""#], -2),
        ("a literal to a string pointer", NodeKind::Function, "f.hpp", 11, vec![r#""x""#], -3),
        ("a raw literal", NodeKind::Function, "f.hpp", 4, vec![r#"R"(x)""#], 3),
        ("(void) takes none", NodeKind::Function, "f.hpp", 9, vec![], 0),
        ("(void) for one", NodeKind::Method, "f.hpp", 9, vec!["1"], -3),
        ("no function", NodeKind::Class, "f.hpp", 1, vec![], -1),
        ("an unreadable list", NodeKind::Function, "none.hpp", 1, vec!["1"], 0),
    ] {
        let n = node("f", kind, "f", "f", file, Language::Cpp, line);
        let args: Vec<String> = args.into_iter().map(str::to_owned).collect();
        let got = cpp_overload_fit(&n, "f", &args, &ctx);
        if got != want {
            failures.push(format!("{row}: got {got}, want {want}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
