mod integration {
    use super::super::StoreContext;
    use crate::context::ResolutionContext;
    use crate::test_support::TempStore;

    #[test]
    fn file_reads() {
        let project = TempStore::new("file-reads");
        project.write("src/main.ts", "class App {}\n");
        let ctx = StoreContext::new(&project.store, project.root());
        let reads = ctx.file_reads().unwrap();
        for (path, expected) in [("src/main.ts", Some("class App {}\n")), ("missing.ts", None)] {
            assert_eq!(reads.read_file(path).as_deref(), expected, "{path}");
        }
    }
}
