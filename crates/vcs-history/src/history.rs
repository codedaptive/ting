//! Translate history answers at the client boundary.

use ccvcslib::{self as git, Revision, Vcs};
use repo_api::{Answer, ChangeKind, ChangedPath, Changes, ChangesSince, History};
use shared_git::repo_error;
use std::path::Path;

/// Read revisions in one directory through the supplied client.
pub struct GitHistory<'a> {
    pub vcs: &'a dyn Vcs,
    pub dir: &'a Path,
}

fn paths(changes: Vec<git::ChangedPath>) -> Vec<ChangedPath> {
    changes
        .into_iter()
        .map(|change| ChangedPath {
            path: change.path,
            kind: match change.kind {
                git::ChangeKind::Added => ChangeKind::Added,
                git::ChangeKind::Changed => ChangeKind::Changed,
                git::ChangeKind::Deleted => ChangeKind::Deleted,
                git::ChangeKind::Renamed { from } => ChangeKind::Renamed { from },
            },
        })
        .collect()
}

impl History for GitHistory<'_> {
    fn revision(&self) -> Answer<String> {
        self.vcs.revision(self.dir).map(|id| id.0).map_err(repo_error)
    }

    fn resolve_revision(&self, name: &str) -> Answer<Option<String>> {
        self.vcs
            .resolve_revision(self.dir, name)
            .map(|id| id.map(|r| r.0))
            .map_err(repo_error)
    }

    fn common_ancestor(&self, name: &str) -> Answer<Option<String>> {
        self.vcs
            .common_ancestor(self.dir, name)
            .map(|id| id.map(|r| r.0))
            .map_err(repo_error)
    }

    fn changed_between(&self, from: &str, to: &str) -> Answer<Vec<ChangedPath>> {
        self.vcs
            .changed_between(self.dir, &Revision(from.into()), &Revision(to.into()))
            .map(paths)
            .map_err(repo_error)
    }

    fn changes(&self, since: &ChangesSince) -> Answer<Option<Changes>> {
        let basis = match since {
            ChangesSince::Revision(id) => git::ChangesSince::Revision(Revision(id.clone())),
            ChangesSince::LastRevision => git::ChangesSince::LastRevision,
        };
        Ok(self
            .vcs
            .changes(self.dir, &basis)
            .map_err(repo_error)?
            .map(|delta| Changes {
                paths: paths(delta.paths),
                patch: delta.patch,
            }))
    }

    fn file_at_revision(&self, id: &str, path: &str) -> Answer<Option<String>> {
        self.vcs
            .file_at_revision(self.dir, &Revision(id.into()), path)
            .map_err(repo_error)
    }

    fn files_at_revision(&self, id: &str) -> Answer<Vec<String>> {
        let files = self
            .vcs
            .files_at_revision(self.dir, &Revision(id.into()))
            .map_err(repo_error)?;
        Ok(files.into_iter().map(|file| file.path).collect())
    }
}
