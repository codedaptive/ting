use index_build::index_repo;
use index_search::NoSearchSink;
use index_types::IndexOptions;
use resolve_base_store::StoreContext;
use std::fs;
use store_handle::Store;

#[test]
fn indexed_workspaces() {
    let tmp = tempfile::tempdir().unwrap();
    for lang in ["python", "rust"] {
        let root = tmp.path().join(lang);
        fs::create_dir_all(&root).unwrap();
        let write = |file: &str, s: &str| {
            let path = root.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, s).unwrap();
        };
        if lang == "python" {
            write("x/first.py", "from y import second\n");
            write(
                "y/second.py",
                "def load():\n    from x import first\n    return first\n",
            );
            write("a/main.py","import sys\nfrom pathlib import Path\nsys.path.insert(0,str(Path(__file__).resolve().parents[1] / 'b'))\nimport worker\n");
            write("b/worker.py", "from c import task\n");
            write("c/__init__.py", "from . import task\n");
            write("c/task.py", "import d.mod\n");
            write("d/mod.py", "from e import run\n");
            write("e/__init__.py", "def run(): return open('data')\n");
        } else {
            write("Cargo.toml", "[workspace]\nmembers = [\"a\",\"b\",\"c\",\"d\",\"e\"]\n");
            for (name, next) in [("a", "b"), ("b", "c"), ("c", "d"), ("d", "e"), ("e", "")] {
                let mut manifest = format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\n");
                let mut code = "pub fn run() { let _ = std::fs::read(\"data\"); }".into();
                if !next.is_empty() {
                    manifest += &format!("[dependencies]\n{next} = {{ path = \"../{next}\" }}\n");
                    code = format!("pub fn run() {{ {next}::run(); }}");
                }
                write(&format!("{name}/Cargo.toml"), &manifest);
                write(&format!("{name}/src/lib.rs"), &code);
            }
        }
        let graph = Store::open_writer(&tmp.path().join(format!("{lang}.db"))).unwrap();
        let result = index_repo(
            &root,
            &graph,
            &IndexOptions::default(),
            &mut NoSearchSink,
            &mut |_| {},
            None,
        )
        .unwrap();
        assert!(result.success);
        let units = resolve_paths::units(&graph, &StoreContext::new(&graph, &root)).unwrap();
        let index = resolve_paths::read(&graph, units, tool_support_edges::is_candidate_edge).unwrap();
        let answer = refactor_candidates::candidates(&index, &[], true);
        let second = resolve_paths::units(&graph, &StoreContext::new(&graph, &root)).unwrap();
        let reread = resolve_paths::read(&graph, second, tool_support_edges::is_candidate_edge).unwrap();
        assert_eq!(
            answer.to_string(),
            refactor_candidates::candidates(&reread, &[], true).to_string()
        );
        let rows = answer["candidates"].as_array().unwrap();
        assert!(
            rows.iter()
                .any(|c| c["evidence"]["chain"] == serde_json::json!(["a", "b", "c", "d", "e"])),
            "{lang} {answer}"
        );
        assert!(
            rows.iter().any(|c| c["kind"] == "hub" && c["unit"] == "e"),
            "{lang} {answer}"
        );
        if lang == "python" {
            let cycles: Vec<_> = rows.iter().filter(|r| r["evidence"]["cycle"].is_array()).collect();
            assert_eq!(cycles.len(), 1, "{answer}");
            assert_eq!(cycles[0]["evidence"]["cycle"], serde_json::json!(["x", "y"]));
            assert_eq!(cycles[0]["evidence"]["closing"]["site"]["line"], 2);
        }
        graph.close().unwrap();
    }
}
