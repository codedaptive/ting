use super::BuilderQueue;

impl BuilderQueue {
    pub(crate) fn has_unclaimed(&self) -> bool {
        self.unclaimed
    }
}
