//! `project_import`: the project module a file imports a name from (4fdda779 callback-synthesizer.ts:2093-2106).

use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_paths_import::resolve_import_path;
use ::resolve_base_config::ProjectConfig;
use ::resolve_base_model::types::ImportMapping;
use ::shared_model::NodeKind;

use crate::language_for_jsx_file::language_for_jsx_file;

/// The module of the project `file` imports `name` from (one whose file node the index holds), and the export the
/// import names: `default` for a default import, else the imported name. `None` for a namespace import, a
/// package's module, or a path only the app's build resolves. `mappings` are `file`'s imports.
pub fn project_import(
    ctx: &dyn ResolutionContext,
    cfg: &ProjectConfig,
    mappings: &[ImportMapping],
    name: &str,
    file: &str,
) -> Option<(String, String)> {
    let binding = mappings
        .iter()
        .find(|m| m.local_name == name)
        .filter(|m| !m.is_namespace)?;
    let module = binding.resolved_path.clone().or_else(|| {
        resolve_import_path(&binding.source, file, language_for_jsx_file(file), ctx, cfg)
    })?;
    if !ctx.get_nodes_in_file(&module).iter().any(|n| n.kind == NodeKind::File) {
        return None;
    }
    let exported = if binding.is_default || binding.exported_name == "default" {
        "default".to_string()
    } else {
        binding.exported_name.clone()
    };
    Some((module, exported))
}
