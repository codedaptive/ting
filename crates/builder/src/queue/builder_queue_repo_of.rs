use super::BuilderQueue;

impl BuilderQueue {
    pub(crate) fn repo_of(&self, root: &str) -> Option<&str> {
        self.repos.get(root).map(String::as_str)
    }
}
