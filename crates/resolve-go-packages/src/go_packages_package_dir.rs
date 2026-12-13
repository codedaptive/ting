//! `GoPackages::package_dir`.

use resolve_base_model::context::ResolutionContext;

use crate::go_dir_of::go_dir_of;
use crate::find_go_module_for_import::find_go_module_for_import;
use crate::go_module_package_dir::go_module_package_dir;
use crate::go_packages::GoPackages;

impl GoPackages {
    /// The project directory (`.` for the root) of the package `import_path` names, imported from `from_file`: the
    /// module declaring the longest prefix of the path, among the project's modules and the importing file's own
    /// (which may sit in an ignored directory); `None` for the standard library and third-party packages (fork
    /// `src/resolution/index.ts:1241-1250`, `getGoPackageDir`).
    pub fn package_dir(&self, ctx: &dyn ResolutionContext, import_path: &str, from_file: &str) -> Option<String> {
        let own = self.nearest_module(ctx, &go_dir_of(from_file));
        let key = format!("{import_path}\0{}", own.as_ref().map_or("", |m| m.root_dir.as_str()));
        if let Some(hit) = self.package_dirs.borrow().get(&key) {
            return hit.clone();
        }
        let dir = find_go_module_for_import(import_path, &self.modules(ctx), own.as_deref())
            .map(|module| go_module_package_dir(import_path, &module));
        self.package_dirs.borrow_mut().insert(key, dir.clone());
        dir
    }
}
