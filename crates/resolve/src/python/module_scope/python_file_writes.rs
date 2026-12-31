use std::sync::LazyLock;

use ::regex::Regex;
use ::resolve_base::cached_regex::cached_regex;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::python::is_python_word_char;
use ::resolve_base::python::module_scope::{
    python_assignment, python_main_block_lines, python_member_lines, python_statement_starts,
    PythonAssignmentParts,
};
use ::shared::{is_test_path, Node};

use super::{
    python_constructor_call, python_module_aliases, python_statement_text, ExternalWrites, PythonGlobalWrite,
};

static CONFTEST: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"(?:^|/)conftest\.py$").ok());
static DICT_WRITE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^\s*(?:\[|\.\s*update\s*\()").ok());

pub(crate) fn python_file_writes(file: &str, global: &Node, ctx: &dyn ResolutionContext) -> ExternalWrites {
    let mut out = ExternalWrites::default();
    let name = global.name.as_str();
    let test = is_test_path(file) || CONFTEST.as_ref().is_some_and(|re| re.is_match(file));
    let spellings = python_module_aliases(file, &global.file_path, ctx);
    if !test && spellings.aliases.is_empty() && spellings.ambiguous.is_empty() {
        return out;
    }
    let receivers = (!test).then(|| [&spellings.aliases[..], &spellings.ambiguous[..]].concat());
    let writes = written_statements(file, name, receivers.as_deref(), ctx);
    if test {
        if !writes.is_empty() {
            out.writers.insert(file.to_owned());
        }
        return out;
    }
    for assignment in &writes {
        match written_type(assignment.as_ref(), &spellings.aliases, name) {
            Some(Some(r#type)) => out.writes.push(PythonGlobalWrite { r#type, file: file.to_owned() }),
            Some(None) => {}
            None => {
                out.unknown = true;
                return out;
            }
        }
    }
    out
}

fn written_statements(
    file: &str,
    name: &str,
    receivers: Option<&[String]>,
    ctx: &dyn ResolutionContext,
) -> Vec<Option<PythonAssignmentParts>> {
    let lines = python_member_lines(file, ctx);
    let statements = python_statement_starts(file, ctx);
    let script = python_main_block_lines(file, ctx);
    (0..lines.len())
        .filter(|&i| statements.get(i).copied().unwrap_or(false) && !script.contains(&i))
        .map(|i| python_statement_text(&lines, &statements, i))
        .filter(|statement| statement.contains(name))
        .filter_map(|statement| {
            let assignment = python_assignment(&statement);
            let assigned = assignment
                .as_ref()
                .is_some_and(|a| a.targets.iter().any(|t| attribute_target(t.trim(), name, receivers)));
            (assigned || dynamic_write(&statement, name, receivers)).then_some(assignment)
        })
        .collect()
}

fn written_type(
    assignment: Option<&PythonAssignmentParts>,
    aliases: &[String],
    name: &str,
) -> Option<Option<String>> {
    let value = assignment
        .filter(|a| a.targets.len() == 1 && !a.augmented && exact_target(a.targets[0].trim(), aliases, name))
        .map_or("", |a| a.value.trim());
    if value == "None" {
        return Some(None);
    }
    python_constructor_call(value).map(Some)
}

fn exact_target(target: &str, aliases: &[String], name: &str) -> bool {
    aliases.iter().any(|alias| {
        target
            .strip_prefix(alias.as_str())
            .and_then(|rest| rest.strip_prefix('.'))
            .and_then(|rest| rest.strip_prefix(name))
            .is_some_and(|rest| {
                rest.is_empty() || rest.trim_start().strip_prefix(':').is_some_and(|t| !t.contains('='))
            })
    })
}

fn dynamic_write(statement: &str, name: &str, receivers: Option<&[String]>) -> bool {
    let receiver = receivers.map_or_else(
        || "[A-Za-z0-9_.]+".to_string(),
        |rs| format!("(?:{})", rs.iter().map(|r| ::regex::escape(r)).collect::<Vec<_>>().join("|")),
    );
    let call = format!(
        r#"(?-u:\b)(?:setattr|patch\.object)\s*\(\s*{receiver}\s*,\s*['"]{}['"]"#,
        ::regex::escape(name)
    );
    cached_regex(&call).is_some_and(|re| re.is_match(statement))
        || statement.match_indices(".__dict__").any(|(at, dict)| {
            receiver_ends_at(statement, at, receivers)
                && DICT_WRITE.as_ref().is_some_and(|re| re.is_match(&statement[at + dict.len()..]))
        })
}

fn attribute_target(target: &str, name: &str, receivers: Option<&[String]>) -> bool {
    let attribute = format!(".{name}");
    target.match_indices(attribute.as_str()).any(|(at, _)| {
        let rest = &target[at + attribute.len()..];
        receiver_ends_at(target, at, receivers)
            && name.chars().next_back().is_some_and(is_python_word_char)
                != rest.chars().next().is_some_and(is_python_word_char)
            && !matches!(rest.trim_start().chars().next(), Some('.' | '[' | '('))
    })
}

fn receiver_ends_at(text: &str, at: usize, receivers: Option<&[String]>) -> bool {
    let dotted = |c: char| is_python_word_char(c) || c == '.';
    let head = &text[..at];
    match receivers {
        None => head.chars().next_back().is_some_and(dotted),
        Some(receivers) => receivers.iter().any(|r| {
            head.strip_suffix(r.as_str()).is_some_and(|before| !before.chars().next_back().is_some_and(dotted))
        }),
    }
}
