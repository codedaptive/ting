//! History answers are keyed by the exact arguments to each query.

use super::answer;
use repo_api::*;
use std::collections::HashMap;

#[derive(Default)]
pub struct FakeHistory {
    pub revision: Option<Answer<String>>,
    pub names: HashMap<String, Answer<Option<String>>>,
    pub ancestors: HashMap<String, Answer<Option<String>>>,
    pub between: HashMap<(String, String), Answer<Vec<ChangedPath>>>,
    pub changes: HashMap<ChangesSince, Answer<Option<Changes>>>,
    pub contents: HashMap<(String, String), Answer<Option<String>>>,
    pub files: HashMap<String, Answer<Vec<String>>>,
}

impl History for FakeHistory {
    fn revision(&self) -> Answer<String> {
        answer(self.revision.as_ref())
    }

    fn resolve_revision(&self, name: &str) -> Answer<Option<String>> {
        answer(self.names.get(name))
    }

    fn common_ancestor(&self, name: &str) -> Answer<Option<String>> {
        answer(self.ancestors.get(name))
    }

    fn changed_between(&self, from: &str, to: &str) -> Answer<Vec<ChangedPath>> {
        answer(self.between.get(&(from.into(), to.into())))
    }

    fn changes(&self, since: &ChangesSince) -> Answer<Option<Changes>> {
        answer(self.changes.get(since))
    }

    fn file_at_revision(&self, id: &str, path: &str) -> Answer<Option<String>> {
        answer(self.contents.get(&(id.into(), path.into())))
    }

    fn files_at_revision(&self, id: &str) -> Answer<Vec<String>> {
        answer(self.files.get(id))
    }
}
