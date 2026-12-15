//! Assign all files before binding imports, so targets later in path order have an owner.
use index_data::units::Units;
use refactor_units::{folder, python_unit};
use resolve_base_model::context::ResolutionContext;
use resolve_base_packages::load_workspace_packages;
use resolve_base_paths::dir_of;
use resolve_scope_data::RustCrateGraph;
use shared_model::{FileRecord, Language};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn assign(ctx: &dyn ResolutionContext, rust: &RustCrateGraph, files: &[FileRecord], out: &mut Units) {
    let packages = load_workspace_packages(ctx).unwrap_or_default();
    let mut names = BTreeMap::<&str, BTreeSet<&str>>::new();
    for (name, dir) in packages.by_name.iter().chain(packages.scoped_by_name.values().flatten()) {
        names.entry(dir).or_default().insert(name);
    }
    for file in files {
        let path = &file.path;
        let dir = super::workspace_unit::owner(rust, &packages, path);
        let unit = match (file.language, dir.as_deref()) {
            (Language::Python, None) => python_unit(path, out),
            (Language::Python | Language::Rust, Some(dir)) => {
                let unit = folder(dir);
                let aliases = out.names.entry(unit.clone()).or_default();
                if let Some(package) = names.get(dir) {
                    aliases.extend(package.iter().map(|name| name.to_string()));
                }
                unit
            }
            (language, dir) => {
                let key = dir.unwrap_or_else(|| dir_of(path));
                let lang = language.as_str();
                out.unsupported.entry(folder(key)).or_insert_with(|| lang.into());
                for name in names.get(key).into_iter().flatten() {
                    out.unsupported.entry((*name).to_owned()).or_insert_with(|| lang.into());
                }
                continue;
            }
        };
        out.folders.insert(path.clone(), unit);
    }
}
