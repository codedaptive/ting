//! What one Python import statement binds a name to.

use std::sync::LazyLock;

use ::regex::Regex;

use super::PythonReceiverBinding;

// The fork's patterns (name-matcher.ts:932-946), JavaScript's ASCII `\w` as `[A-Za-z0-9_]`.
/// Fork `^import\s+([\s\S]+)$`.
static PLAIN: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^import\s+((?s:.+))$").ok());
/// Fork `^([\w.]+)(?:\s+as\s+(\w+))?$`.
static PLAIN_PART: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^([A-Za-z0-9_.]+)(?:\s+as\s+([A-Za-z0-9_]+))?$").ok());
/// Fork `^from\s+(\.*[\w.]*)\s+import\s+([\s\S]+)$`.
static FROM: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^from\s+(\.*[A-Za-z0-9_.]*)\s+import\s+((?s:.+))$").ok());
/// Fork `^(\w+)(?:\s+as\s+(\w+))?$`.
static FROM_PART: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^([A-Za-z0-9_]+)(?:\s+as\s+([A-Za-z0-9_]+))?$").ok());

/// What the statement `statement` (strings blanked, trimmed) binds `name` to (fork `pythonImportBinds`,
/// name-matcher.ts:931-949): `None` when it is no import statement; `Some(None)` for an import that does not bind
/// `name`; else `import a.b as name` gives `Namespace { module: "a.b" }`, `import name` and `import name.sub` give
/// `Namespace { module: "name" }`, and `from a import b as name` gives `Import { source: "a", exported_name: "b" }`.
/// Parentheses around the imported names are ignored; the first part binding `name` answers.
pub fn python_import_binds(statement: &str, name: &str) -> Option<Option<PythonReceiverBinding>> {
    let parts = |list: &str| -> Vec<String> {
        list.replace(['(', ')'], " ")
            .split(',')
            .map(|p| p.trim().to_string())
            .collect()
    };
    if let Some(c) = PLAIN.as_ref()?.captures(statement) {
        let part_re = PLAIN_PART.as_ref()?;
        return Some(parts(&c[1]).iter().find_map(|part| {
            let m = part_re.captures(part)?;
            let module = m.get(1)?.as_str();
            match m.get(2).map(|a| a.as_str()) {
                Some(alias) if alias == name => Some(PythonReceiverBinding::Namespace {
                    module: module.to_string(),
                }),
                None if module.split('.').next() == Some(name) => Some(PythonReceiverBinding::Namespace {
                    module: name.to_string(),
                }),
                _ => None,
            }
        }));
    }
    let c = FROM.as_ref()?.captures(statement)?;
    let part_re = FROM_PART.as_ref()?;
    Some(parts(&c[2]).iter().find_map(|part| {
        let m = part_re.captures(part)?;
        let exported = m.get(1)?.as_str();
        (m.get(2).map_or(exported, |a| a.as_str()) == name).then(|| PythonReceiverBinding::Import {
            source: c[1].to_string(),
            exported_name: exported.to_string(),
        })
    }))
}
