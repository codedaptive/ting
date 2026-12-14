use extract_base_context::{ExtractorContext, ImportHookOutcome, ImportInfo, LanguageExtractor, LanguageHooks};
use extract_base_positions::WalkSource;
use shared_model::Language;
use std::{borrow::Cow, cell::Cell, rc::Rc};
use tree_sitter::Node;

pub struct Ts(pub Box<dyn LanguageHooks>);

impl LanguageExtractor for Ts {
    fn grammar(&self) -> tree_sitter::Language {
        kernel::langs::grammar_for("typescript").unwrap()
    }
    fn language(&self) -> Language {
        Language::Typescript
    }
    fn hooks(&self) -> &dyn LanguageHooks {
        self.0.as_ref()
    }
    fn import_types(&self) -> &'static [&'static str] {
        &["import_statement"]
    }
    fn function_types(&self) -> &'static [&'static str] {
        &["function_declaration"]
    }
    fn call_types(&self) -> &'static [&'static str] {
        &["call_expression"]
    }
}

pub struct ReExports {
    pub as_written: bool,
    pub changed: bool,
    pub verdicts: Rc<Cell<usize>>,
}

impl LanguageHooks for ReExports {
    fn pre_parse<'a>(&self, source: &'a str, _path: &str) -> Cow<'a, str> {
        if self.changed {
            Cow::Owned(source.replace("'./a'", "'./b'"))
        } else {
            Cow::Borrowed(source)
        }
    }
    fn re_export_as_written(&self, _source: &str) -> bool {
        self.verdicts.set(self.verdicts.get() + 1);
        self.as_written
    }
    fn extract_import(&self, node: Node, statement_source: &WalkSource<'_>, _ctx: &mut ExtractorContext) -> ImportHookOutcome {
        ImportHookOutcome::Handled(ImportInfo {
            module_name: statement_source.node_text(node.child_by_field_name("source").unwrap()).trim_matches('\'').into(),
            signature: statement_source.to_string(),
            handled_refs: true,
        })
    }
}
