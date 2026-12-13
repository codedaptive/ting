//! `ts_imported_type_file`: the file declaring a type the call's TS/JS file imports under the name it writes.

use crate::js_leading_identifier::js_leading_identifier;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::driver::ImportStrategy;
use resolve_base_resolver::JsImportResolver;
use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::NodeKind;
use shared_model::ReferenceKind;

/// The leading dotted name of a written type (the fork's `/^[A-Za-z_$][\w$]*(?:\.[A-Za-z_$][\w$]*)*/`, its `\w`
/// ASCII-only): `Logger<string>` gives `Logger`, `pino.Logger[]` gives `pino.Logger`.
fn leading_name(written: &str) -> Option<&str> {
    let mut end = 0;
    for segment in written.split('.') {
        let Some(id) = js_leading_identifier(segment) else {
            break;
        };
        end += if end == 0 { id.len() } else { id.len() + 1 };
        if id.len() < segment.len() {
            break;
        }
    }
    (end > 0).then(|| &written[..end])
}

/// The file declaring the type `written` names when the call's file imports its first segment (fork
/// `tsImportedTypeFile`, name-matcher.ts:21300-21323): the dotted name resolved through the file's imports as a
/// `references` reference, so a namespace member (`m.Logger`) reaches the file that exports it. `None` when the file
/// imports no such binding, the import resolves to nothing or to a file node, or the declaration is in the call's
/// own file. The fork also refuses a type that several `declare module` blocks merge (`isMergedAmbientDeclaration`);
/// that check is not ported, so such a type pins the file its import resolves to. The probe goes through `imports`, the
/// run's import resolver, so its configuration and import caches serve every typed call of the run.
pub(crate) fn ts_imported_type_file(
    written: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    imports: &JsImportResolver,
) -> Option<String> {
    let name = leading_name(written.trim())?;
    let binding = name.split('.').next()?;
    // The fork's pre-check (:21313). The resolver answers a `references` probe only through a local binding, so this
    // decides nothing it would not; it spares running the resolver for every typed call.
    if !imports.file_imports(ctx, &r.file_path, r.language).iter().any(|m| m.local_name == binding) {
        return None;
    }
    let mut probe = r.clone();
    probe.reference_name = name.to_string();
    probe.reference_kind = ReferenceKind::Edge(EdgeKind::References);
    let imported = ImportStrategy::resolve_via_import(imports, &probe, ctx)?;
    let node = ctx.get_node_by_id(&imported.target_node_id)?;
    (node.kind != NodeKind::File && node.file_path != r.file_path).then_some(node.file_path)
}
