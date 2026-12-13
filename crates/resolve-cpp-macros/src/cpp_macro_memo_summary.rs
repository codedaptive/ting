//! `CppMacroMemo::summary`.

use std::rc::Rc;
use std::sync::LazyLock;

use regex::Regex;

use crate::cpp_macro_memo::CppMacroMemo;
use crate::directive_lines::directive_lines;
use resolve_cpp_syntax::JS_SPACE_CLASS;
use crate::macro_directive_calls_itself::macro_directive_calls_itself;
use crate::macro_directive_event::MacroDirectiveEvent;
use crate::macro_directive_guards_itself::macro_directive_guards_itself;
use resolve_base_model::context::ResolutionContext;

/// The fork's directive patterns (cpp-macro-visibility.ts:139, :145, :152, :154) with JavaScript's `\s`, ASCII `\w`
/// and `\b`, and `.` matching no line terminator.
static BRANCH: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(&format!(
        r"^{JS_SPACE_CLASS}*#{JS_SPACE_CLASS}*(ifdef|ifndef|if|elif|else|endif)(?-u:\b)([^\n\r\x{{2028}}\x{{2029}}]*)$"
    ))
    .ok()
});
static DEFINITION: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(&format!(r"^{JS_SPACE_CLASS}*#{JS_SPACE_CLASS}*(define|undef){JS_SPACE_CLASS}+([A-Za-z0-9_]+)(\(?)")).ok());
static INCLUDE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(&format!(r#"^{JS_SPACE_CLASS}*#{JS_SPACE_CLASS}*include{JS_SPACE_CLASS}*([<"])([^>"]+)[>"]"#)).ok());
static ONCE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(&format!(r"^{JS_SPACE_CLASS}*#{JS_SPACE_CLASS}*pragma{JS_SPACE_CLASS}+once(?-u:\b)")).ok());

impl CppMacroMemo {
    /// `file`'s directives in line order, read once per memo (fork `summarize`, cpp-macro-visibility.ts:131-158). Only
    /// syntax is kept, never conditional truth, since an including file can change the flags. A file that cannot be
    /// read has none.
    pub(crate) fn summary(&self, file: &str, ctx: &dyn ResolutionContext) -> Rc<Vec<MacroDirectiveEvent>> {
        if let Some(hit) = self.summaries.borrow().get(file) {
            return Rc::clone(hit);
        }
        let lines = directive_lines(&ctx.read_file(file).unwrap_or_default());
        let events = Rc::new((0..lines.len()).filter_map(|i| event(&lines, i)).collect::<Vec<_>>());
        self.summaries.borrow_mut().insert(file.to_owned(), Rc::clone(&events));
        events
    }
}

/// The directive on `lines[i]`, if it is one the walk reads.
fn event(lines: &[String], i: usize) -> Option<MacroDirectiveEvent> {
    let text = &lines[i];
    let line = u32::try_from(i + 1).unwrap_or(u32::MAX);
    let found = |re: &'static LazyLock<Option<Regex>>| re.as_ref().and_then(|re| re.captures(text));
    if let Some(branch) = found(&BRANCH) {
        return Some(MacroDirectiveEvent::Branch {
            guard: macro_directive_guards_itself(lines, i, &branch[1], &branch[2]),
            op: branch[1].to_owned(),
            expression: branch[2].to_owned(),
            line,
        });
    }
    if let Some(directive) = found(&DEFINITION) {
        let function_like = &directive[3] == "(";
        return Some(MacroDirectiveEvent::Definition {
            defining: &directive[1] == "define",
            name: directive[2].to_owned(),
            line,
            function_like,
            value: text[directive[0].len()..].to_owned(),
            wraps_itself: function_like && macro_directive_calls_itself(lines, i, &directive[2]),
        });
    }
    if let Some(include) = found(&INCLUDE) {
        return Some(MacroDirectiveEvent::Include {
            quoted: &include[1] == "\"",
            spec: include[2].to_owned(),
            line,
        });
    }
    found(&ONCE).map(|_| MacroDirectiveEvent::Once { line })
}
