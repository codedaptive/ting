use extract_base::tree_sitter::extract_tree_sitter;
use shared_model::{ExtractionResult, NodeKind, Severity};
use std::{cell::Cell, rc::Rc};
use extract_probes::{Ts, ReExports};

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
