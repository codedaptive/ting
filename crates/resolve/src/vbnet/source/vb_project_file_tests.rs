// codechi:test rit
use super::vb_project_file;
use crate::synthesis::ScopedResolutionContext;
use ::resolve_base::context::MemoryContext;
use ::shared::test_support::FileSourceFixture;

#[test]
fn vb_project_file_from_source() {
    let fixture = FileSourceFixture {
        files: ["Root.VBPROJ", "src/a.VBPROJ", "src/B.vbproj", "src/A.cs"]
            .into_iter()
            .map(|name| (name.into(), Vec::new()))
            .collect(),
        links: vec![],
        dirs: vec!["other/Folder.vbproj".into()],
        others: vec![],
        unnamed: vec![],
        unnamed_links: vec![],
    };
    ScopedResolutionContext::with_project_files(fixture, |ctx| {
        for (dir, expected) in [
            ("", Some("Root.VBPROJ")),
            ("src", Some("B.vbproj")),
            ("other", Some("Folder.vbproj")),
            ("missing", None),
        ] {
            assert_eq!(vb_project_file(dir, ctx).as_deref(), expected, "{dir:?}");
        }
    });
}

#[test]
fn zut_vb_project_file_without_root_is_none() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("App.vbproj", "<Project />");
    for dir in ["", "src"] {
        assert_eq!(vb_project_file(dir, &ctx), None, "{dir:?}");
    }
}
