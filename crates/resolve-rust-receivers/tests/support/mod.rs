pub(super) fn rust_project(files: &[(&str, &str)]) -> resolve_base_model::context::MemoryContext {
    let mut ctx = resolve_base_model::context::MemoryContext::default();
    for &(path, text) in files {
        if path.ends_with(".toml") {
            ctx.add_disk_file(path, text);
            continue;
        }
        ctx.add_file(path, text);
        for node in extract::extract_file(path, text, shared_model::Language::Rust).unwrap().nodes {
            ctx.add_node(node);
        }
    }
    ctx
}
