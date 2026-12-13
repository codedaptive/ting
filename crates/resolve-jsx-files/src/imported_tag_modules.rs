//! `imported_tag_modules`: the files a JSX file's project-imported tags are read through (4fdda779
//! callback-synthesizer.ts:2108-2134).

use std::collections::BTreeSet;

use ::resolve_base::context::ResolutionContext;
use ::resolve_base::project_config::ProjectConfig;

use resolve_import_scope::import_mappings_of;
use resolve_react_components::exported_component;

use resolve_jsx_scopes::jsx_tags;
use crate::language_for_jsx_file::language_for_jsx_file;
use crate::project_import::project_import;

/// Each tag's module, the index or barrel that hands its component on, and the module that declares it — every
/// file `exported_component` reads for a tag `file` (whose text is `content`) imports from the project — without
/// `file` itself. A sync that edits one of them (an `index.ts` forwarding another module, a default export
/// rewired) redraws the tag. Specifiers resolve through `cfg`, the caller's project config. The fork
/// memoizes each module and export's reads across one run's files and keeps them in read order; this reads them per
/// call, as a sorted set.
pub fn imported_tag_modules(
    ctx: &dyn ResolutionContext,
    cfg: &ProjectConfig,
    file: &str,
    content: &str,
) -> BTreeSet<String> {
    let mappings = import_mappings_of(file, language_for_jsx_file(file), ctx);
    let names: BTreeSet<&str> = jsx_tags(content).into_iter().map(|(_, name)| name).collect();
    let mut out = BTreeSet::new();
    let mut read = BTreeSet::new();
    for name in names {
        let Some((module, exported)) = project_import(ctx, cfg, &mappings, name, file) else {
            continue;
        };
        if read.insert((module.clone(), exported.clone())) {
            exported_component(&module, &exported, ctx, cfg, &BTreeSet::new(), Some(&mut out));
        }
    }
    out.remove(file);
    out
}
