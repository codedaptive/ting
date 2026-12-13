//! The routine headers of the Pascal source text, for a broken tree's regions (the fork's readPascalTextRoutines,
//! tree-sitter.ts:9965-10028).

use crate::{pascal_source_lines, read_pascal_text_declarations, strip_angle_groups, PASCAL_JS_SPACE, PASCAL_TEXT_HEADER};
use extract_base_context::{ExtractorContext, PascalTextRoutine};
use regex::Regex;
use std::collections::HashMap;
use std::sync::LazyLock;

type Locals = HashMap<String, Option<String>>;

/// `/^(?:end;|\s*(?:initialization|finalization)\b)/i`: where the unit's own code resumes.
static RESUME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"^(?:(?i-u:end);|{PASCAL_JS_SPACE}*(?i-u:initialization|finalization)(?:[^A-Za-z0-9_]|$))"
    ))
    .unwrap_or_else(|err| panic!("invalid Pascal resume regex: {err}"))
});

/// `/^(\s*)(var|const|type|label|resourcestring|threadvar|begin|asm)\b/i`: a section or body start; the fork's
/// `section[0]` ends where group 2 does.
static SECTION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"^({PASCAL_JS_SPACE}*)((?i-u:var|const|type|label|resourcestring|threadvar|begin|asm))(?:[^A-Za-z0-9_]|$)"
    ))
    .unwrap_or_else(|err| panic!("invalid Pascal section regex: {err}"))
});

/// `/^\s*(?:\([^)]*\))?\s*:\s*([A-Za-z_][\w.]*)/`: a function's result type after its parameters.
static RESULT: LazyLock<Regex> = LazyLock::new(|| {
    let s = PASCAL_JS_SPACE;
    Regex::new(&format!(r"^{s}*(?:\([^)]*\))?{s}*:{s}*([A-Za-z_][A-Za-z0-9_.]*)"))
        .unwrap_or_else(|err| panic!("invalid Pascal result regex: {err}"))
});

/// The outer routine's class and name, and the routines open in the text, outermost first: each header's indentation
/// (UTF-16 units) and the names it sees.
#[derive(Default)]
struct Open {
    outer: Option<(Option<String>, Option<String>)>,
    routines: Vec<(usize, Locals)>,
}

/// Each routine header of the text with its class, name and what it declares before its body (parameters,
/// `Result`'s type, `var` and `const` sections), and where the unit's own code resumes: after an `end;` that
/// starts its line, and at `initialization` and `finalization`. An indented header is a routine nested in the one
/// above, sharing its class and seeing its names; where that routine goes on (a section or body indented less than
/// the nested header) its names are back, its own section's with them.
pub(crate) fn read_pascal_text_routines(ctx: &mut ExtractorContext) -> Vec<PascalTextRoutine> {
    let lines = pascal_source_lines(ctx);
    let mut routines = Vec::new();
    let mut open = Open::default();
    for (i, text) in lines.iter().enumerate() {
        let line = u32::try_from(i + 1).unwrap_or(u32::MAX);
        if RESUME.is_match(text) {
            routines.push(PascalTextRoutine {
                line,
                ..PascalTextRoutine::default()
            });
            open = Open::default();
        } else if let Some(m) = PASCAL_TEXT_HEADER.captures(text) {
            let indent = m.get(1).map_or(0, |g| g.as_str().encode_utf16().count());
            let name = strip_angle_groups(m.get(2).map_or("", |g| g.as_str()));
            let rest = &text[m.get(0).map_or(0, |g| g.end())..];
            routines.push(header(lines, i, line, rest, indent, &name, &mut open));
        } else if let Some(resumed) = resumed_section(lines, i, line, text, &mut open) {
            routines.push(resumed);
        }
    }
    routines
}

/// A header's routine: its locals start from the routine it is nested in (an indented header under an outer one),
/// and take its declarations and `result`.
fn header(lines: &[String], i: usize, line: u32, rest: &str, indent: usize, name: &str, open: &mut Open) -> PascalTextRoutine {
    let nested = indent > 0 && open.outer.is_some();
    let mut parts: Vec<&str> = name.split('.').collect();
    let routine = parts.pop().unwrap_or("").to_lowercase();
    // A sibling's names, or a deeper routine's, are no longer seen.
    while nested && open.routines.len() > 1 && open.routines.last().is_some_and(|(at, _)| *at >= indent) {
        open.routines.pop();
    }
    let seen = open.routines.last().filter(|_| nested).map(|(_, locals)| locals.clone());
    let mut locals = seen.unwrap_or_default();
    let decl = read_pascal_text_declarations(lines, i, rest, &mut locals);
    let result = RESULT
        .captures(&decl)
        .and_then(|c| c.get(1))
        .map(|t| t.as_str().rsplit('.').next().unwrap_or(""));
    locals.insert("result".to_string(), result.map(str::to_string));
    if let Some((class_qn, outer)) = open.outer.clone().filter(|_| nested) {
        open.routines.push((indent, locals.clone()));
        return PascalTextRoutine {
            line,
            class_qn,
            routine: outer,
            locals,
        };
    }
    let class_qn = (!parts.is_empty()).then(|| parts.join("::"));
    open.outer = Some((class_qn.clone(), Some(routine.clone())));
    open.routines = vec![(indent, locals.clone())];
    PascalTextRoutine {
        line,
        class_qn,
        routine: Some(routine),
        locals,
    }
}

/// A section or body indented less than the innermost nested header: the routines it closes are gone, and the one
/// it resumes takes a `var` or `const` section's declarations.
fn resumed_section(lines: &[String], i: usize, line: u32, text: &str, open: &mut Open) -> Option<PascalTextRoutine> {
    if open.routines.len() <= 1 {
        return None;
    }
    let section = SECTION.captures(text)?;
    let indent = section.get(1).map_or(0, |g| g.as_str().encode_utf16().count());
    if open.routines.last().is_none_or(|(at, _)| indent >= *at) {
        return None;
    }
    while open.routines.len() > 1 && open.routines.last().is_some_and(|(at, _)| *at > indent) {
        open.routines.pop();
    }
    let keyword = section.get(2)?;
    let (_, resumed) = open.routines.last_mut()?;
    if ["var", "const"].iter().any(|k| keyword.as_str().eq_ignore_ascii_case(k)) {
        read_pascal_text_declarations(lines, i, &text[keyword.end()..], resumed);
    }
    let (class_qn, routine) = open.outer.clone()?;
    Some(PascalTextRoutine {
        line,
        class_qn,
        routine,
        locals: resumed.clone(),
    })
}
