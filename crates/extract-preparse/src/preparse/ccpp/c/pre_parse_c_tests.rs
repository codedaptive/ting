// codechi:test zut
use super::pre_parse_c;

fn run(s: &str) -> String {
    String::from_utf16_lossy(&pre_parse_c(&s.encode_utf16().collect::<Vec<u16>>()))
}

#[test]
fn applies_the_c_passes_and_keeps_every_offset() {
    let src = "#ifdef __cplusplus\nextern \"C\" {\n#endif\nSEC_ATTR UINT32 masked_entry(VOID) { return 0; }\n\
               static DEFINE_PER_CPU(struct llist_head, list);\nint f(int argc UNUSED) { return argc; }\n";
    let out = run(src);
    assert_eq!(out.encode_utf16().count(), src.encode_utf16().count());
    for gone in ["extern \"C\"", "SEC_ATTR", "DEFINE_PER_CPU", "UNUSED"] {
        assert!(!out.contains(gone), "{gone}");
    }
    assert!(out.contains("#ifdef __cplusplus\n"));
    assert!(out.contains("UINT32 masked_entry(VOID)"));
}

#[test]
fn directive_lines_come_back_and_cuda_markers_are_blanked() {
    let src = "#define FOO_API SEC_ATTR\n__device__ int helper(int x);\n";
    let out = run(src);
    assert!(out.starts_with("#define FOO_API SEC_ATTR\n"));
    assert!(out.contains(&format!("\n{}int helper", " ".repeat(11))));
}

#[test]
fn raw_string_contents_are_untouched() {
    // The fork's cpp-raw-string-preparse-1505 test.
    let src = "const auto* text = u8R\"TAG(\n  for_each_item(item, list) {\n    visit(item);\n  }\nstatic DECLARE_THING(value);\n\
               use(struct Example);\n  RESET_THING(.field = 1);\nFMT_BEGIN_NAMESPACE\nint example;\n__section(\n)TAG\";\n";
    assert_eq!(run(src), src);
}
