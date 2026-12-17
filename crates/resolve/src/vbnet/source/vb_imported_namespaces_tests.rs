// codechi:test rit
use super::vb_imported_namespaces;
use ::resolve_base::context::MemoryContext;

// Fork vbnet-receivers.ts:690-705: no project imports without a project; an alias line does not match.
#[test]
fn zut_vb_imported_namespaces_reads_the_header_imports() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "A.vb",
        "Imports System.IO\nImports Global.Acme.Billing\nImports TD = Acme.Job\nimports acme.Data ' c\nPublic Module M\nImports Late\nEnd Module",
    );
    let rows: [(&str, &[&str]); 2] = [
        ("A.vb", &["system.io", "acme.billing", "acme.data"]),
        ("Missing.vb", &[]),
    ];
    for (file, want) in rows {
        assert_eq!(vb_imported_namespaces(file, &ctx), want, "{file}");
    }
}
