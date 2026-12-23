// codechi:test rit
use super::csharp_project_files::csharp_project_files;
use crate::name_match::ExactNameMemo;
use crate::synthesis::ScopedResolutionContext;
use ::resolve_base::context::MemoryContext;
use ::shared::test_support::FileSourceFixture;

#[test]
fn csharp_project_files_from_source() {
    let fixture = FileSourceFixture {
        files: vec![
            ("App.csproj".into(), b"root".to_vec()),
            ("src/a.PROPS".into(), b"properties".to_vec()),
            ("src/App.csproj".into(), b"nested".to_vec()),
            ("src/x.cs".into(), b"ignored".to_vec()),
        ],
        links: vec![("src/B.props".into(), "missing".into())],
        dirs: vec![],
        others: vec![],
        unnamed: vec![],
        unnamed_links: vec![],
    };
    ScopedResolutionContext::with_project_files(fixture, |ctx| {
        let memo = ExactNameMemo::default();
        for (dir, expected) in [
            (None, vec![("App.csproj", "root")]),
            (Some("src"), vec![("App.csproj", "nested"), ("a.PROPS", "properties")]),
            (Some("missing"), vec![]),
        ] {
            let files = csharp_project_files(dir, ctx, &memo);
            let actual: Vec<_> = files.iter().map(|(name, file)| (name.as_str(), file.text.as_str())).collect();
            assert_eq!(actual, expected, "{dir:?}");
        }
    });
}

#[test]
fn csharp_no_project_root_lists_no_project_file() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("App.csproj", "<Project />");
    assert!(csharp_project_files(None, &ctx, &ExactNameMemo::default()).is_empty());
}
