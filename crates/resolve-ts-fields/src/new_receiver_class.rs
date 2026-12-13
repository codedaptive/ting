//! `new_receiver_class`: the class a `new C().m` reference constructs.

use crate::js_leading_identifier::js_leading_identifier;
use crate::new_receiver_shape::new_receiver_shape;
use resolve_javascript::JS_BUILT_INS;
use resolve_base_model::context::ResolutionContext;
use resolve_base_resolver::JsImportResolver;
use resolve_base_model::types::UnresolvedRef;
use shared_model::NodeKind;

/// The class a `new C().m` reference constructs, as the name its declaration carries (fork `newReceiverClass`,
/// name-matcher.ts:31174-31190): `m.Logger` gives `Logger`; a written name with no `.` that the file imports by a
/// named import whose exported name is one identifier (`import { Logger as L }`) gives that exported name; a default
/// or namespace import keeps the written name. A JS built-in (`Map`, `Date`, ...) neither imported nor declared as a
/// class in the call's file gives `None`, so a project class sharing its name does not take every `new Map().get()`.
/// An empty last segment (`new a.().m`) gives `None`: the fork returns `""`, which its caller's `!cls` refuses
/// (:31200-31203). The file's imports come from `imports`, the run's import resolver, which reads them once per run.
pub(crate) fn new_receiver_class(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    imports: &JsImportResolver,
) -> Option<String> {
    let (written, _) = new_receiver_shape(&r.reference_name)?;
    let last = written.rsplit('.').next().unwrap_or(written);
    let dotted = written.contains('.');
    let imported = if dotted {
        None
    } else {
        imports
            .file_imports(ctx, &r.file_path, r.language)
            .iter()
            .find(|m| m.local_name == written)
            .cloned()
    };
    if let Some(m) = &imported {
        if !m.is_default && !m.is_namespace && js_leading_identifier(&m.exported_name) == Some(m.exported_name.as_str()) {
            return Some(m.exported_name.clone());
        }
    }
    if imported.is_none()
        && !dotted
        && JS_BUILT_INS.contains(&last)
        && !ctx
            .get_nodes_in_file(&r.file_path)
            .iter()
            .any(|n| n.kind == NodeKind::Class && n.name == last)
    {
        return None;
    }
    (!last.is_empty()).then(|| last.to_string())
}
