//! `MacroWalk::translation_unit`.

use crate::cpp_macro_memo::CppMacroMemo;
use crate::macro_timeline::MacroTimeline;
use crate::macro_walk::MacroWalk;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::shared::Language;

/// Directive events one walk may evaluate (fork `WALK_EVENT_BUDGET`, cpp-macro-visibility.ts:54): guards the walk
/// cannot decide re-enter headers on every inclusion path, exponential in the include graph's depth, so a hard budget
/// bounds what the repeat-skip leaves.
const WALK_EVENT_BUDGET: i64 = 1_000_000;

impl<'a> MacroWalk<'a> {
    /// The `watched` macro's timeline over `root` read as a translation unit, its includes followed through `memo`.
    pub fn translation_unit(
        memo: &'a CppMacroMemo,
        ctx: &'a dyn ResolutionContext,
        imports: &'a JsImportResolver,
        root: &str,
        language: Language,
        watched: &'a str,
    ) -> MacroTimeline {
        let mut walk = MacroWalk {
            memo,
            ctx,
            imports,
            language,
            watched,
            definitions: Default::default(),
            scanning: Default::default(),
            macro_names: Default::default(),
            once: Default::default(),
            version: 0,
            cuts: Vec::new(),
            visits: Default::default(),
            budget: WALK_EVENT_BUDGET,
            cutoff: None,
            events: Vec::new(),
        };
        walk.scan(root, Some(true), None);
        MacroTimeline {
            events: walk.events,
            cutoff: walk.cutoff,
        }
    }
}
