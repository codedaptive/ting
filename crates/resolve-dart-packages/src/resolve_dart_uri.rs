//! `resolve_dart_uri`: the project files a Dart directive's URI names.

use shared_text::posix_normalize;

use crate::library_cx::LibraryCx;
use crate::package_of_dir::package_of_dir;
use crate::packages_named::packages_named;
use crate::parent_dir::parent_dir;
use crate::path_dependencies::path_dependencies;
use resolve_dart_directives::PubPackage;

/// The project files a URI written in `from` names (fork `resolveDartUri`, `dart-libraries.ts:517-542`):
/// `package:<name>/<path>` is `<root>/lib/<path>` of the packages `choose_package` keeps; a relative URI is joined to
/// `from`'s directory. None for `dart:` and other schemes, a package outside the project, or a path out of it.
pub fn resolve_dart_uri(from: &str, uri: &str, cx: &mut LibraryCx<'_>) -> Vec<String> {
    if let Some(spec) = uri.strip_prefix("package:") {
        let Some((name, rest)) = spec.split_once('/') else {
            return Vec::new();
        };
        return choose_package(from, name, cx)
            .iter()
            .map(|p| {
                let root = if p.root.is_empty() { String::new() } else { format!("{}/", p.root) };
                posix_normalize(&format!("{root}lib/{rest}"))
            })
            .collect();
    }
    if has_scheme(uri) {
        return Vec::new();
    }
    let dir = parent_dir(from);
    let joined = posix_normalize(&format!("{}/{uri}", if dir.is_empty() { "." } else { dir }));
    if joined == ".." || joined.starts_with("../") || joined.starts_with('/') {
        return Vec::new();
    }
    vec![joined]
}

/// The packages `package:<name>/…` in `from` means, when the project repeats the name (fork
/// `dart-libraries.ts:523-536`): the importing file's own package, else the deepest one enclosing it, else the one
/// its own package depends on by `path:`, else all of them.
fn choose_package(from: &str, name: &str, cx: &mut LibraryCx<'_>) -> Vec<PubPackage> {
    let chosen = packages_named(name, cx);
    if chosen.len() <= 1 {
        return chosen;
    }
    let own = package_of_dir(parent_dir(from), cx);
    if let Some(own) = own.as_ref().filter(|own| own.name == name) {
        return vec![own.clone()];
    }
    let enclosing = chosen
        .iter()
        .filter(|p| p.root.is_empty() || from.strip_prefix(p.root.as_str()).is_some_and(|rest| rest.starts_with('/')))
        .reduce(|a, b| if b.root.len() > a.root.len() { b } else { a });
    if let Some(enclosing) = enclosing {
        return vec![enclosing.clone()];
    }
    let Some(own) = own else {
        return chosen;
    };
    // Example apps that each keep a same-named package (bloc's two authentication_repository) name theirs as a path
    // dependency.
    let dirs = path_dependencies(&own, name, cx);
    let declared: Vec<PubPackage> = chosen.iter().filter(|p| dirs.contains(&p.root)).cloned().collect();
    if declared.len() == 1 { declared } else { chosen }
}

/// The fork's `^[A-Za-z][\w+.-]*:`: a URI with a scheme.
fn has_scheme(uri: &str) -> bool {
    let len = uri.bytes().take_while(|c| c.is_ascii_alphanumeric() || b"_+.-".contains(c)).count();
    uri.starts_with(|c: char| c.is_ascii_alphabetic()) && uri.as_bytes().get(len) == Some(&b':')
}
