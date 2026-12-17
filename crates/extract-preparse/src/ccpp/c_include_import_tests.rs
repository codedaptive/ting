// codechi:test rit
//! Fork c-cpp.ts:613-628 and 3065-3080 at 4fdda779, extractImport.

use super::c_include_import::c_include_import;
use ::extract_base::tree_sitter::ImportHookOutcome;
use ::extract_base::tree_sitter::WalkSource;

#[test]
fn include_imports_handle_system_and_quoted_paths_and_decline_macros() {
    let source = "#include <stdio.h>\n#include \"myheader.h\"\n#include HEADER\n";
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&::kernel::langs::grammar_for("c").unwrap()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let root = tree.root_node();
    for (index, module, signature) in [(0, "stdio.h", "#include <stdio.h>"), (1, "myheader.h", "#include \"myheader.h\"")] {
        match c_include_import(root.named_child(index).unwrap(), &WalkSource::utf8(source)) {
            ImportHookOutcome::Handled(info) => {
                assert_eq!(info.module_name, module);
                assert_eq!(info.signature, signature);
                assert!(!info.handled_refs);
            }
            _ => panic!("expected import {module}"),
        }
    }
    assert!(matches!(c_include_import(root.named_child(2).unwrap(), &WalkSource::utf8(source)), ImportHookOutcome::Declined));
}
