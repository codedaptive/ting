use crate::{Answer, Step};
use ccvcslib::{Revision, SiblingWorkingCopy, VcsError, WorktreeLink};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

pub(crate) type Files = BTreeMap<String, String>;

#[derive(Clone, Default)]
pub(crate) struct Tree {
    pub root: PathBuf,
    pub store: PathBuf,
    pub head: Option<Revision>,
    pub disk: Files,
    pub index: Files,
    pub skipped: BTreeSet<String>,
    pub ignored: BTreeSet<String>,
    pub raw: BTreeMap<Vec<u8>, String>,
    pub removed: bool,
    pub bare: bool,
    pub pins: BTreeMap<String, Revision>,
}

/// Trees share commits but have independent files, staging areas and heads.
#[derive(Default)]
pub(crate) struct Model {
    pub(crate) trees: BTreeMap<PathBuf, Tree>,
    pub(crate) commits: Vec<(PathBuf, Option<Revision>, Files)>,
    pub(crate) tags: BTreeMap<(PathBuf, String), Revision>,
    common: BTreeMap<PathBuf, Option<PathBuf>>,
    broken: BTreeSet<PathBuf>,
}

impl Model {
    pub(crate) fn tree(&self, path: &Path) -> Answer<&Tree> {
        if self.broken.contains(path) { return Err(VcsError::Failed("broken marker".into())); }
        path.ancestors().find_map(|p| self.trees.get(p)).ok_or(VcsError::NotAWorkingCopy)
    }

    pub(crate) fn init(&mut self, root: &Path) {
        self.trees.entry(root.to_owned()).or_insert_with(|| Tree {
            root: root.to_owned(), store: root.join(".git"), ..Default::default()
        });
    }

    pub(crate) fn apply(&mut self, root: &Path, step: Step<'_, VcsError>) -> Answer<()> {
        if matches!(step, Step::BrokenMarker) {
            self.broken.insert(root.to_owned());
            return Ok(());
        }
        let tree = self.trees.get_mut(root).ok_or(VcsError::NotAWorkingCopy)?;
        match step {
            Step::WriteRaw(path, text) => { tree.raw.insert(path.into(), text.into()); }
            Step::Tag(name) => {
                let head = tree.head.clone().ok_or_else(|| VcsError::Failed("unborn".into()))?;
                self.tags.insert((tree.store.clone(), name.into()), head);
            }
            Step::Orphan => tree.head = None,
            Step::MissingCommon => { self.common.insert(root.into(), None); }
            Step::RedirectCommon(path) => { self.common.insert(root.into(), Some(path.into())); }
            Step::RemoveCheckout => {
                tree.head = None;
                tree.removed = true;
            }
            Step::Bare => tree.bare = true,
            Step::Write(path, text) => { tree.disk.insert(path.into(), text.into()); }
            Step::Remove(path) => { tree.disk.remove(path); }
            Step::Ignore(folder) => { tree.ignored.insert(folder.into()); }
            Step::LeaveOut(path) => {
                if !tree.index.contains_key(path) { return Err(VcsError::Failed("untracked path".into())); }
                tree.skipped.insert(path.into());
                tree.disk.remove(path);
            }
            Step::Link(path) => {
                let disk = self.tree(root)?.head.as_ref().map(|id| self.snapshot(root, id)).transpose()?
                    .cloned().unwrap_or_default();
                let copy = Tree { root: path.to_owned(), disk: disk.clone(), index: disk,
                    bare: false, raw: Default::default(), skipped: Default::default(), ..self.tree(root)?.clone() };
                self.trees.insert(path.to_owned(), copy);
            }
            Step::BrokenMarker | Step::Fail(..) => unreachable!(),
        }
        Ok(())
    }

    pub(crate) fn stage(&mut self, dir: &Path) -> Answer<()> {
        let root = self.tree(dir)?.root.clone();
        let tree = self.trees.get_mut(&root).unwrap();
        let mut index = tree.disk.clone();
        index.retain(|p, _| !tree.ignored(p));
        for path in &tree.skipped {
            if let Some(text) = tree.index.get(path) { index.insert(path.clone(), text.clone()); }
        }
        tree.index = index;
        Ok(())
    }

    pub(crate) fn commit(&mut self, dir: &Path) -> Answer<Revision> {
        let tree = self.tree(dir)?;
        let root = tree.root.clone();
        let revision = Revision(format!("c{:039x}", self.commits.len()));
        self.commits.push((tree.store.clone(), tree.head.clone(), tree.index.clone()));
        self.trees.get_mut(&root).unwrap().head = Some(revision.clone());
        Ok(revision)
    }

    pub(crate) fn marker(&self, dir: &Path) -> WorktreeLink {
        if self.broken.contains(dir) { return WorktreeLink::Unknown; }
        match self.trees.get(dir) {
            None => WorktreeLink::Absent,
            Some(t) if dir.join(".git") == t.store => WorktreeLink::Folder,
            Some(t) => WorktreeLink::Linked {
                admin: t.admin(),
                common: self.common.get(dir).cloned().unwrap_or_else(|| Some(t.store.clone())),
            },
        }
    }

    pub(crate) fn siblings(&self, dir: &Path) -> Answer<Vec<SiblingWorkingCopy>> {
        let store = &self.tree(dir)?.store;
        let mut copies: Vec<_> = self.trees.values().filter(|t| t.store == *store && !t.bare).collect();
        copies.sort_by_key(|t| t.root.join(".git") != *store);
        Ok(copies.into_iter().map(|t| SiblingWorkingCopy {
            root: t.root.clone(), revision: t.head.clone(),
            branch: t.root.file_name().filter(|_| !t.removed).map(|n| format!("refs/heads/{}", n.to_string_lossy())),
        }).collect())
    }
}

impl Tree {
    pub(crate) fn admin(&self) -> PathBuf {
        if self.store == self.root.join(".git") { return self.store.clone(); }
        self.store.join("worktrees").join(self.root.file_name().unwrap_or_default())
    }
}
