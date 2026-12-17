use ::resolve_context_memory::MemoryContext;
use resolve_paths::workspace_unit;

#[test]
fn a_files_cargo_crate_or_javascript_package() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Cargo.toml", "[workspace]\nmembers = [\"crates/core\"]\n[package]\nname = \"root\"\n");
    ctx.add_file("crates/core/Cargo.toml", "[package]\nname = \"core\"\n");
    ctx.add_file("package.json", "{\"workspaces\": [\"web/*\"]}");
    ctx.add_file("web/ui/package.json", "{\"name\": \"ui\"}");
    let rows: &[(&str, Option<&str>)] = &[
        ("crates/core/src/lib.rs", Some("crates/core")),
        ("src/main.rs", Some("")),
        ("web/ui/index.ts", Some("web/ui")),
        ("tools/run.js", Some("")),
        ("crates/core/README.md", Some("crates/core")),
        ("web/ui/build.rs", Some("web/ui")),
    ];
    for &(file, expected) in rows {
        assert_eq!(workspace_unit(&ctx, file).as_deref(), expected, "{file}");
    }
}

#[test]
fn python_obeys_workspace_boundaries() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("pkg/sub/x.py", "");
    assert_eq!(workspace_unit(&ctx, "pkg/sub/x.py"), None);
    ctx.add_file("Cargo.toml", "[package]\nname = \"root\"\n");
    assert_eq!(workspace_unit(&ctx, "pkg/sub/x.py").as_deref(), Some(""));
}

#[test]
fn projection_matches_workspace_owners() {
    use graph_api::FileWrites;
    use graph_data::StoreBatch;
    let graph = graph_memory::MemoryGraph::default();
    let mut ctx = MemoryContext::default();
    ctx.add_file("Cargo.toml", "[package]\nname = \"root\"\n");
    ctx.add_file("package.json", r#"{"workspaces":["web/*"]}"#);
    ctx.add_file("web/ui/package.json", r#"{"name":"@app/ui"}"#);
    ctx.add_file("web/js/package.json", r#"{"name":"@app/js"}"#);
    let mut files = vec![];
    for (path, language) in [("src/sub/a.py", "python"), ("web/ui/scripts/b.py", "python"),
                             ("web/js/src/c.js", "javascript")] {
        ctx.add_file(path, "");
        files.push(serde_json::from_value(serde_json::json!({
            "path":path,"language":language,"contentHash":source_hash::hash_content(""),
            "size":0,"modifiedAt":0,"indexedAt":1,"nodeCount":0
        })).unwrap());
    }
    graph.write_batch(&StoreBatch { files: &files, ..Default::default() }).unwrap();
    let view = resolve_paths::units(&graph, &ctx).unwrap();
    assert_eq!(view.folders["src/sub/a.py"], ".");
    assert_eq!(view.folders["web/ui/scripts/b.py"], "web/ui");
    assert!(view.names["web/ui"].contains("@app/ui"));
    assert_eq!(view.unsupported["web/js"], "javascript");
    assert_eq!(view.unsupported["@app/js"], "javascript");
}
