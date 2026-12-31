// codechi:test zut
use super::blank_c_cplusplus_guard_bodies;

fn run(s: &str) -> String {
    String::from_utf16_lossy(&blank_c_cplusplus_guard_bodies(&s.encode_utf16().collect::<Vec<u16>>()))
}

#[test]
fn blanks_the_guard_body_and_keeps_the_directives_and_carriage_returns() {
    let src = "#ifdef __cplusplus\r\nextern \"C\" {\r\n#endif\r\nint f(void);\r\n";
    assert_eq!(run(src), "#ifdef __cplusplus\r\n            \r\n#endif\r\nint f(void);\r\n");
    let defined = "#if defined(__cplusplus)\n}\n#endif\n";
    assert_eq!(run(defined), "#if defined(__cplusplus)\n \n#endif\n");
}

#[test]
fn leaves_regions_with_other_directives_or_too_long() {
    let nested = "#ifdef __cplusplus\n#define X 1\nextern \"C\" {\n#endif\n";
    assert_eq!(run(nested), nested);
    let long = format!("#ifdef __cplusplus\n{}#endif\n", "x;\n".repeat(41));
    assert_eq!(run(&long), long);
    let fits = format!("#ifdef __cplusplus\n{}#endif\n", "x;\n".repeat(40));
    assert_eq!(run(&fits), format!("#ifdef __cplusplus\n{}#endif\n", "  \n".repeat(40)));
    let other = "#ifdef __cplusplus_x\nextern \"C\" {\n#endif\n";
    assert_eq!(run(other), other);
}
