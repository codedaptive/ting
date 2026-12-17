//! How one Python function itself binds a name.

use std::sync::LazyLock;

use ::regex::Regex;
use resolve_base_model::context::ResolutionContext;
use ::shared_model::Node;

use super::{python_import_binds, python_param_names, python_statement_binds, PythonReceiverBinding};
use resolve_base_python_text::python_statement_lines;
use resolve_base_python_scope::python_member_lines;

// The fork's patterns (name-matcher.ts:874, 921), JavaScript's ASCII `\w` and `\b` as `[A-Za-z0-9_]`, `(?-u:\b)`.
/// Fork `\bdef\s+\w+\s*(?:\[[^\]]*\]\s*)?\(`: the open of a `def`'s parameter list, type parameters skipped.
static DEF_OPEN: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?-u:\b)def\s+[A-Za-z0-9_]+\s*(?:\[[^\]]*\]\s*)?\(").ok());
/// Fork `^global\s+(.+)$`.
static GLOBAL: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^global\s+(.+)$").ok());

/// How the function `scope` itself binds `name` (fork `pythonScopeBinding`, name-matcher.ts:800-817); `None` when
/// it does not, and an enclosing scope decides. A `global name` statement gives `Module`; a parameter or a nested
/// `def` or `class` of that name gives `Local`; then its statements in order: one binding the name other than by an
/// import (`python_statement_binds`) gives `Local`, and the imports binding it give their binding, two that disagree
/// `Local` (which one is read depends on the path the function took).
pub fn python_scope_binding(
    scope: &Node,
    name: &str,
    ctx: &dyn ResolutionContext,
) -> Option<PythonReceiverBinding> {
    let text = scope_text(scope, ctx);
    if text.statements.iter().any(|st| declares_global(st, name)) {
        return Some(PythonReceiverBinding::Module);
    }
    if text.params.iter().chain(&text.nested).any(|p| p == name) {
        return Some(PythonReceiverBinding::Local);
    }
    let mut imported: Option<PythonReceiverBinding> = None;
    for st in &text.statements {
        match python_import_binds(st, name) {
            None if python_statement_binds(st, name) => return Some(PythonReceiverBinding::Local),
            Some(Some(binding)) => {
                if imported.as_ref().is_some_and(|prior| *prior != binding) {
                    return Some(PythonReceiverBinding::Local);
                }
                imported = Some(binding);
            }
            _ => {}
        }
    }
    imported
}

/// A function's own text, as `scope_text` reads it.
struct ScopeText {
    params: Vec<String>,
    statements: Vec<String>,
    nested: Vec<String>,
}

/// The parameter names of `scope`, the statements of its own body (continuation lines joined with a space, strings
/// blanked, split on `;`), and the names its nested `def`s and `class`es bind, whose bodies are not its own (fork
/// `pythonScopeText`, name-matcher.ts:824-878): `python_statement_lines` over the scope's lines, its first line its
/// own header, reading each line's `joined` text. The first statement is the scope's header, whose parameters are
/// read; it is never split into the body's statements, so a body on the header's own line (`def run(): ledger = []`)
/// gives no statement (the fork's `flush`, name-matcher.ts:836-840).
fn scope_text(scope: &Node, ctx: &dyn ResolutionContext) -> ScopeText {
    let lines = python_member_lines(&scope.file_path, ctx);
    let start = scope.start_line as usize;
    let last = (scope.end_line as usize).min(lines.len());
    let mut out = ScopeText { params: Vec::new(), statements: Vec::new(), nested: Vec::new() };
    let mut header: Option<String> = None;
    for entry in python_statement_lines(&lines, start..=last, Some(start)) {
        match entry.nested {
            Some(name) => out.nested.push(name),
            None if header.is_none() => header = Some(entry.joined),
            None => out
                .statements
                .extend(entry.joined.split(';').map(str::trim).filter(|s| !s.is_empty()).map(String::from)),
        }
    }
    let head = header.unwrap_or_default();
    if let Some(open) = DEF_OPEN.as_ref().and_then(|re| re.find(&head)) {
        out.params = python_param_names(&head[open.end()..closing_paren(&head, open.end() - 1)]);
    }
    out
}

/// The index of the bracket closing the one at `open`, or the text's end (fork `pythonClosingParen`,
/// name-matcher.ts:881-892).
fn closing_paren(text: &str, open: usize) -> usize {
    let mut depth = 0i32;
    for (i, c) in text.bytes().enumerate().skip(open) {
        match c {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => {
                depth -= 1;
                if depth == 0 {
                    return i;
                }
            }
            _ => {}
        }
    }
    text.len()
}

/// Whether `statement` is `global` naming `name` (fork `pythonDeclaresGlobal`, name-matcher.ts:920-923).
fn declares_global(statement: &str, name: &str) -> bool {
    GLOBAL
        .as_ref()
        .and_then(|re| re.captures(statement))
        .is_some_and(|c| c[1].split(',').any(|n| n.trim() == name))
}
