use crate::{python_module_under::python_module_under, resolve_python_module, PythonModuleIndex};
use index_data::units::ImportSite;

impl PythonModuleIndex {
    /// Resolve an indexed import, trying inserted roots in search order. A submodule wins over
    /// a package attribute. Relative imports always use the importing package.
    pub fn import_site(
        &self,
        file: &str,
        line: u32,
        module: &str,
        name: &str,
        roots: &[String],
    ) -> Option<ImportSite> {
        let resolve = |path: &str| {
            let inserted = roots
                .iter()
                .filter(|_| !path.starts_with('.'))
                .find_map(|dir| python_module_under(dir, &path.replace('.', "/"), self));
            inserted.or_else(|| resolve_python_module(path, file, self))
        };
        let target = if name.is_empty() || name == "*" {
            resolve(module)
        } else {
            let dot = if module.ends_with('.') { "" } else { "." };
            resolve(&format!("{module}{dot}{name}")).or_else(|| resolve(module))
        }?;
        let name = if name.is_empty() { module } else { name };
        Some(ImportSite {
            file: file.into(),
            line,
            target,
            name: name.into(),
        })
    }
}
