use super::old_file_view::OldFileView;
use crate::synthesis::ScopedResolutionContext;
use crate::vbnet::source::vb_project_file;
use ::resolve_base::context::ResolutionContext;
use ::shared::test_support::FileSourceFixture;

#[test]
fn zut_old_file_view_passes_file_source_through() {
    let fixture = FileSourceFixture {
        files: vec![
            ("src/App.vbproj".into(), Vec::new()),
            ("src/a.vb".into(), Vec::new()),
        ],
        links: vec![],
        dirs: vec![],
        others: vec![],
        unnamed: vec![],
        unnamed_links: vec![],
    };
    ScopedResolutionContext::with_project_files(fixture, |ctx| {
        let view = OldFileView {
            inner: ctx,
            path: "src/a.vb",
            before: &[],
            text: None,
        };
        assert!(view.file_source().is_some());
        assert_eq!(vb_project_file("src", &view).as_deref(), Some("App.vbproj"));
    });
}
