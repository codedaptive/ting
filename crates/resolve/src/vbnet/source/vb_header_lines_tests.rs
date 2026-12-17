// codechi:test rit
use super::vb_header_lines;
use ::resolve_base::context::MemoryContext;

// Fork vbnet-receivers.ts:682-688.
#[test]
fn zut_vb_header_lines_stop_at_the_first_declaration() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("A.vb", "Option Strict On\nImports System.IO ' io\nPublic Class A\nImports X\nEnd Class");
    ctx.add_file("B.vb", "Imports A\nImports B");
    ctx.add_file("C.vb", "Imports A\nPublicity\n  partial Class C");
    let rows: [(&str, &[&str]); 3] = [
        ("A.vb", &["Option Strict On", "Imports System.IO "]),
        ("B.vb", &["Imports A", "Imports B"]),
        ("C.vb", &["Imports A", "Publicity"]),
    ];
    for (file, want) in rows {
        assert_eq!(vb_header_lines(file, &ctx), want, "{file}");
    }
}
