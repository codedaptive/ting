// codechi:test rit
use super::vb_import_aliases;
use ::resolve_base::context::MemoryContext;

// Fork vbnet-receivers.ts:707-723: header `Imports Alias = Target` lines, by lowercased alias.
#[test]
fn zut_vb_import_aliases_reads_the_header() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "A.vb",
        "Imports System\nImports TDJob = SCrawler.DownloadObjects.TDownloader.Job\nImports  pt = Point\nImports Bad = New\nPublic Class X\nEnd Class\nImports Late = Some.Thing\n",
    );
    let mut got: Vec<String> = vb_import_aliases("A.vb", &ctx)
        .iter()
        .map(|(alias, t)| format!("{alias}={}.{}", t.qualifier.clone().unwrap_or_default().join("."), t.name))
        .collect();
    got.sort();
    assert_eq!(got, ["pt=.Point", "tdjob=scrawler.downloadobjects.tdownloader.Job"]);
    assert!(vb_import_aliases("Missing.vb", &ctx).is_empty());
}
