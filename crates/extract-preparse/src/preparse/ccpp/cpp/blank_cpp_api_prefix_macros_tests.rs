// codechi:test zut
use super::blank_cpp_api_prefix_macros;

fn run(s: &str) -> String {
    String::from_utf16_lossy(&blank_cpp_api_prefix_macros(&s.encode_utf16().collect::<Vec<u16>>()))
}

#[test]
fn blanks_an_api_macro_before_a_declaration() {
    let src = "  ENGINE_API virtual void Tick(float d);\n  static FOO_EXPORT void Add();\n  LLVM_ABI int f();";
    assert_eq!(run(src), src.replace("ENGINE_API", "          ").replace("FOO_EXPORT", "          ").replace("LLVM_ABI", "        "));
}

#[test]
fn leaves_value_uses() {
    for src in ["int x = SOME_API;", "if (mode == FOO_API)", "SOME_API::f();", "Foo_API int x;", "_API int x;"] {
        assert_eq!(run(src), src);
    }
}
