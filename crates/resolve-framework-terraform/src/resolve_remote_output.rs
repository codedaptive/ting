//! `resolve_remote_output`: the cloudposse/atmos remote-state bridge, `module.M:remote-output.X` to another
//! component's `output "X"` (fork 4fdda779 src/resolution/frameworks/terraform.ts:147-185).

use ::resolve_base_paths::dir_of;
use crate::read_node_span_match::read_node_span_match;
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared_model::Node;
use regex::Regex;
use std::sync::LazyLock;

/// A remote-state module source (terraform.ts:156).
static REMOTE_STATE: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"/remote-state(/|$)"));

/// A literal `component = "..."` (terraform.ts:157, `readModuleAttr(decl, 'component')`): group 1 the component.
static COMPONENT: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r#"^\s*component\s*=\s*"([^"]+)""#));

/// `component = var.V` alone on its line (terraform.ts:163): group 1 the variable.
static COMPONENT_VAR: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"^\s*component\s*=\s*var\.([A-Za-z0-9_-]+)\s*$"));

/// A variable's literal `default = "..."` (terraform.ts:169): group 1 the default.
static DEFAULT: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r#"^\s*default\s*=\s*"([^"]+)""#));

/// The `output.<output>` declared in the directory of the component `decl` reads, at 0.9, when `source` is the
/// remote-state module and the component is static: a literal, or one hop through a same-directory variable's
/// literal default. A component directory is one equal to the component or ending in `/<component>`; when outputs
/// sit in more than one such directory there is no edge (terraform.ts:183).
pub(crate) fn resolve_remote_output(
    r: &UnresolvedRef,
    decl: &Node,
    source: &str,
    output: &str,
    ctx: &dyn ResolutionContext,
) -> Option<ResolvedRef> {
    if !REMOTE_STATE.as_ref().ok()?.is_match(source) {
        return None;
    }
    let component = match read_node_span_match(decl, COMPONENT.as_ref().ok()?, ctx) {
        Some(literal) => literal,
        None => component_via_variable(decl, ctx)?,
    };
    let nested = format!("/{component}");
    let outs: Vec<Node> = ctx
        .get_nodes_by_qualified_name(&format!("output.{output}"))
        .into_iter()
        .filter(|o| {
            let dir = dir_of(&o.file_path);
            dir == component || dir.ends_with(&nested)
        })
        .collect();
    let first = outs.first()?;
    let first_dir = dir_of(&first.file_path);
    if outs.iter().any(|o| dir_of(&o.file_path) != first_dir) {
        return None;
    }
    Some(ResolvedRef::new(r, &first.id, 0.9, ResolvedBy::Framework))
}

/// terraform.ts:158-171: `component = var.V` with exactly one `variable "V"` in the declaration's directory, whose
/// literal default names the component.
fn component_via_variable(decl: &Node, ctx: &dyn ResolutionContext) -> Option<String> {
    let variable = read_node_span_match(decl, COMPONENT_VAR.as_ref().ok()?, ctx)?;
    let decl_dir = dir_of(&decl.file_path);
    let declared: Vec<Node> = ctx
        .get_nodes_by_qualified_name(&format!("var.{variable}"))
        .into_iter()
        .filter(|n| dir_of(&n.file_path) == decl_dir)
        .collect();
    match declared.as_slice() {
        [only] => read_node_span_match(only, DEFAULT.as_ref().ok()?, ctx),
        _ => None,
    }
}
