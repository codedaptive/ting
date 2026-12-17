// codechi:test rit
use super::super::vb_test_support::reference;
use super::vb_names_without_running;
use ::resolve_base::context::MemoryContext;

// Fork vbnet-receivers.ts:1590-1594.
#[test]
fn zut_vb_names_without_running_reads_the_text_before_the_reference() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "C.vb",
        "x = AddressOf Win32.Reload\nn = NameOf( Win32.Reload)\nCall Win32.Reload()\nh = addressof   Win32.Reload\ny = MyAddressOf Win32.Reload\nz = NameOf Win32.Reload\nw = AddressOf \n",
    );
    // (line, 0-based column, names it without running)
    let rows = [
        (1, 14, true),
        (2, 12, true),
        (3, 5, false),
        (4, 16, true),
        (5, 16, false),
        (6, 11, false),
        (1, 0, false),
        // A column past the line's end reads the whole line.
        (7, 99, true),
        (0, 14, false),
        (9, 14, false),
    ];
    for (line, column, want) in rows {
        let mut r = reference("caller", "Win32.Reload", "C.vb", line);
        r.column = column;
        assert_eq!(vb_names_without_running(&r, &ctx), want, "{line}:{column}");
    }
}
