pub(super) fn rust_project(files: &[(&str, &str)]) -> resolve_context_memory::MemoryContext {
    let mut ctx = resolve_context_memory::MemoryContext::default();
    for &(path, text) in files {
        if path.ends_with(".toml") {
            ctx.add_disk_file(path, text);
            continue;
        }
        ctx.add_file(path, text);
        for node in extract_base::kernel_parse::extract_file(path, text, shared_model::Language::Rust).unwrap().nodes {
            ctx.add_node(node);
        }
    }
    ctx
}
