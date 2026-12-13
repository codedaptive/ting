//! `find_go_module_for_import`: the project module an import path belongs to.

use crate::go_module::GoModule;

/// The module whose path equals `import_path` or is a `/`-bounded prefix of it, the longest such path winning as Go
/// does; between modules declaring the same path, `own` (the importing file's module, considered even when `modules`
/// does not list it). `None` for the standard library and third-party modules (fork
/// `src/resolution/go-module.ts:58-70`, `findGoModuleForImport`).
pub(crate) fn find_go_module_for_import(
    import_path: &str,
    modules: &[GoModule],
    own: Option<&GoModule>,
) -> Option<GoModule> {
    let extra = own.filter(|o| !modules.contains(o));
    let mut best: Option<&GoModule> = None;
    for module in modules.iter().chain(extra) {
        let inside = import_path == module.module_path
            || import_path
                .strip_prefix(module.module_path.as_str())
                .is_some_and(|rest| rest.starts_with('/'));
        if !inside {
            continue;
        }
        let better = match best {
            None => true,
            Some(b) => {
                module.module_path.len() > b.module_path.len()
                    || (module.module_path.len() == b.module_path.len() && own == Some(module))
            }
        };
        if better {
            best = Some(module);
        }
    }
    best.cloned()
}
