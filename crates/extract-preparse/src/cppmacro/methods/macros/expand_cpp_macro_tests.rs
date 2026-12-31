// codechi:test zit
use super::{expand_cpp_macro, CppMacro};

fn units(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

fn cpp_macro(params: &[&str], body: &str) -> CppMacro {
    CppMacro { name: "M".into(), params: params.iter().map(|p| p.to_string()).collect(), body: units(body), at: 0 }
}

fn expand(m: &CppMacro, args: &[&str]) -> Option<String> {
    let args: Vec<Vec<u16>> = args.iter().map(|a| units(a)).collect();
    expand_cpp_macro(m, &args).map(|e| String::from_utf16_lossy(&e))
}

#[test]
fn substitutes_parameters_and_pastes_tokens() {
    let m = cpp_macro(&["CLASS", "FIELD", "TYPE"], " inline TYPE CLASS::FIELD() const { return FIELD##_; }");
    assert_eq!(
        expand(&m, &["Descriptor", " field_count", "\n const Descriptor* "]),
        Some(" inline const Descriptor* Descriptor::field_count() const { return field_count_; }".into())
    );
    let paste = cpp_macro(&["N"], " int Get ## N() {}");
    assert_eq!(expand(&paste, &["Int32"]), Some(" int GetInt32() {}".into()));
}

#[test]
fn is_none_when_the_arguments_do_not_fit() {
    let m = cpp_macro(&["A", "B"], "A B");
    assert_eq!(expand(&m, &["x"]), None);
    let none = cpp_macro(&[], " void f() {}");
    assert_eq!(expand(&none, &[" "]), Some(" void f() {}".into()));
    assert_eq!(expand(&none, &["x"]), None);
}
