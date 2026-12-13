//! `CppMacroMemo::defined_at`.

use crate::cpp_macro_memo::CppMacroMemo;
use crate::macro_timeline::MacroTimeline;
use crate::macro_walk::MacroWalk;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::shared::Language;

impl CppMacroMemo {
    /// Whether `name` is certainly defined as a macro at `line` of `file`, read as a translation unit (fork
    /// `isCppMacroDefinedAt`, cpp-macro-visibility.ts:106-120): the last define or undef of `name` at or before `line`
    /// leaves it certainly defined. A `#define` under a flag no file sets does not, nor does anything at or past the
    /// walk's cutoff. The walk is remembered per language, file and name.
    pub fn defined_at(
        &self,
        name: &str,
        file: &str,
        line: u32,
        language: Language,
        ctx: &dyn ResolutionContext,
        imports: &JsImportResolver,
    ) -> bool {
        let holds = |timeline: &MacroTimeline| {
            timeline.cutoff.is_none_or(|cutoff| line < cutoff)
                && timeline
                    .events
                    .iter()
                    .filter(|(at, _)| *at <= line)
                    .last()
                    .is_some_and(|(_, defined)| *defined == Some(true))
        };
        let key = (language, file.to_owned(), name.to_owned());
        if let Some(timeline) = self.watched.borrow().get(&key) {
            return holds(timeline);
        }
        let timeline = MacroWalk::translation_unit(self, ctx, imports, file, language, name);
        let answer = holds(&timeline);
        self.watched.borrow_mut().insert(key, timeline);
        answer
    }
}
