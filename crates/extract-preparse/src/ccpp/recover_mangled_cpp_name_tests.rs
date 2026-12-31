// codechi:test zut
//! Fork c-cpp.ts:1165-1187 at 4fdda779, recoverMangledCppName.

use super::recover_mangled_cpp_name::recover_mangled_cpp_name;

#[test]
fn recovers_the_identifier_before_parameters() {
    for (input, expected) in [("Ret name(int x)", "name"), ("char_t* to_str(double v)", "to_str"), ("Ret _name", "_name")] {
        assert_eq!(recover_mangled_cpp_name(input.to_string()), expected, "{input}");
    }
}

#[test]
fn leaves_ambiguous_and_non_identifier_names_unchanged() {
    for input in ["name", "operator bool", "~Foo ()", "Ret (name)(int)", "Ret int", "Ret 123", "   "] {
        assert_eq!(recover_mangled_cpp_name(input.to_string()), input);
    }
}
