//! Cargo workspaces for the Rust framework's crate map: a root manifest with its `members` line as TOML text, one member
//! crate per `(directory, package)`, and a module node at each crate's `src/lib.rs`. `crate_dir` asks the Rust framework
//! for the crate a package name resolves to, through its public `resolve`.

use ::resolve_context_memory::MemoryContext;
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_frameworks::FrameworkRegistry;
use ::resolve_scope_data::RustMemo;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::NodeKind;
use ::shared_model::ReferenceKind;

use super::{hand_node, reference};

/// `members_toml` is the workspace's `members` line exactly as the manifest writes it (its backslashes included).
pub fn workspace(members_toml: &str, crates: &[(&str, &str)]) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("Cargo.toml", &format!("[workspace]\n{members_toml}\n"));
    for (dir, package) in crates {
        ctx.add_disk_file(
            &format!("{dir}/Cargo.toml"),
            &format!("[package]\nname = \"{package}\"\nversion = \"0.1.0\"\n"),
        );
        let lib = format!("{dir}/src/lib.rs");
        ctx.add_disk_file(&lib, "pub fn api() {}\n");
        ctx.add_node(hand_node(
            NodeKind::Module,
            &package.replace('-', "_"),
            &package.replace('-', "_"),
            &lib,
            Language::Rust,
            1,
        ));
    }
    ctx
}

/// The directory of the crate `name` resolves to through the Rust framework, when it resolves to a crate's library.
pub fn crate_dir(ctx: &MemoryContext, name: &str) -> Option<String> {
    let registry = FrameworkRegistry::default();
    let rust = registry.get("rust")?;
    let r = reference(
        "fn:src/main.rs:main:1",
        name,
        ReferenceKind::Edge(EdgeKind::References),
        Language::Rust,
        "src/main.rs",
        1,
    );
    let answer = rust.resolve(&r, ctx, &RustMemo::default())?;
    let file = ctx.get_node_by_id(&answer.target_node_id)?.file_path;
    file.strip_suffix("/src/lib.rs").map(str::to_string)
}
