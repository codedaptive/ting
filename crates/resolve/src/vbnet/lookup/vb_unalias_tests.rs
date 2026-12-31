// codechi:test rit
use super::vb_unalias;
use crate::vbnet::types::VbType;
use ::resolve_base::context::MemoryContext;

// Fork vbnet-receivers.ts:725-735: an alias as the name or as the first qualifier is spelled out.
#[test]
fn zut_vb_unalias_spells_out_the_alias() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("A.vb", "Imports TDJob = SCrawler.DownloadObjects.TDownloader.Job\nImports pt = Point\nPublic Class X\nEnd Class\n");
    ctx.add_file("Z.vb", "Public Class Z\nEnd Class\n");
    let rows: [(&str, &[&str], &str, &str); 5] = [
        ("TDJob", &[], "A.vb", "scrawler.downloadobjects.tdownloader.Job[]"),
        ("Other", &[], "A.vb", ".Other[]"),
        ("Inner", &["tdjob"], "A.vb", "scrawler.downloadobjects.tdownloader.job.Inner[]"),
        ("Y", &["pt", "x"], "A.vb", "point.x.Y[]"),
        ("TDJob", &[], "Z.vb", ".TDJob[]"),
    ];
    for (name, qualifier, file, want) in rows {
        let written = VbType {
            name: name.to_string(),
            array: true,
            qualifier: (!qualifier.is_empty()).then(|| qualifier.iter().map(|s| s.to_string()).collect()),
            file: Some(file.to_string()),
            line: Some(4),
            ..VbType::default()
        };
        let t = vb_unalias(&written, file, &ctx);
        let shown = format!("{}.{}{}", t.qualifier.unwrap_or_default().join("."), t.name, if t.array { "[]" } else { "" });
        assert_eq!(shown, want, "{name} {file}");
        assert_eq!((t.file.as_deref(), t.line), (Some(file), Some(4)), "{name} {file}");
    }
}
