//! `resolve_scoped_module_ref`: `module.M:<child>` across the module boundary (fork 4fdda779
//! src/resolution/frameworks/terraform.ts:124-211; the remote-output branch, :147-185, is `resolve_remote_output`).

use ::resolve_base_paths::dir_of;
use crate::join_relative::join_relative;
use crate::read_node_span_match::read_node_span_match;
use crate::resolve_remote_output::resolve_remote_output;
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared_model::{Node, NodeKind};
use regex::Regex;
use std::sync::LazyLock;

/// A module's literal `source = "..."` (terraform.ts:144, `readModuleAttr(decl, 'source')`): group 1 the source.
static SOURCE: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r#"^\s*source\s*=\s*"([^"]+)""#));

/// The target of `module.<module_name>:<child>`: the `module` declaration in the reference's directory (else the
/// only one in the project), whose literal source is read from its file. A `remote-output.` child goes to
/// `resolve_remote_output`; otherwise only a local `./`/`../` source bridges (terraform.ts:187-190), to its entry
/// file for `file` or to the child's own qualified name declared in the source directory, both 0.95.
pub(crate) fn resolve_scoped_module_ref(
    r: &UnresolvedRef,
    module_name: &str,
    child: &str,
    ctx: &dyn ResolutionContext,
) -> Option<ResolvedRef> {
    let ref_dir = dir_of(&r.file_path);
    let decls: Vec<Node> = ctx
        .get_nodes_by_qualified_name(&format!("module.{module_name}"))
        .into_iter()
        .filter(|n| n.kind == NodeKind::Module)
        .collect();
    // terraform.ts:140-142.
    let decl = decls
        .iter()
        .find(|d| dir_of(&d.file_path) == ref_dir)
        .or_else(|| decls.first().filter(|_| decls.len() == 1))?;
    let source = read_node_span_match(decl, SOURCE.as_ref().ok()?, ctx)?;
    if let Some(output) = child.strip_prefix("remote-output.") {
        return resolve_remote_output(r, decl, &source, output, ctx);
    }
    if !(source.starts_with("./") || source.starts_with("../")) {
        return None;
    }
    let target_dir = join_relative(dir_of(&decl.file_path), &source);
    let target = if child == "file" {
        entry_file_node(&target_dir, ctx)?
    } else {
        ctx.get_nodes_by_qualified_name(child)
            .into_iter()
            .find(|c| dir_of(&c.file_path) == target_dir)?
    };
    Some(ResolvedRef::new(r, &target.id, 0.95, ResolvedBy::Framework))
}

/// terraform.ts:193-203: the file node of the directory's `main.tf`, else of its first `.tf`/`.tofu` file in sorted
/// order (`get_all_files` is sorted).
fn entry_file_node(dir: &str, ctx: &dyn ResolutionContext) -> Option<Node> {
    let tf_files: Vec<String> = ctx
        .get_all_files()
        .into_iter()
        .filter(|f| dir_of(f) == dir && (f.ends_with(".tf") || f.ends_with(".tofu")))
        .collect();
    let entry = tf_files
        .iter()
        .find(|f| f.ends_with("/main.tf") || *f == "main.tf")
        .or_else(|| tf_files.first())?;
    ctx.get_nodes_in_file(entry)
        .into_iter()
        .find(|n| n.kind == NodeKind::File)
}
