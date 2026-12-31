// codechi:test rit
use super::vb_code_lines;
use ::resolve_base::context::MemoryContext;

// Fork vbnet-receivers.ts:200-212.
#[test]
fn zut_vb_code_lines_reads_each_line_as_code() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("A.vb", "x = 1 ' c\r\ns = \"a\"");
    let rows: [(&str, &[&str]); 2] = [("A.vb", &["x = 1 ", "s = \"\""]), ("Missing.vb", &[])];
    for (file, want) in rows {
        assert_eq!(vb_code_lines(file, &ctx), want, "{file}");
    }
}
