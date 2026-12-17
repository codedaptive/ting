// codechi:test zit
// Fork 4fdda779 languages/typescript.ts:297-306 and extraction.test.ts:2896-2995: the module without quotes,
// the statement trimmed.
use super::extract_tsjs_import::extract_tsjs_import;
use super::parse_tsjs::{first_of_kind, parse};
use crate::tree_sitter::ImportHookOutcome;
use crate::tree_sitter::WalkSource;

fn import(grammar: &str, source: &str) -> Option<(String, String)> {
    let tree = parse(grammar, source);
    match extract_tsjs_import(first_of_kind(tree.root_node(), "import_statement"), &WalkSource::utf8(source)) {
        ImportHookOutcome::Handled(info) => Some((info.module_name, info.signature)),
        _ => None,
    }
}

#[test]
fn module_name_and_signature() {
    for (grammar, source, module, signature) in [
        ("typescript", "import type { FC } from 'react';", "react", "import type { FC } from 'react';"),
        ("tsx", "  import * as Icons from \"@phosphor-icons/react\";\n", "@phosphor-icons/react", "import * as Icons from \"@phosphor-icons/react\";"),
        ("javascript", "import './styles.css';", "./styles.css", "import './styles.css';"),
    ] {
        assert_eq!(import(grammar, source), Some((module.to_string(), signature.to_string())), "{source}");
    }
}

#[test]
fn empty_module_is_declined() {
    let source = "import x from '';";
    let tree = parse("typescript", source);
    let outcome = extract_tsjs_import(first_of_kind(tree.root_node(), "import_statement"), &WalkSource::utf8(source));
    assert!(matches!(outcome, ImportHookOutcome::Declined));
}
