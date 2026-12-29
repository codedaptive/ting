// codechi:test zut
use super::old_file_view::OldFileView;
use crate::test_support::with_project_files;
use crate::vbnet::source::vb_project_file;
use ::resolve_base::context::ResolutionContext;
use ::shared::test_support::FileSourceFixture;
use ::shared::Node;

struct ImportReads;

impl ResolutionContext for ImportReads {
    fn get_nodes_in_file(&self, _: &str) -> Vec<Node> {
        Vec::new()
    }
    fn get_nodes_by_name(&self, _: &str) -> Vec<Node> {
        Vec::new()
    }
    fn get_nodes_by_qualified_name(&self, _: &str) -> Vec<Node> {
        Vec::new()
    }
    fn get_node_by_id(&self, _: &str) -> Option<Node> {
        None
    }
    fn files_importing(&self, file: &str) -> Vec<String> {
        if file == "a.ts" {
            vec!["b.ts".into()]
        } else {
            Vec::new()
        }
    }
    fn files_with_failed_imports(&self, tails: &[&str]) -> Vec<String> {
        if tails == ["x"] {
            vec!["c.py".into()]
        } else {
            Vec::new()
        }
    }
    fn get_all_files(&self) -> Vec<String> {
        Vec::new()
    }
    fn is_indexed_file(&self, _: &str) -> bool {
        false
    }
    fn read_file(&self, _: &str) -> Option<String> {
        None
    }
    fn file_exists(&self, _: &str) -> bool {
        false
    }
    fn is_directory(&self, _: &str) -> bool {
        false
    }
    fn list_directories(&self, _: &str) -> Vec<String> {
        Vec::new()
    }
    fn get_supertype_nodes(&self, _: &str) -> Vec<Node> {
        Vec::new()
    }
    fn get_unresolved_supertype_names(&self, _: &str) -> Vec<String> {
        Vec::new()
    }
}

struct DirectorySource;

impl ::shared::FileSource for DirectorySource {
    fn read_files(&self, _: &[::shared::FileRequest], _: u64) -> Vec<Result<::shared::FileRead, ::shared::FileSourceError>> { unreachable!() }
    fn list_directory(&self, _: &std::path::Path) -> Result<::shared::DirListing, ::shared::FileSourceError> { unreachable!() }
    fn unnamed_paths(&self, _: &std::path::Path) -> Result<Vec<(::shared::UnnamedEntry, std::path::PathBuf)>, ::shared::FileSourceError> { unreachable!() }
    fn is_dir(&self, path: &std::path::Path) -> bool { self.dir_state(path) == ::shared::DirState::Dir }
    fn dir_state(&self, path: &std::path::Path) -> ::shared::DirState {
        match path.file_name().and_then(|name| name.to_str()) {
            Some("dir") => ::shared::DirState::Dir,
            Some("unread") => ::shared::DirState::NotRead,
            _ => ::shared::DirState::NotDir,
        }
    }
    fn canonicalize(&self, _: &std::path::Path) -> Result<std::path::PathBuf, ::shared::FileSourceError> { unreachable!() }
    fn metadata(&self, _: &std::path::Path) -> Result<::shared::FileMetadata, ::shared::FileSourceError> { unreachable!() }
    fn symlink_metadata(&self, _: &std::path::Path) -> Result<::shared::FileMetadata, ::shared::FileSourceError> { unreachable!() }
    fn read_link(&self, _: &std::path::Path) -> Result<std::path::PathBuf, ::shared::FileSourceError> { unreachable!() }
}

#[test]
fn zut_old_file_view_forwards_directory_states() {
    use ::resolve_base::context::ColdContext;
    use ::shared::DirState;
    let inner = ColdContext::with_source(std::path::Path::new("/project"), &[], &[], &[], &[], std::sync::Arc::new(DirectorySource));
    let view = OldFileView { inner: &inner, path: "unread", before: &[], text: None };
    for (path, expected) in [("dir", DirState::Dir), ("missing", DirState::NotDir), ("unread", DirState::NotRead)] {
        assert_eq!(view.dir_state(path), expected, "{path}");
    }
}

#[test]
fn zut_old_file_view_forwards_import_reads() {
    for swapped in ["a.ts", "z.ts"] {
        let view = OldFileView {
            inner: &ImportReads,
            path: swapped,
            before: &[],
            text: None,
        };
        assert_eq!(view.files_importing("a.ts"), ["b.ts"], "{swapped}");
        assert!(view.files_importing("b.ts").is_empty(), "{swapped}");
        assert_eq!(
            view.files_with_failed_imports(&["x"]),
            ["c.py"],
            "{swapped}"
        );
        assert!(
            view.files_with_failed_imports(&["y"]).is_empty(),
            "{swapped}"
        );
    }
}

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
    with_project_files(fixture, |ctx| {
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
