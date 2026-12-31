// codechi:test zut
use super::normalize_cpp_com_interfaces;

fn run(s: &str) -> String {
    String::from_utf16_lossy(&normalize_cpp_com_interfaces(&s.encode_utf16().collect::<Vec<u16>>()))
}

#[test]
fn rewrites_interface_definitions_with_evidence() {
    // The fork's kernel-ccpp-parity COM source.
    for eol in ["\n", "\r\n"] {
        let src = [
            "#define interface struct",
            "struct IParentInterface { virtual void Parent() = 0; };",
            "interface IMyComInterface : IParentInterface {",
            "    virtual void Foo() = 0;",
            "};",
            "interface IStandalone { virtual void Run() = 0; };",
            "",
        ]
        .join(eol);
        let want = src.replace("interface IMy", "struct    IMy").replace("interface IStand", "struct    IStand");
        assert_eq!(run(&src), want);
    }
    assert_eq!(run("interface IA : IB {};"), "struct    IA : IB {};");
    assert_eq!(run("interface IA { virtual void f(); };"), "struct    IA { virtual void f(); };");
}

#[test]
fn leaves_interfaces_without_evidence_and_masked_text() {
    for src in ["interface IA { void f(); };", "// interface IA : IB {", "x = \"interface IA : B {\";", "my_interface IA : IB {"] {
        assert_eq!(run(src), src);
    }
}
