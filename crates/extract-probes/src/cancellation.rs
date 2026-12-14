use extract_base_context::{ExtractorContext, LanguageExtractor, LanguageHooks};
use extract_base_context::ExtractCancel;
use shared_model::Language;
use std::{cell::Cell, rc::Rc};
use tree_sitter::Node;

pub struct CancelOnFirstVisit(pub Rc<Cell<usize>>);

impl LanguageExtractor for CancelOnFirstVisit {
    fn grammar(&self) -> tree_sitter::Language {
        kernel::langs::grammar_for("rust").unwrap()
    }
    fn language(&self) -> Language {
        Language::Rust
    }
    fn hooks(&self) -> &dyn LanguageHooks {
        self
    }
}

impl LanguageHooks for CancelOnFirstVisit {
    fn visit_node(&self, _node: Node, ctx: &mut ExtractorContext) -> bool {
        self.0.set(self.0.get() + 1);
        ctx.cancel.set();
        false
    }
}

pub struct CancelDuringValueFlush {
    pub cancel: ExtractCancel,
    pub after_root_visit: Cell<bool>,
    pub language_calls: Cell<usize>,
}

impl LanguageExtractor for CancelDuringValueFlush {
    fn grammar(&self) -> tree_sitter::Language {
        tree_sitter_nix::LANGUAGE.into()
    }

    fn language(&self) -> Language {
        if self.after_root_visit.get() {
            let calls = self.language_calls.get() + 1;
            self.language_calls.set(calls);
            // Nix has no function-ref spec: call 1 is the consumed-root scan,
            // call 2 is flush_fn_refs, and call 3 is flush_value_refs.
            if calls == 3 {
                self.cancel.set();
            }
        }
        Language::Nix
    }

    fn hooks(&self) -> &dyn LanguageHooks {
        self
    }
}

impl LanguageHooks for CancelDuringValueFlush {
    fn visit_node(&self, _node: Node, _ctx: &mut ExtractorContext) -> bool {
        self.after_root_visit.set(true);
        true
    }
}
