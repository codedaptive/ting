//! `ts_imported_node`: the node a TS/JS file's import of a written name resolves to.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::driver::ImportStrategy;
use resolve_base_resolver::JsImportResolver;
use resolve_base_model::types::UnresolvedRef;
use shared_model::{EdgeKind, Node, ReferenceKind};

/// None when `from`'s file imports no binding named `written`'s first `.` segment (or cannot be read); else the node
/// `written`, the whole dotted text, resolves to through that file's imports as a `references` reference, None
/// inside when it resolves to nothing (fork `tsNamedClass` :30929-30931 and `tsNamedType` :30562,30573-30575, their
/// `getImportMappings` check then `resolveImport` with `r` moved to `from`'s file and language). The probe calls
/// `ImportStrategy::resolve_via_import` by its trait path: `JsImportResolver`'s inherent method of that name skips the
/// JVM path. The fork's `isMergedAmbientDeclaration` refusal of a type several `declare module` blocks merge is not
/// ported, as `ts_imported_type_file` says.
pub fn ts_imported_node(
    written: &str,
    from: &Node,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    imports: &JsImportResolver,
) -> Option<Option<Node>> {
    let binding = written.split('.').next()?;
    if !imports.file_imports(ctx, &from.file_path, from.language).iter().any(|m| m.local_name == binding) {
        return None;
    }
    let mut probe = r.clone();
    probe.file_path = from.file_path.clone();
    probe.language = from.language;
    probe.reference_name = written.to_string();
    probe.reference_kind = ReferenceKind::Edge(EdgeKind::References);
    Some(ImportStrategy::resolve_via_import(imports, &probe, ctx).and_then(|found| ctx.get_node_by_id(&found.target_node_id)))
}
