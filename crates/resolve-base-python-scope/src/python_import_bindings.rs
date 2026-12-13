//! How a Python import statement binds a name.

use std::sync::LazyLock;

use ::regex::Regex;

use super::PythonBinding;

/// Fork `^\s*(?:from\s+([\w.]+)\s+)?import\s+([\s\S]*)$` (name-matcher.ts:643), `\w` ASCII as in JavaScript.
static IMPORT: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^\s*(?:from\s+([A-Za-z0-9_.]+)\s+)?import\s+((?s:.*))$").ok());
/// Fork `^([\w.]+)(?:\s+as\s+(\w+))?$` (name-matcher.ts:650).
static IMPORT_PART: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^([A-Za-z0-9_.]+)(?:\s+as\s+([A-Za-z0-9_]+))?$").ok());

/// The bindings of `name` made by the import statement `line` (its continuation lines joined), or `None` when
/// `line` is no import statement (fork `pythonLineBindings`' import branch, name-matcher.ts:642-656). One `Import`
/// per imported part whose local name is `name`: `from a import b as name` → `a:b`, `from a import name` →
/// `a:name`, `import a.b as name` → `a.b:*`, `import a.b` (binding `a`) → `a:*`. `from a import *` gives `Other`,
/// as it can bind any name. Parentheses and `\` around the names are ignored.
pub fn python_import_bindings(line: &str, name: &str) -> Option<Vec<PythonBinding>> {
    let c = IMPORT.as_ref()?.captures(line)?;
    let from = c.get(1).map(|m| m.as_str());
    let names = c.get(2).map_or("", |m| m.as_str());
    if from.is_some() && names.trim() == "*" {
        return Some(vec![PythonBinding::Other]);
    }
    if !names.contains(name) {
        return Some(Vec::new());
    }
    let parts = names.replace(['(', ')', '\\'], " ");
    Some(
        parts
            .split(',')
            .filter_map(|part| import_key(part.trim(), from, name))
            .map(|key| PythonBinding::Import { key })
            .collect(),
    )
}

/// The key of one imported part when its local name is `name`.
fn import_key(part: &str, from: Option<&str>, name: &str) -> Option<String> {
    let c = IMPORT_PART.as_ref()?.captures(part)?;
    let module = c.get(1)?.as_str();
    let alias = c.get(2).map(|m| m.as_str());
    let local = alias.unwrap_or_else(|| {
        if from.is_some() {
            module
        } else {
            module.split('.').next().unwrap_or(module)
        }
    });
    if local != name {
        return None;
    }
    Some(match (from, alias) {
        (Some(source), _) => format!("{source}:{module}"),
        (None, Some(_)) => format!("{module}:*"),
        (None, None) => format!("{local}:*"),
    })
}
