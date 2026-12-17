// codechi:test rit
use super::vb_code_window::vb_code_window;
use ::resolve_base::context::MemoryContext;

// Fork `codeLines(file).slice(start, end).join(' ')` (vbnet-receivers.ts:200-212): code lines with comments cut,
// joined by one space; bounds past the end are cut to it and a start past the end gives nothing, as `slice` does.
#[test]
fn zut_vb_code_window() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("W.vb", "Dim a ' note\nAs Integer\nx = 1");
    let rows = [
        ("W.vb", 0, 2, "Dim a  As Integer"),
        ("W.vb", 1, 9, "As Integer x = 1"),
        ("W.vb", 2, 3, "x = 1"),
        ("W.vb", 5, 9, ""),
        ("W.vb", 2, 1, ""),
        ("Missing.vb", 0, 2, ""),
    ];
    for (file, start, end, want) in rows {
        assert_eq!(
            vb_code_window(file, start, end, &ctx),
            want,
            "{file} {start}..{end}"
        );
    }
}
