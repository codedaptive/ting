use super::synthesis_inputs_parallel;
use ::resolve_base::context::{FileReads, MemoryContext, ResolutionContext};
use ::shared::Node;
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Default)]
struct ParallelContext {
    inner: MemoryContext,
    reads: AtomicUsize,
}

impl FileReads for ParallelContext {
    fn read_file(&self, path: &str) -> Option<String> {
        self.reads.fetch_add(1, Ordering::Relaxed);
        self.inner.read_file(path)
    }
}

impl ResolutionContext for ParallelContext {
    fn file_reads(&self) -> Option<&dyn FileReads> {
        Some(self)
    }

    fn read_file(&self, path: &str) -> Option<String> {
        self.inner.read_file(path)
    }

    fn get_nodes_in_file(&self, path: &str) -> Vec<Node> {
        self.inner.get_nodes_in_file(path)
    }

    fn get_nodes_by_name(&self, name: &str) -> Vec<Node> {
        self.inner.get_nodes_by_name(name)
    }

    fn get_nodes_by_qualified_name(&self, name: &str) -> Vec<Node> {
        self.inner.get_nodes_by_qualified_name(name)
    }

    fn get_node_by_id(&self, id: &str) -> Option<Node> {
        self.inner.get_node_by_id(id)
    }

    fn get_all_files(&self) -> Vec<String> {
        self.inner.get_all_files()
    }

    fn is_indexed_file(&self, path: &str) -> bool {
        self.inner.is_indexed_file(path)
    }

    fn file_exists(&self, path: &str) -> bool {
        self.inner.file_exists(path)
    }

    fn is_directory(&self, path: &str) -> bool {
        self.inner.is_directory(path)
    }

    fn list_directories(&self, path: &str) -> Vec<String> {
        self.inner.list_directories(path)
    }

    fn get_supertype_nodes(&self, id: &str) -> Vec<Node> {
        self.inner.get_supertype_nodes(id)
    }

    fn get_unresolved_supertype_names(&self, id: &str) -> Vec<String> {
        self.inner.get_unresolved_supertype_names(id)
    }
}

#[test]
fn synthesis_inputs_parallel_scans_in_file_order() {
    let mut ctx = ParallelContext::default();
    let mut files: Vec<_> = (0..130).map(|i| format!("{i}.ts")).collect();
    files[128] = "App.tsx".into();
    files[129] = "missing.go".into();
    for file in &files[..129] {
        ctx.inner.add_file(file, "let a = 0;");
    }
    ctx.inner.add_file("2.ts", "class A {}");
    ctx.inner.add_file("127.ts", "class B {} import('./B');");
    ctx.inner.add_file("App.tsx", "<Card />");
    let mut expected = vec![None; 130];
    expected[2] = Some((false, None));
    expected[127] = Some((true, None));
    expected[128] = Some((false, Some("<Card />".into())));
    let cases: [(&str, &dyn ResolutionContext, usize); 2] = [
        ("sequential", &ctx.inner, 0),
        ("parallel", &ctx, 130),
    ];
    for (label, context, reads) in cases {
        assert_eq!(synthesis_inputs_parallel(context, &files), expected, "{label}");
        assert_eq!(ctx.reads.swap(0, Ordering::Relaxed), reads, "{label}");
    }
}
