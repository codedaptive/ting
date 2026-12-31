// codechi:test zut
use super::looks_like_cpp::looks_like_cpp;

#[test]
fn sees_the_cpp_only_constructs_in_the_sample() {
    for source in [
        "namespace a { int x; }\n",
        "class Foo {\n};\n",
        "template <typename T> T id(T x);\n",
        "struct S {\npublic:\n int x;\n};\n",
        "struct S { virtual void f(); };\n",
        "using namespace std;\n",
        "using Alias = int;\n",
        "#pragma once\nUCLASS()\nclass ENGINE_API UNetConnectionRepControl : public UObject\n{\n\tGENERATED_BODY()\n};\n",
        "MYMODULE_API_DECL\nclass MYMODULE_API FFoo\n{\n\tint X;\n};\n",
        "struct ENGINE_API FBar : public FBase {};\n",
    ] {
        assert!(looks_like_cpp(source), "{source}");
    }
}

#[test]
fn sees_a_plain_base_clause_anywhere_in_the_file() {
    for source in [
        "struct Base {};\nstruct Derived : Base {};\n",
        "struct Derived : public Base {};\n",
        "struct Derived : ns::Base {};\n",
        "struct Derived : Base<int, Foo<T>> {};\n",
        "struct Derived final : Base {};\n",
        "class Derived : public A, private B\n{\n};\n",
        "struct Derived : virtual Base {};\n",
    ] {
        assert!(looks_like_cpp(source), "{source}");
    }
    let preamble = format!("#ifndef BIG_H\n#define BIG_H\n{}", "#define VALUE_0 0\n".repeat(700));
    assert!(preamble.len() > 8192);
    assert!(looks_like_cpp(&format!("{preamble}struct Base {{}};\nstruct Derived : Base {{}};\n#endif\n")));
}

#[test]
fn leaves_genuine_c_alone() {
    for source in [
        "struct S { unsigned int a : 3; unsigned int b : 5; };\n",
        "static inline int sz(int x) { return x ? sizeof(struct foo) : 0; }\n#define P(a,b) ((a) ? (struct foo *)(a) : (b))\n",
        "static void g(void) {\nstruct_end:\n  return;\n}\nint struct_a, struct_b;\n",
        "/* struct timeval: seconds, microseconds */\nstruct timeval { long tv_sec; long tv_usec; };\n// struct foo: x, y\n",
        "#ifndef CFOO_H\nstruct Point { int x; int y; };\nvoid f(struct Point p);\n#endif\n",
        "#ifndef STDIO_H\nvoid printf();\n#endif\n",
    ] {
        assert!(!looks_like_cpp(source), "{source}");
    }
}
