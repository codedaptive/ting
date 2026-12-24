// codechi:test zit
mod integration {
    use super::super::{MemoBounds, StoreContext};
    use crate::context::ResolutionContext;
    use crate::test_support::{assert_source_reads, TempStore};
    use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
    use std::sync::Arc;

    #[test]
    fn with_source() {
        let project = TempStore::new("with-source");
        let root = project.root();
        let source =
            MemoryFileSource::from_fixture(&root, &FileSourceFixture::contract(), None, false);
        assert_source_reads(&StoreContext::with_source(
            &project.store,
            &root,
            MemoBounds::default(),
            Arc::new(source),
        ));
        assert!(StoreContext::new(&project.store, root)
            .file_source()
            .is_some());
    }
}
