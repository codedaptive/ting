//! `packages_named`: the project's pub packages of one name.

use std::collections::HashMap;

use crate::library_cx::LibraryCx;
use crate::package_of_dir::package_of_dir;
use crate::parent_dir::parent_dir;
use resolve_dart_directives::PubPackage;

/// The project's packages named `name`: the packages that hold an indexed .dart file (fork `packagesNamed`,
/// `dart-libraries.ts:442-458`). Every package is found once, on first use.
pub(crate) fn packages_named(name: &str, cx: &mut LibraryCx<'_>) -> Vec<PubPackage> {
    if cx.memo.packages.is_none() {
        let mut by_name: HashMap<String, Vec<PubPackage>> = HashMap::new();
        for file in cx.ctx.get_all_files().iter().filter(|file| file.ends_with(".dart")) {
            let Some(package) = package_of_dir(parent_dir(file), cx) else {
                continue;
            };
            let same_name = by_name.entry(package.name.clone()).or_default();
            if !same_name.contains(&package) {
                same_name.push(package);
            }
        }
        cx.memo.packages = Some(by_name);
    }
    cx.memo.packages.as_ref().and_then(|by_name| by_name.get(name)).cloned().unwrap_or_default()
}
