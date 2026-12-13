use extract_base_context::{ExtractorContext, ImportHookOutcome, ImportInfo, LanguageExtractor, LanguageHooks};
use extract_base_positions::WalkSource;
use extract_base_walker::extract_tree_sitter;
use shared::{ExtractionResult, Language, NodeKind, Severity};
use std::{borrow::Cow, cell::Cell, rc::Rc};
use tree_sitter::Node;

struct Ts(Box<dyn LanguageHooks>);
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

#[test]
fn reexports_consult_the_source_hook_once_and_never_count_as_declarations() {
    for (source, warning) in [("export * from './a';\n(((", true), ("import './a';\n(((", false)] {
        let result = extract_tree_sitter("src/test.ts", source, &Ts(Box::new(())));
        assert_eq!(result.nodes.iter().filter(|n| n.kind == NodeKind::Import).count(), 1);
        assert_eq!(result.errors.iter().any(|e| e.severity == Severity::Warning), warning);
    }

    let written = "export * from './a';
export * from './a';";
    for (as_written, changed) in [(true, false), (false, true), (true, true)] {
        let (calls, signature) = re_exports(written, as_written, changed);
        assert_eq!(calls, usize::from(changed));
        let expected = if changed && !as_written {
            written.replace("./a", "./b")
        } else {
            written.to_owned()
        };
        assert_eq!(signature, Some(expected));
    }
}

struct ReExports {
    as_written: bool,
    changed: bool,
    verdicts: Rc<Cell<usize>>,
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
    fn extract_import(&self, _node: Node, statement_source: &WalkSource<'_>, _ctx: &mut ExtractorContext) -> ImportHookOutcome {
        ImportHookOutcome::Handled(ImportInfo {
            module_name: "module".into(),
            signature: statement_source.to_string(),
            handled_refs: true,
        })
    }
}

/// The number of verdict calls, and the first import node's signature, for a TypeScript source.
fn re_exports(source: &str, as_written: bool, changed: bool) -> (usize, Option<String>) {
    let verdicts = Rc::new(Cell::new(0_usize));
    let native = Ts(Box::new(ReExports {
        as_written,
        changed,
        verdicts: Rc::clone(&verdicts),
    }));
    let result: ExtractionResult = extract_tree_sitter("src/test.ts", source, &native);
    let signature = result
        .nodes
        .iter()
        .find(|n| n.kind == NodeKind::Import)
        .and_then(|n| n.signature.clone());
    (verdicts.get(), signature)
}

#[path = "imports/hooks.rs"]
mod hooks;
