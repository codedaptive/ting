//! `match_cfml_include`: a CFML include names a template file, or nothing.

use resolve_visibility::gate_language_match;
use resolve_qualified::match_by_file_path;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::Language;
use shared_model::ReferenceKind;

/// A CFML or CFScript include (fork index.ts:1806-1819): `None` when the reference is not one; `Some(answer)` when it
/// is, the answer being the template file or nothing.
///
/// The include is matched as a path (`match_by_file_path`: the whole path, a path ending in the written one, or the
/// only file of that name), and only to a file: a path no file matches
/// stays unresolved rather than falling to the symbol strategies, which would bind another template's import of the
/// same path. A match on the including file itself is refused (Wheels' `views/wheels/wheels.cfm` including
/// `../../wheels/public/wheels.cfm`). The fork first resolves the written path from the including file's directory
/// or the web root (`resolveCfmlIncludePath`); that step is not ported yet, so a written path that no file path
/// ends with (one with `../`) and whose file name several templates share stays unresolved here.
pub fn match_cfml_include(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<Option<ResolvedRef>> {
    if !matches!(r.language, Language::Cfml | Language::Cfscript)
        || r.reference_kind != ReferenceKind::Edge(EdgeKind::Imports)
        || !is_cfml_template_path(&r.reference_name)
    {
        return None;
    }
    let included = match_by_file_path(r, ctx).filter(|found| {
        ctx.get_node_by_id(&found.target_node_id)
            .is_none_or(|target| target.file_path != r.file_path)
    });
    Some(gate_language_match(included, r, ctx))
}

/// Whether a CFML `imports` name is the path of a template an include names (`formlistshared.cfm`,
/// `../shared/helpers.cfm`), not a cfscript `import com.foo.Bar;` or `import "java:…";` (fork `isCfmlTemplatePath`,
/// index.ts:4845-4847).
fn is_cfml_template_path(name: &str) -> bool {
    !name.contains(':')
        && (name.contains('/')
            || name.contains('\\')
            || name.trim().rsplit_once('.').is_some_and(|(_, ext)| {
                ["cfm", "cfml", "cfc", "cfs"].iter().any(|t| ext.eq_ignore_ascii_case(t))
            }))
}
