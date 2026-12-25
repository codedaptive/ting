use super::ResolverPool;

impl ResolverPool<'_> {
    pub(crate) fn workers(&self) -> usize {
        self.handles.len()
    }
}
