//! `GoPackages::bare_type_dir`.

use std::collections::HashSet;
use std::sync::LazyLock;

use regex::Regex;
use ::resolve_base::context::ResolutionContext;

use crate::go_package_dir::go_package_dir;
use crate::go_package_types::go_package_types;
use crate::is_go_ident::is_go_ident_byte;
use crate::go_packages::GoPackages;

// `type Name` anywhere on a line, not as a member (`x.type`); a compile error yields no names.
static TYPE_DECLARATION: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"(?:^|[^A-Za-z0-9_.])type\s+([A-Za-z_][A-Za-z0-9_]*)"));

impl GoPackages {
    /// The directory of the package declaring a Go type written bare in `file` (`Controller`, `*Manager`), as Go
    /// reads the name: the file's own package when it dot-imports nothing or declares the name; else the first
    /// dot-imported project package that declares it; else, for an exported name, `None` when the file dot-imports a
    /// package from outside the project and its text declares no type of that name (only that package can give it);
    /// else the file's own package (fork `src/resolution/name-matcher.ts:26777-26791`, `goBareTypeDir`, whose `null`
    /// is `None`).
    pub fn bare_type_dir(&self, ctx: &dyn ResolutionContext, name: &str, file: &str) -> Option<String> {
        let own = go_package_dir(file);
        let dots = self.dot_imports(ctx, file);
        if (dots.dirs.is_empty() && !dots.outside) || !go_package_types(ctx, name, &own).is_empty() {
            return Some(own);
        }
        if let Some(dir) = dots.dirs.iter().find(|dir| !go_package_types(ctx, name, dir).is_empty()) {
            return Some(dir.clone());
        }
        if !dots.outside || !is_exported(name) {
            return Some(own);
        }
        let types = dots.types.get_or_init(|| self.lines(ctx, file).map_or_else(HashSet::new, |l| type_names(&l)));
        types.contains(name).then_some(own)
    }
}

/// Whether `name` is an exported Go identifier: an ASCII capital, then word characters.
fn is_exported(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_uppercase())
        && name.bytes().all(is_go_ident_byte)
}

/// The names `type` declares anywhere in `lines` outside `//` comments, a function's own types included (fork
/// `src/resolution/name-matcher.ts:26784-26789`).
fn type_names(lines: &[String]) -> HashSet<String> {
    let Ok(declaration) = TYPE_DECLARATION.as_ref() else {
        return HashSet::new();
    };
    lines
        .iter()
        .flat_map(|line| {
            let code = line.split_once("//").map_or(line.as_str(), |(code, _)| code);
            declaration.captures_iter(code).map(|c| c[1].to_string()).collect::<Vec<_>>()
        })
        .collect()
}
