//! How the Python statement on one line binds a name.
use std::sync::LazyLock;
use ::regex::Regex;

use super::{names_python_word, python_assignment, python_import_bindings, PythonBinding};

// The fork's patterns (name-matcher.ts:660-685), JavaScript's ASCII `\w` and `\b` as `[A-Za-z0-9_]`, `(?-u:\b)`.
/// Fork `^\s*(global|nonlocal)\s+([\w\s,]+)$` (:660).
static DECLARED: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^\s*(global|nonlocal)\s+([A-Za-z0-9_\s,]+)$").ok());
static CASE: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^\s*case(?-u:\b)").ok());
static DEL: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^\s*del(?-u:\b)").ok());
static LOOP: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?-u:\b)for\s+([^:]+?)\s+in(?-u:\b)").ok());
static LAMBDA: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?-u:\b)lambda(?-u:\b)([^:]*):").ok());

/// Every way the statement starting at line `index` binds `name` (fork `pythonLineBindings`,
/// name-matcher.ts:638-687), a statement line read with its continuation lines joined by `\n`. An import gives
/// what `python_import_bindings` reads. Otherwise only a line spelling `name` as a word (`names_python_word`)
/// binds it: `global` gives `Global`, `nonlocal` `Other`; on a statement line a `case` pattern gives `Other`,
/// `name = value` or `name: T [= value]` `Assign`, any other target naming it (chained, augmented, compound)
/// `Other`, `del` `Other`. On any line the walrus, `as name`, a `for` target or a lambda parameter adds `Other`.
pub fn python_line_bindings(
    lines: &[String],
    index: usize,
    statements: &[bool],
    name: &str,
) -> Vec<PythonBinding> {
    let starts = |j: usize| statements.get(j).copied().unwrap_or(false);
    let Some(first) = lines.get(index) else {
        return Vec::new();
    };
    let statement = starts(index);
    let mut line = first.clone();
    if statement {
        for next in (index + 1..lines.len()).take_while(|&j| !starts(j)) {
            line.push('\n');
            line.push_str(&lines[next]);
        }
    }
    if statement && line.contains("import") {
        if let Some(found) = python_import_bindings(&line, name) {
            return found;
        }
    }
    if !line.contains(name) || !names_python_word(&line, name) {
        return Vec::new();
    }
    if let Some(declared) = declared_bindings(&line, name) {
        return declared;
    }
    let mut out = if statement {
        statement_bindings(&line, index, name)
    } else {
        Vec::new()
    };
    out.extend(opaque_bindings(&line, name));
    out
}

/// `global`/`nonlocal` statements: `Some` (empty when `name` is not listed) for one, `None` for any other line.
fn declared_bindings(line: &str, name: &str) -> Option<Vec<PythonBinding>> {
    let c = DECLARED.as_ref()?.captures(line)?;
    if !c.get(2)?.as_str().split(',').any(|s| s.trim() == name) {
        return Some(Vec::new());
    }
    Some(vec![if &c[1] == "global" {
        PythonBinding::Global
    } else {
        PythonBinding::Other
    }])
}

/// The bindings only a statement line can make: a `case` pattern, an assignment, a bare annotation, `del`.
fn statement_bindings(line: &str, index: usize, name: &str) -> Vec<PythonBinding> {
    if CASE.as_ref().is_some_and(|re| re.is_match(line)) {
        return vec![PythonBinding::Other];
    }
    let n = ::regex::escape(name);
    let Some(assignment) = python_assignment(line) else {
        let pattern = format!(r#"^\s*{n}\s*:\s*["']?([A-Za-z0-9_.]+)["']?\s*$"#);
        return match first_capture(&pattern, line) {
            Some(t) => vec![PythonBinding::Assign {
                r#type: Some(t),
                value: String::new(),
                line: index,
            }],
            None if DEL.as_ref().is_some_and(|re| re.is_match(line)) => vec![PythonBinding::Other],
            None => Vec::new(),
        };
    };
    let lone = assignment.targets.len() == 1 && !assignment.augmented;
    let target = if lone {
        assignment.targets[0].trim()
    } else {
        ""
    };
    let annotated = first_capture(
        &format!(r#"^{n}\s*:\s*["']?([A-Za-z0-9_.]+)["']?$"#),
        target,
    );
    if target == name || annotated.is_some() {
        return vec![PythonBinding::Assign {
            r#type: annotated,
            value: assignment.value.trim().to_string(),
            line: index,
        }];
    }
    if assignment
        .targets
        .iter()
        .any(|t| names_python_word(t, name))
    {
        return vec![PythonBinding::Other];
    }
    Vec::new()
}

/// One `Other` for the walrus or `as name` anywhere on the line, and one per `for` target and lambda parameter list
/// naming it.
fn opaque_bindings(line: &str, name: &str) -> Vec<PythonBinding> {
    let n = ::regex::escape(name);
    let walrus_or_as = resolve_base_cache::cached_regex::cached_regex(&format!(
        r"(?-u:\b){n}[ \t]*:=|(?-u:\b)as[ \t]+{n}(?-u:\b)"
    ))
    .is_some_and(|re| re.is_match(line));
    let listed = [&LOOP, &LAMBDA]
        .into_iter()
        .filter_map(|re| re.as_ref())
        .flat_map(|re| re.captures_iter(line))
        .filter(|c| {
            c.get(1)
                .is_some_and(|m| names_python_word(m.as_str(), name))
        })
        .count();
    vec![PythonBinding::Other; usize::from(walrus_or_as) + listed]
}

fn first_capture(pattern: &str, text: &str) -> Option<String> {
    Some(
        resolve_base_cache::cached_regex::cached_regex(pattern)?
            .captures(text)?
            .get(1)?
            .as_str()
            .to_string(),
    )
}
