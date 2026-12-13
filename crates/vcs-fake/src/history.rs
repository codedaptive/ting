use crate::model::{Files, Model};
use crate::Answer;
use ccvcslib::{ChangeKind, ChangedPath, Changes, ChangesSince, Revision, VcsError};
use std::collections::BTreeSet;
use std::path::Path;

fn unknown() -> VcsError { VcsError::Failed("unknown revision".into()) }

impl Model {
    pub(crate) fn head(&self, dir: &Path) -> Answer<Revision> {
        self.tree(dir)?.head.clone().ok_or_else(unknown)
    }

    fn commit_at(&self, dir: &Path, id: &Revision) -> Answer<&(std::path::PathBuf, Option<Revision>, Files)> {
        let store = &self.tree(dir)?.store;
        let number = id.0.strip_prefix('c').filter(|s| s.len() == 39).ok_or_else(unknown)?;
        let index = usize::from_str_radix(number, 16).map_err(|_| unknown())?;
        self.commits.get(index).filter(|(s, _, _)| s == store).ok_or_else(unknown)
    }

    pub(crate) fn snapshot(&self, dir: &Path, id: &Revision) -> Answer<&Files> {
        Ok(&self.commit_at(dir, id)?.2)
    }

    pub(crate) fn resolve(&self, dir: &Path, name: &str) -> Answer<Option<Revision>> {
        let tree = self.tree(dir)?;
        if name == "HEAD" { return Ok(tree.head.clone()); }
        if let Some(id) = self.tags.get(&(tree.store.clone(), name.into())) {
            return Ok(Some(id.clone()));
        }
        let id = Revision(name.into());
        Ok(self.snapshot(dir, &id).is_ok().then_some(id))
    }

    fn line(&self, dir: &Path, id: &Revision) -> Answer<Vec<Revision>> {
        let mut line = vec![id.clone()];
        while let Some(parent) = &self.commit_at(dir, line.last().unwrap())?.1 {
            line.push(parent.clone());
        }
        Ok(line)
    }

    pub(crate) fn distance(&self, dir: &Path, a: &Revision, b: &Revision) -> Answer<u64> {
        let left = self.line(dir, a)?;
        let right = self.line(dir, b)?;
        let common = left.iter().rev().zip(right.iter().rev()).take_while(|(x,y)| x == y).count();
        Ok((left.len() + right.len() - 2 * common) as u64)
    }

    pub(crate) fn ancestor(&self, dir: &Path, name: &str) -> Answer<Option<Revision>> {
        if name.starts_with('-') { return Ok(None); }
        let other = self.resolve(dir, name)?.ok_or_else(unknown)?;
        let theirs = self.line(dir, &other)?;
        Ok(self.line(dir, &self.head(dir)?)?.into_iter().find(|r| theirs.contains(r)))
    }

    pub(crate) fn changes(&self, dir: &Path, since: &ChangesSince) -> Answer<Option<Changes>> {
        let (base, files) = match since {
            ChangesSince::Revision(id) => {
                let tree = self.tree(dir)?;
                let mut files = tree.index.clone();
                files.retain(|p, _| tree.disk.contains_key(p) || tree.skipped.contains(p));
                for (path, text) in &mut files {
                    if let Some(current) = tree.disk.get(path) { *text = current.clone(); }
                }
                (id, files)
            }
            ChangesSince::LastRevision => {
                let (_, parent, files) = self.commit_at(dir, &self.head(dir)?)?;
                let Some(id) = parent else { return Ok(None) };
                (id, files.clone())
            }
        };
        let before = self.snapshot(dir, base)?;
        let prefix = dir.strip_prefix(&self.tree(dir)?.root).unwrap();
        let local = |files: &Files| -> Files {
            files.iter().filter_map(|(name, text)| {
                let path = Path::new(name).strip_prefix(prefix).ok()?;
                Some((path.to_string_lossy().into_owned(), text.clone()))
            }).collect()
        };
        let (paths, patch) = crate::patch::changes(&local(before), &local(&files));
        Ok(Some(Changes { paths, patch: Some(patch) }))
    }
}

pub(crate) fn diff(before: &Files, after: &Files) -> Vec<ChangedPath> {
    before.keys().chain(after.keys()).collect::<BTreeSet<_>>().into_iter().filter_map(|p| {
        let kind = match (before.get(p), after.get(p)) {
            (None, Some(_)) => ChangeKind::Added,
            (Some(_), None) => ChangeKind::Deleted,
            (a, b) if a != b => ChangeKind::Changed,
            _ => return None,
        };
        Some(ChangedPath { path: p.clone(), kind })
    }).collect()
}
