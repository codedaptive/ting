//! In-memory graphs and filesystem fixtures for resolver tests.
mod memory_context;
mod memory_context_resolution;

use shared_model::Node;
pub use memory_context::MemoryContext;

/// A `MemoryContext` holding the given nodes.
pub fn context_of(nodes: Vec<Node>) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for n in nodes {
        ctx.add_node(n);
    }
    ctx
}

/// Build a disk-only fixture. Repeating a path replaces its contents.
pub fn disk_context(files: &[(&str, String)]) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for (path, content) in files {
        ctx.add_disk_file(path, content);
    }
    ctx
}

/// Build an indexed fixture with source text and supertype edges.
/// A parent missing from the supplied nodes is recorded by its unresolved name.
pub fn graph(nodes: Vec<Node>, files: &[(&str, &str)], parents: &[(&str, &str)]) -> MemoryContext {
    let mut ctx = context_of(nodes);
    for (path, text) in files {
        ctx.add_file(path, text);
    }
    for (child, parent) in parents {
        if resolve_base_model::context::ResolutionContext::get_node_by_id(&ctx, parent).is_some() {
            ctx.record_supertype(child, parent);
        } else {
            ctx.record_unresolved_supertype(child, parent);
        }
    }
    ctx
}

mod bound_import;
pub use bound_import::BoundImport;
