//! `path_dependencies`: where a package's `path:` dependency of one name lives.

use shared_text::posix_normalize;

use crate::library_cx::LibraryCx;
use resolve_dart_directives::PubPackage;
use crate::yaml_path_dependencies::yaml_path_dependencies;

/// The project directories `package`'s pubspec_overrides.yaml and pubspec.yaml give as the `path:` of its dependency
/// `name`, each once (fork `pathDependencies`, `dart-libraries.ts:495-514`). An absolute path, a drive path and a
/// path out of the project count as none; the project root is the empty directory.
pub(crate) fn path_dependencies(package: &PubPackage, name: &str, cx: &mut LibraryCx<'_>) -> Vec<String> {
    let key = (package.root.clone(), name.to_owned());
    if let Some(known) = cx.memo.path_dependencies.get(&key) {
        return known.clone();
    }
    let mut dirs: Vec<String> = Vec::new();
    for file in ["pubspec_overrides.yaml", "pubspec.yaml"] {
        let pubspec = if package.root.is_empty() { file.to_owned() } else { format!("{}/{file}", package.root) };
        let text = if cx.ctx.file_exists(&pubspec) { cx.files.file(cx.ctx, &pubspec) } else { None };
        for written in text.map(|t| yaml_path_dependencies(&t.text, name)).unwrap_or_default() {
            let dep = written.replace('\\', "/");
            if dep.starts_with('/') || is_drive_path(&dep) {
                continue;
            }
            let base = if package.root.is_empty() { "." } else { &package.root };
            let normalized = posix_normalize(&format!("{base}/{dep}"));
            let dir = normalized.trim_end_matches('/');
            if dir == ".." || dir.starts_with("../") {
                continue;
            }
            let root = if dir == "." { "" } else { dir };
            if !dirs.iter().any(|d| d == root) {
                dirs.push(root.to_owned());
            }
        }
    }
    cx.memo.path_dependencies.insert(key, dirs.clone());
    dirs
}

/// The fork's `^[A-Za-z]:`: a Windows drive path.
fn is_drive_path(dep: &str) -> bool {
    let b = dep.as_bytes();
    b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':'
}
