use std::collections::HashSet;
use std::path::{Path, PathBuf};

use ::index::overlay::{catch_up_overlay, sync_base};
use ::index::{index_repo, IndexOptions, NoSearchSink, SyncResult};
use ::repo_state::GitVcs;
use ::store::{LayeredStore, Store};

use super::{git, snapshot, temp_tree, write, TempTree};

pub struct LayerScript {
    pub tree: TempTree,
    pub root: PathBuf,
    pub zone: PathBuf,
    pub request: PathBuf,
    pub base: Store,
    pub vcs: GitVcs,
}

impl LayerScript {
    pub fn new(name: &str, files: &[(&str, &str)]) -> Self {
        let tree = temp_tree(name);
        let root = tree.root.join("root");
        for (path, body) in files {
            write(&root, path, body);
        }
        git(&root, &["init", "-q"]);
        git(&root, &["add", "."]);
        git(&root, &["commit", "-q", "-m", "root"]);
        let vcs = GitVcs::default();
        let base = Store::open_writer(&tree.root.join("root.db")).unwrap();
        let options = Self::options(&vcs);
        assert!(index_repo(&root, &base, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
        let zone = tree.root.join("zone");
        git(&tree.root, &["clone", "-q", root.to_str().unwrap(), zone.to_str().unwrap()]);
        let request = tree.root.join("request");
        git(&tree.root, &["clone", "-q", zone.to_str().unwrap(), request.to_str().unwrap()]);
        std::fs::create_dir_all(tree.root.join("zone-index")).unwrap();
        std::fs::create_dir_all(tree.root.join("request-index")).unwrap();
        Self { tree, root, zone, request, base, vcs }
    }

    pub fn options(vcs: &GitVcs) -> IndexOptions<'_> {
        IndexOptions { indexed_at: Some(1_000), threads: 1, files_per_batch: 1, resolve: true,
            git: Some(vcs), ..IndexOptions::default() }
    }

    pub fn commit(&self, folder: &Path) {
        git(folder, &["add", "-A"]);
        git(folder, &["commit", "-q", "-m", "change"]);
    }

    pub fn delete(&self, folder: &Path, path: &str) {
        std::fs::remove_file(folder.join(path)).unwrap();
    }

    pub fn rewrite_root(&self) {
        git(&self.root, &["add", "-A"]);
        let tree = git(&self.root, &["write-tree"]);
        let commit = git(&self.root, &["commit-tree", &tree, "-m", "rewritten root"]);
        git(&self.root, &["update-ref", "refs/heads/main", &commit]);
        let result = sync_base(&self.root, &self.base, &mut None, &self.vcs, &Self::options(&self.vcs),
            &mut |_| {}, None).unwrap();
        assert!(result.success, "{result:?}");
    }

    pub fn prune_parent_commit(&self) {
        git(&self.zone, &["fetch", "-q", "origin"]);
        git(&self.zone, &["switch", "-q", "--detach", "origin/main"]);
        git(&self.zone, &["branch", "-f", "main", "origin/main"]);
        git(&self.zone, &["switch", "-q", "main"]);
        git(&self.zone, &["reflog", "expire", "--expire=now", "--all"]);
        git(&self.zone, &["gc", "--prune=now", "-q"]);
    }

    pub fn shallow_root(&self) -> PathBuf {
        let folder = self.tree.root.join("shallow");
        git(&self.tree.root, &["clone", "-q", "--depth", "1", &format!("file://{}", self.root.display()),
            folder.to_str().unwrap()]);
        folder
    }

    pub fn move_root(&self) {
        self.commit(&self.root);
        let result = sync_base(&self.root, &self.base, &mut None, &self.vcs, &Self::options(&self.vcs),
            &mut |_| {}, None).unwrap();
        assert!(result.success, "{result:?}");
    }

    pub fn rebase(&self, folder: &Path) {
        git(folder, &["fetch", "-q", "origin"]);
        git(folder, &["rebase", "-q", "origin/main"]);
    }

    pub fn zone_db(&self) -> PathBuf {
        self.tree.root.join("zone-index").join(::store::location::DATABASE_FILENAME)
    }

    pub fn zone(&self) -> (Store, Option<SyncResult>) {
        self.zone_at(&self.zone)
    }

    pub fn zone_at(&self, folder: &Path) -> (Store, Option<SyncResult>) {
        catch_up_overlay(&self.zone_db(), &|| Ok(Box::new(Store::open_reader(self.base.path()).unwrap())),
            &self.vcs, folder, &Self::options(&self.vcs), &mut |_| {}, None).unwrap()
    }

    pub fn request(&self) -> (Store, Option<SyncResult>) {
        let zone = || LayeredStore::open_reader(&self.zone_db(),
            Box::new(Store::open_reader(self.base.path()).unwrap())).unwrap();
        catch_up_overlay(&self.tree.root.join("request-index").join(::store::location::DATABASE_FILENAME), &|| Ok(Box::new(zone())), &self.vcs, &self.request,
            &Self::options(&self.vcs), &mut |_| {}, None).unwrap()
    }

    pub fn cold(&self, folder: &Path) -> Store {
        let store = Store::open_writer(&self.tree.root.join(format!("cold-{}.db", folder.file_name().unwrap().to_string_lossy()))).unwrap();
        assert!(index_repo(folder, &store, &Self::options(&self.vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
        store
    }
}

pub fn answers(store: &Store) -> Vec<String> {
    let files = store.all_files().unwrap();
    let records: HashSet<String> = files.iter().map(|file| format!("{file:?}")).collect();
    let mut rows: Vec<_> = snapshot(store).into_iter().filter(|row| !records.contains(row)).collect();
    rows.extend(files.into_iter().map(|file| format!("{:?}",
        (file.path, file.content_hash, file.language, file.size, file.node_count))));
    rows.sort();
    rows
}
