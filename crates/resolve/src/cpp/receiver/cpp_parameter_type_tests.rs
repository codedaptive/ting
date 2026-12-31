// codechi:test zut
//! `cpp_parameter_type`: a parameter's type without its name and default.

use super::cpp_parameter_type::cpp_parameter_type;

#[test]
fn zut_cpp_parameter_type() {
    let mut failures = Vec::new();
    for (param, want) in [
        ("int argc", "int"),
        ("const char *const argv[]", "const char *const"),
        ("const std::vector<std::string> &arguments", "const std::vector<std::string> &"),
        ("bool required = false", "bool"),
        ("std::map<int, int> m = std::map<int, int>()", "std::map<int, int>"),
        ("T&&... args", "T&&..."),
        ("unsigned int", "unsigned int"),
        ("int", "int"),
    ] {
        let got = cpp_parameter_type(param);
        if got != want {
            failures.push(format!("{param}: got {got:?}, want {want:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
