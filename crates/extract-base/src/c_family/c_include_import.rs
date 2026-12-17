//! `#include <stdio.h>` imports `stdio.h`, `#include "myheader.h"` imports `myheader.h`; anything else is declined
//! (the C and C++ extractors' identical `extractImport`, c-cpp.ts at 4fdda779).

use shared_text::trim_js_whitespace as js_trimmed;
use extract_base_context::{ImportHookOutcome, ImportInfo};
use ::tree_sitter::Node;
use extract_base_positions::WalkSource;

/// Read a quoted or system include and decline computed paths.
pub fn c_include_import(node: Node, source: &WalkSource<'_>) -> ImportHookOutcome {
    let signature = js_trimmed(source.node_text(node)).to_string();
    let named: Vec<Node> = node.named_children(&mut node.walk()).collect();
    let module_name = if let Some(lib) = named.iter().find(|c| c.kind() == "system_lib_string") {
        let text = source.node_text(*lib);
        let text = text.strip_prefix('<').unwrap_or(text);
        text.strip_suffix('>').unwrap_or(text).to_string()
    } else {
        let content = named
            .iter()
            .find(|c| c.kind() == "string_literal")
            .and_then(|literal| {
                literal.named_children(&mut literal.walk()).find(|c| c.kind() == "string_content")
            });
        let Some(content) = content else {
            return ImportHookOutcome::Declined;
        };
        source.node_text(content).to_string()
    };
    ImportHookOutcome::Handled(ImportInfo { module_name, signature, handled_refs: false })
}
