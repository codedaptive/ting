//! Whether a Python module path names a project file.

use resolve_base_model::context::ResolutionContext;

/// Whether some indexed file is the module `a.b`: `a/b.py` or `a/b/__init__.py`, at the root or under any directory
/// (fork `isPythonProjectModule`, name-matcher.ts:4918-4941, its branch for a context without `resolveModuleFile`,
/// :4933-4937, without its memo). Tessera's context resolves no module files, so the importer `_from_file`, which
/// the fork's resolver branch reads, is not read. A file that merely ends in the path (a vendored
/// `x/requests/__init__.py`) counts too.
pub(crate) fn is_python_project_module(module: &str, _from_file: &str, ctx: &dyn ResolutionContext) -> bool {
    let rel = module.replace('.', "/");
    let wanted = [format!("{rel}.py"), format!("{rel}/__init__.py")];
    ctx.get_all_files().iter().any(|f| {
        wanted
            .iter()
            .any(|w| f == w || f.strip_suffix(w.as_str()).is_some_and(|dir| dir.ends_with('/')))
    })
}
