//! `reference_name_tail`: the key a failed reference is parked under (CodeGraph's `referenceNameTail`).

use super::module_tail::module_tail;
use super::path_stem::path_stem;

/// The last segment of a reference name: the part a new symbol's plain name could match. `util.greet` gives
/// `greet`, `mod::fn` gives `fn`, and an Erlang arity is dropped (`lists::map/2` gives `map`). It is written to
/// `unresolved_refs.name_tail` when a reference is marked failed, so a later sync can retry it.
///
/// `reference_kind` is the reference's kind as the database stores it (`imports`, `references`, `calls`, ...), or
/// `None` when it is not known. Three kinds of reference name a file and are parked under it instead:
/// - an import written as a path (`imports`) is parked under the stem of its path: `package:app/b.dart` gives `b`;
/// - a route's lazily loaded module (`references` or `calls`: `lazy-import:./pages/Team`,
///   `import:./home/home.component#HomeComponent`, either behind `layout:`) is parked under `module:` and the stem
///   of the module path;
/// - any other `references` written as a path to a file is parked under the file's name: `snippets/price.liquid`
///   gives `price.liquid`.
pub fn reference_name_tail(reference_name: &str, reference_kind: Option<&str>) -> String {
    if reference_kind == Some("imports") && reference_name.trim_end_matches('/').contains('/') {
        let stem = path_stem(reference_name);
        if !stem.is_empty() {
            return stem.to_string();
        }
    }
    // Vue Router's route names the component it renders as a call.
    if matches!(reference_kind, Some("references") | Some("calls")) {
        if let Some(path) = module_reference_path(reference_name) {
            let tail = module_tail(path);
            if !tail.is_empty() {
                return tail;
            }
        }
    }
    if reference_kind == Some("references") {
        let file_name = &reference_name[reference_name.rfind('/').map_or(0, |slash| slash + 1)..];
        if file_name != reference_name && is_file_name(file_name) {
            return file_name.to_string();
        }
    }
    // An Erlang reference carries a written arity (`f/1`, `mod::fn/2`); a new symbol's name has none.
    let without_arity = strip_arity(reference_name);
    let base = if without_arity.is_empty() { reference_name } else { without_arity };
    match base.rfind(['.', ':']) {
        Some(index) => base[index + 1..].to_string(),
        None => base.to_string(),
    }
}

/// The module path of a route's reference to the module it lazily loads, or `None`: React Router's
/// `lazy-import:<path>`, Vue Router's and Angular's `import:<path>#<export>` (the path may hold a `#` itself, so the
/// export follows the last one), each also behind `layout:`. This is the fork's
/// `/^(?:layout:)?(?:lazy-import:(.+)|import:(.+)#[^#]+)$/`, whose `.+` admits no JavaScript line terminator.
fn module_reference_path(reference_name: &str) -> Option<&str> {
    let rest = reference_name.strip_prefix("layout:").unwrap_or(reference_name);
    let path = if let Some(path) = rest.strip_prefix("lazy-import:") {
        path
    } else {
        let body = rest.strip_prefix("import:")?;
        let hash = body.rfind('#')?;
        if hash + 1 == body.len() {
            return None;
        }
        &body[..hash]
    };
    let one_line = !path.contains(['\n', '\r', '\u{2028}', '\u{2029}']);
    (!path.is_empty() && one_line).then_some(path)
}

/// Whether `name` is a file name with an extension: `price.liquid`, `icon.logo.liquid`, `about.tsx`, but not
/// `x.component#Name`. This is the fork's `/^[\w$@+~.-]+\.[A-Za-z][A-Za-z0-9]*$/`, whose `\w` is ASCII only. The
/// extension holds no dot, so it follows the last one.
fn is_file_name(name: &str) -> bool {
    let Some(dot) = name.rfind('.') else {
        return false;
    };
    let (stem, extension) = (&name[..dot], &name[dot + 1..]);
    let stem_ok = !stem.is_empty() && stem.chars().all(|c| c.is_ascii_alphanumeric() || "_$@+~.-".contains(c));
    let extension_ok = extension.starts_with(|c: char| c.is_ascii_alphabetic())
        && extension.chars().all(|c| c.is_ascii_alphanumeric());
    stem_ok && extension_ok
}

/// `name` without a written arity at its end: `/` and one to three ASCII digits (the fork's `/\/\d{1,3}$/`).
fn strip_arity(name: &str) -> &str {
    match name.rfind('/') {
        Some(slash)
            if (1..=3).contains(&(name.len() - slash - 1)) && name[slash + 1..].bytes().all(|b| b.is_ascii_digit()) =>
        {
            &name[..slash]
        }
        _ => name,
    }
}
