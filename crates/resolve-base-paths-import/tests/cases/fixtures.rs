use serde_json::Value;
use resolve_context_memory::MemoryContext;
/// Indexed source files (empty) plus on-disk files that are not indexed (configs and manifests).
pub(crate) fn project(indexed: &[&str], disk: &[(&str, Value)]) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for path in indexed {
        ctx.add_file(path, "");
    }
    for (path, content) in disk {
        ctx.add_disk_file(path, &content.to_string());
    }
    ctx
}
