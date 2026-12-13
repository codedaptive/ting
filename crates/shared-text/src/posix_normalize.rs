//! `posix_normalize`: Node's `path.posix.normalize(p)`. Shared because resolve's Dart library paths normalize paths
//! this way and the CLI's `affected` file arguments will once server's explore set lands. Resolve's own copy is to be
//! replaced by this one.

/// Node's `path.posix.normalize` (fork `dart-libraries.ts:506`, `537`, `540`; `codegraph.ts:2106-2114`): repeated
/// `/` and `.` segments drop, `..` takes back the segment before it (kept when there is none, dropped at an
/// absolute root), a leading and a trailing `/` stay, and an empty result is `.` (`./` with a trailing `/`).
pub fn posix_normalize(path: &str) -> String {
    let absolute = path.starts_with('/');
    let trailing = path.ends_with('/');
    let mut kept: Vec<&str> = Vec::new();
    for segment in path.split('/') {
        match segment {
            "" | "." => {}
            ".." if kept.last().is_some_and(|last| *last != "..") => {
                kept.pop();
            }
            ".." if absolute => {}
            _ => kept.push(segment),
        }
    }
    let body = kept.join("/");
    match (body.is_empty(), absolute, trailing) {
        (true, true, _) => "/".to_owned(),
        (true, false, true) => "./".to_owned(),
        (true, false, false) => ".".to_owned(),
        (false, absolute, trailing) => {
            format!("{}{body}{}", if absolute { "/" } else { "" }, if trailing { "/" } else { "" })
        }
    }
}
