//! `read_compile_db_include_dirs`: the include directories a Clang compilation database names (fork
//! `readCompileDbIncludeDirs`, import-resolver.ts:1739-1786).

use std::path::Path;

use serde_json::Value;

use super::relative_to_root::relative_to_root;
use super::shlex_split::shlex_split;
use resolve_base_paths::node_is_absolute;

/// JavaScript's truthiness of a JSON value, which the fork's `||` and `if` tests read.
fn truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64() != Some(0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

/// An entry's compiler words: a truthy `arguments` (only an array has words: a string, number or object one gives no
/// flag), else a string `command` split as a shell would (any other `command` gives none, as the fork's split does).
fn entry_args(entry: &Value) -> Vec<Value> {
    match entry.get("arguments") {
        Some(arguments) if truthy(arguments) => arguments.as_array().cloned().unwrap_or_default(),
        _ => entry
            .get("command")
            .and_then(Value::as_str)
            .map(|command| shlex_split(command).into_iter().map(Value::String).collect())
            .unwrap_or_default(),
    }
}

/// The directories an entry's `-I<dir>`, `-I <dir>` and `-isystem <dir>` flags name, as written; an empty or falsy
/// directory is skipped. `None` where the fork throws: a word that is not a string, or a truthy non-string directory.
fn include_flags(args: &[Value]) -> Option<Vec<&str>> {
    let mut dirs = Vec::new();
    let mut words = args.iter();
    while let Some(arg) = words.next() {
        let arg = arg.as_str()?;
        if let Some(attached) = arg.strip_prefix("-I").filter(|a| !a.is_empty()) {
            dirs.push(attached);
            continue;
        }
        if arg != "-I" && arg != "-isystem" {
            continue;
        }
        match words.next() {
            Some(Value::String(dir)) if !dir.is_empty() => dirs.push(dir),
            Some(other) if truthy(other) => return None,
            _ => {}
        }
    }
    Some(dirs)
}

/// The include directories the compilation database `content` names, each project-relative to `project_root` (an
/// absolute path) and listed once, in the order first named. A relative flag directory is read from its entry's
/// `directory`, or the root when that is missing or falsy (`entry.directory || projectRoot`); a relative `directory`
/// is read from the root. A directory outside the root, a system one (`/usr/include`), one on another drive (whose
/// relative path is absolute) or the root itself is left out.
/// `None` wherever the fork's read throws and answers null: content that is not a JSON array, a `null` entry, a word
/// that is not a string, or a truthy `directory` or flag directory that is not a string where it is read.
pub fn read_compile_db_include_dirs(content: &str, project_root: &Path) -> Option<Vec<String>> {
    let parsed: Value = serde_json::from_str(content).ok()?;
    let mut dirs: Vec<String> = Vec::new();
    for entry in parsed.as_array()? {
        if entry.is_null() {
            return None;
        }
        let directory = entry.get("directory").filter(|d| truthy(d));
        for include in include_flags(&entry_args(entry))? {
            let absolute = match directory {
                _ if node_is_absolute(include, cfg!(windows)) => Path::new(include).to_path_buf(),
                None => project_root.join(include),
                Some(Value::String(d)) => project_root.join(d).join(include),
                Some(_) => return None,
            };
            let rel = relative_to_root(project_root, &absolute);
            if !rel.is_empty()
                && !rel.starts_with("..")
                && !node_is_absolute(&rel, cfg!(windows))
                && !dirs.contains(&rel)
            {
                dirs.push(rel);
            }
        }
    }
    Some(dirs)
}
