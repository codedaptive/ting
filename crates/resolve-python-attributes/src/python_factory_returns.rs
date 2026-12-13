//! What the `return`s of a Python factory's body agree it produces.

use std::collections::BTreeSet;
use std::sync::LazyLock;

use ::regex::Regex;
use resolve_base_model::context::ResolutionContext;
use resolve_base_python::text::{python_blank_string_contents, python_line_at};
use shared_model::{Node, NodeKind};

use resolve_python_text::{python_bound_in_def, python_joined_value};
use resolve_python_methods::{PythonTypeAnswer, python_agree};
use crate::python_evidence_class::python_evidence_class;
use crate::python_value_callees::python_value_callees;
use crate::python_value_evidence::python_value_evidence;
use crate::python_evidence::PythonEvidence;

// The fork's patterns (name-matcher.ts:28654-28667), JavaScript's ASCII `\b` as `(?-u:\b)`.
static DECORATOR: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^\s*@").ok());
static CLASSMETHOD: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"@classmethod(?-u:\b)").ok());
static YIELD: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^yield(?-u:\b)|[=(\s]yield(?-u:\b)").ok());
static RETURN: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"(?:^|[:;]\s*)return(?-u:\b)\s*").ok());

/// One line of a factory's body as the return scan reads it.
enum ReturnLine {
    /// No `return` on it.
    Plain,
    /// A `yield`: the factory is a generator.
    Yield,
    /// A bare `return` or `return None`, ending on the given line.
    Nothing(usize),
    /// A `return` of the given expression, ending on the given line.
    Value(String, usize),
}

/// What every `return` in the body of factory `f` (read from `lines`) agrees it produces (fork
/// name-matcher.ts:28648-28681). Lines of scopes nested in it are skipped; strings are blanked before keywords are
/// read. A `yield` makes it a generator (`Unknown`). A `return` may follow a compound header or another statement
/// on its line; its value is joined over continuation lines; `return` and `return None` are skipped. Each value
/// must give evidence (`python_value_evidence`) through no callee `f` rebinds first (`python_bound_in_def`), else
/// `Unknown`; the class each comes to (`python_evidence_class` one level deeper than `depth`, `cls(...)` being
/// `receiver` in a classmethod) must agree (`python_agree`).
pub(crate) fn python_factory_returns(
    f: &Node,
    lines: &[String],
    receiver: Option<&Node>,
    ctx: &dyn ResolutionContext,
    read: &mut BTreeSet<String>,
    depth: usize,
) -> PythonTypeAnswer {
    let (start, end) = (f.start_line as usize, f.end_line as usize);
    let nested = nested_scopes(f, ctx);
    let cls_is = receiver.filter(|_| is_classmethod(lines, start));
    let mut answers = Vec::new();
    let mut ln = start + 1;
    while ln <= end {
        let at = ln;
        ln += 1;
        if nested.iter().any(|&(s, e)| (s..=e).contains(&at)) {
            continue;
        }
        match return_line(lines, at, end) {
            ReturnLine::Plain => {}
            ReturnLine::Yield => return PythonTypeAnswer::Unknown,
            ReturnLine::Nothing(last) => ln = last + 1,
            ReturnLine::Value(expr, last) => {
                ln = last + 1;
                let Some(ev) = return_evidence(&expr, lines, start, at) else {
                    return PythonTypeAnswer::Unknown;
                };
                answers.push(python_evidence_class(&ev, &f.file_path, ctx, read, depth + 1, cls_is));
            }
        }
    }
    python_agree(&answers)
}

/// The line spans of the functions, methods and classes nested in `f` (fork name-matcher.ts:28649-28652).
fn nested_scopes(f: &Node, ctx: &dyn ResolutionContext) -> Vec<(usize, usize)> {
    ctx.get_nodes_in_file(&f.file_path)
        .into_iter()
        .filter(|n| n.id != f.id && n.start_line > f.start_line && n.end_line <= f.end_line)
        .filter(|n| matches!(n.kind, NodeKind::Function | NodeKind::Method | NodeKind::Class))
        .map(|n| (n.start_line as usize, n.end_line as usize))
        .collect()
}

/// Whether the decorator lines right above line `start` name `@classmethod` (fork name-matcher.ts:28653-28655).
fn is_classmethod(lines: &[String], start: usize) -> bool {
    let is = |re: &LazyLock<Option<Regex>>, t: &str| re.as_ref().is_some_and(|re| re.is_match(t));
    let decorated: String =
        (1..start).rev().map(|ln| python_line_at(lines, ln)).take_while(|l| is(&DECORATOR, l)).collect();
    is(&CLASSMETHOD, &decorated)
}

/// How the scan reads line `at` (fork name-matcher.ts:28659-28673): keywords with string contents blanked, a
/// `return`'s value joined over its continuation lines up to line `end`.
fn return_line(lines: &[String], at: usize, end: usize) -> ReturnLine {
    let text = python_line_at(lines, at).trim();
    let code = python_blank_string_contents(text);
    if YIELD.as_ref().is_some_and(|re| re.is_match(&code)) {
        return ReturnLine::Yield;
    }
    let Some(ret) = RETURN.as_ref().and_then(|re| re.find(&code)) else {
        return ReturnLine::Plain;
    };
    let after: String = text.chars().skip(code[..ret.end()].chars().count()).collect();
    let (joined, last) = python_joined_value(lines, at, &after, end);
    match joined.trim() {
        "" | "None" => ReturnLine::Nothing(last),
        expr => ReturnLine::Value(expr.to_string(), last),
    }
}

/// The evidence of the returned `expr` on line `at`, or `None` when it gives none or reads a callee the factory
/// starting on line `start` rebinds first (`cls` excepted) (fork name-matcher.ts:28676-28678).
fn return_evidence(expr: &str, lines: &[String], start: usize, at: usize) -> Option<PythonEvidence> {
    let ev = python_value_evidence(expr, None)?;
    let rebinds = |c: &String| c != "cls" && python_bound_in_def(lines, start, at, c.split('.').next().unwrap_or(c), true);
    (!python_value_callees(expr).iter().any(rebinds)).then_some(ev)
}
