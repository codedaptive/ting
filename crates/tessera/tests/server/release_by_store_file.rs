// codechi:test rit
use crate::fixture::{git, TempDir};
use ::index::overlay::build_overlay;
use ::index::{index_repo, IndexOptions, NoSearchSink, INDEXED_AT_COMMIT_KEY};
use ::repo_state::{GitVcs, Revision};
use ::store::location::{database_path, DEFAULT_INDEX_DIR};
use ::store::{LayeredStore, Store};
use std::path::PathBuf;

#[test]
fn zit_releasing_the_base_file_closes_both_folders() {
    use ::server_core::projects::{open_status_project, OpenProjects, ProjectHandle};
    use std::path::Path;
    use std::sync::Arc;

    let tree = TempDir::new("release-base-file");
    let base_root = tree.path.join("base");
    std::fs::create_dir_all(&base_root).unwrap();
    std::fs::write(base_root.join("base.ts"), "export function target() {}\n").unwrap();
    git(&base_root, &["init", "-q"]);
    std::fs::write(base_root.join(".git/info/exclude"), format!("{DEFAULT_INDEX_DIR}/\n")).unwrap();
    git(&base_root, &["add", "."]);
    git(&base_root, &["commit", "-q", "-m", "base"]);
    let vcs = GitVcs::default();
    let options = IndexOptions { indexed_at: Some(1_000), threads: 1, files_per_batch: 1,
        git: Some(&vcs), ..IndexOptions::default() };
    let base = Store::open_writer(&database_path(&base_root)).unwrap();
    assert!(index_repo(&base_root, &base, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    let commit = base.metadata(INDEXED_AT_COMMIT_KEY).unwrap().unwrap();
    let revision = base.content_revision().unwrap();
    let overlays = [tree.path.join("one"), tree.path.join("two")];
    for overlay in &overlays {
        git(&base_root, &["worktree", "add", "-q", "--detach", overlay.to_str().unwrap(), "HEAD"]);
        std::fs::write(overlay.join("added.ts"), "export function overlayOnly() {}\n").unwrap();
        git(overlay, &["add", "added.ts"]);
        git(overlay, &["commit", "-q", "-m", "overlay"]);
        let layer = LayeredStore::create(&database_path(overlay),
            Box::new(Store::open_reader(base.path()).unwrap())).unwrap();
        let (layer, built) = build_overlay(layer, revision, &vcs, overlay,
            &Revision(commit.clone()), &options, &mut |_| {}, None).unwrap();
        assert!(built.success, "{built:?}");
        drop(layer);
    }
    drop(base);

    let bases_of: Arc<dyn Fn(&Path) -> Vec<PathBuf> + Send + Sync> = {
        let base_root = base_root.clone();
        Arc::new(move |_| vec![base_root.clone()])
    };
    let table = OpenProjects::new({
        let bases_of = bases_of.clone();
        Arc::new(move |root| ::tool_support::project::open_indexed_project_over(root, &bases_of(root)))
    }, None).with_project_stack({
        let bases_of = bases_of.clone();
        Arc::new(move |root, key| ::server_host::overlay::layer_stack_files(root, &bases_of(root), key))
    }).with_status_opener({
        let bases_of = bases_of.clone();
        Arc::new(move |root, folder| {
            open_status_project(root, &bases_of(root), folder, None)
                .map(|p| -> Arc<dyn ProjectHandle> { Arc::new(p) })
        })
    });
    let mut handles = Vec::new();
    for overlay in &overlays {
        let project = table.open(overlay).unwrap();
        let status = table.open_status_in(overlay, None).unwrap().unwrap();
        handles.push(Arc::downgrade(&project));
        handles.push(Arc::downgrade(&status));
    }
    assert!(handles.iter().all(|handle| handle.upgrade().is_some()));
    table.release_holding_fenced(&database_path(&base_root), || {
        assert!(handles.iter().all(|handle| handle.upgrade().is_none()));
    });
    for overlay in &overlays {
        assert!(table.open(overlay).is_ok());
        assert!(table.open_status_in(overlay, None).unwrap().is_some());
    }
}
