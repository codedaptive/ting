//! `exported_component_in`: the component a file exports under a name, through barrels (4fdda779
//! frameworks/react.ts:524-604); the module's own export is read in `exported_local.rs`.

use std::collections::BTreeSet;

use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_paths_import::resolve_import_path;
use ::resolve_base_config::ProjectConfig;
use ::resolve_base_model::types::ReExport;
use ::strip_comments::strip_comments::{strip_comments_for_regex, CommentLang};

use crate::exported_local::exported_local;
use crate::max_reexport_hops::MAX_REEXPORT_HOPS;
use crate::own_export::own_export;
use crate::re_exports_of::re_exports_of;
use resolve_react_bindings::script_language;

/// The node id of the component `file` exports as `name`: one it declares, or one it forwards from the module that
/// declares it (`export { default } from './page'`, `export * from './page'`, an import it exports again). A name the
/// file exports itself hides one an `export *` would forward, and a name two `export *` modules both forward is
/// exported by neither. `visited` holds the files already passed; `reads` collects every file read, in order, once.
pub(crate) fn exported_component_in(
    file: &str,
    name: &str,
    ctx: &dyn ResolutionContext,
    cfg: &ProjectConfig,
    visited: &BTreeSet<String>,
    reads: &mut Vec<String>,
) -> Option<String> {
    if visited.contains(file) || visited.len() > MAX_REEXPORT_HOPS {
        return None;
    }
    if !reads.iter().any(|r| r == file) {
        reads.push(file.to_string());
    }
    let language = script_language(file);
    let mut through = visited.clone();
    through.insert(file.to_string());
    let forwarded = |source: &str, exported: &str, reads: &mut Vec<String>| {
        let target = resolve_import_path(source, file, language, ctx, cfg)?;
        exported_component_in(&target, exported, ctx, cfg, &through, reads)
    };
    let code = strip_comments_for_regex(
        &ctx.read_file(file).unwrap_or_default(),
        CommentLang::TypeScript,
    );
    if let Some(local) = own_export(&code, name) {
        return exported_local(file, name, &local, &code, ctx, &mut |source, exported| {
            forwarded(source, exported, reads)
        });
    }
    let re_exports = re_exports_of(file, language, ctx);
    for re in &re_exports {
        if let ReExport::Named {
            exported_name,
            original_name,
            source,
        } = re
        {
            if exported_name == name {
                return forwarded(source, original_name, reads);
            }
        }
    }
    if name == "default" {
        return None;
    }
    let mut found: Option<String> = None;
    for re in &re_exports {
        let ReExport::Wildcard { source } = re else {
            continue;
        };
        let id = forwarded(source, name, reads);
        if id.is_some() && found.is_some() && id != found {
            return None;
        }
        if found.is_none() {
            found = id;
        }
    }
    found
}
