// codechi:test zit
//! Recovery U2, import controls: an ImportInfo result controls the import node it creates (its signature) and whether the
//! common module reference is emitted (handled_refs). The module name is the reference the hook supplies.

use super::native_fixture::Native;
use super::observe::{all_refs, extract_checked};
use crate::tree_sitter::ExtractorContext;
use crate::tree_sitter::ImportHookOutcome;
use crate::tree_sitter::ImportInfo;
use crate::tree_sitter::LanguageHooks;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

struct ImportAs {
    module: &'static str,
    handled: bool,
}

impl LanguageHooks for ImportAs {
    fn extract_import(&self, node: Node, _statement_source: &WalkSource<'_>, _ctx: &mut ExtractorContext) -> ImportHookOutcome {
        match (node.kind() == "use_declaration").then(|| ImportInfo {
            module_name: self.module.to_string(),
            signature: "sig".to_string(),
            handled_refs: self.handled,
        }) {
            Some(info) => ImportHookOutcome::Handled(info),
            None => ImportHookOutcome::Declined,
        }
    }
}

fn import_native(module: &'static str, handled: bool) -> Native {
    let mut native = Native::new("rust", Language::Rust);
    native.imports = &["use_declaration"];
    native.hooks = Box::new(ImportAs { module, handled });
    native
}

// Expected: the hook's module name is the module reference the walk emits when the hook does not handle references.
#[test]
fn recovery_u2_import_module_name_is_the_module_reference() {
    let result = extract_checked("src/test.rs", "use std::fmt;", &import_native("mod.x", false));
    assert!(all_refs(&result, EdgeKind::Imports).contains(&"mod.x"));
}

// Expected: the hook's signature is stored on the import node it creates.
#[test]
fn recovery_u2_import_signature_is_stored_on_the_import_node() {
    let result = extract_checked("src/test.rs", "use std::fmt;", &import_native("mod.x", false));
    assert!(result
        .nodes
        .iter()
        .any(|n| n.kind == NodeKind::Import && n.signature.as_deref() == Some("sig")));
}

// Expected: handled_refs true suppresses the common module reference; handled_refs false keeps it.
#[test]
fn recovery_u2_import_handled_refs_suppresses_the_module_reference_only_when_true() {
    let handled = extract_checked("src/test.rs", "use std::fmt;", &import_native("mod.x", true));
    assert!(!all_refs(&handled, EdgeKind::Imports).contains(&"mod.x"));
    let unhandled = extract_checked("src/test.rs", "use std::fmt;", &import_native("mod.x", false));
    assert!(all_refs(&unhandled, EdgeKind::Imports).contains(&"mod.x"));
}
