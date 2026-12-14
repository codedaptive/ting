use super::CfmlExtractor;
use ::extract_base::tree_sitter::extract_tree_sitter;
use ::shared_model::{ExtractionResult, NodeKind};
use crate::cfscript::CfscriptExtractor;

// The fork's `extractBareScript` (cfml-extractor.ts).

impl CfmlExtractor<'_> {
    /// A modern bare-script `.cfc`/`.cfm` (`component { … }`): the whole file goes to the cfscript grammar, and its
    /// result, the walker's file node included, is the file's (`fold_bare_script`).
    pub(super) fn extract_bare_script(&mut self) {
        let result = extract_tree_sitter(self.file_path, self.source, &CfscriptExtractor);
        self.fold_bare_script(result);
    }
}

// The result half of the fork's `extractBareScript` (cfml-extractor.ts).

/// The name the walker gives a declaration with no name.
const ANONYMOUS: &str = "<anonymous>";

impl CfmlExtractor<'_> {
    /// Takes `result`, a bare-script file's cfscript extraction, stamping every node and reference with the file's
    /// language. cfscript's `component`/`interface` has no name (a CFC's component name is implicit from its file
    /// name), so the walker names it `<anonymous>`: it is renamed after the file and qualified `<path>::<name>`, and
    /// members scoped under it (`<anonymous>::save`) carry the rename (`UserService::save`), so type-validated method
    /// resolution can match them. Inner anonymous segments are left alone.
    pub(super) fn fold_bare_script(&mut self, result: ExtractionResult) {
        let component_name = self.component_name_from_path();
        for mut node in result.nodes {
            node.language = self.language;
            if node.name == ANONYMOUS && matches!(node.kind, NodeKind::Class | NodeKind::Interface) {
                node.name.clone_from(&component_name);
                node.qualified_name = format!("{}::{component_name}", self.file_path);
            } else if node.qualified_name == ANONYMOUS || node.qualified_name.starts_with("<anonymous>::") {
                node.qualified_name = format!("{component_name}{}", &node.qualified_name[ANONYMOUS.len()..]);
            }
            self.result.nodes.push(node);
        }
        self.result.edges.extend(result.edges);
        for mut reference in result.unresolved_references {
            reference.language = Some(self.language);
            self.result.unresolved_references.push(reference);
        }
        self.result.errors.extend(result.errors);
    }
}

// The fork's `isBareScriptCfml` (cfml-extractor.ts).

/// Whether CFML `source` is bare-script (`component { … }`, the modern style) rather than tag-based
/// (`<cfcomponent>`, `<cfif>`, HTML): the first real token, after a UTF-8 BOM (endemic in CFML's Windows-editor
/// history), whitespace, and `//` and `/* */` comments, is not `<`. An empty or whitespace-only source counts as
/// script; either way it yields no symbols, only the file node.
pub fn is_bare_script_cfml(source: &str) -> bool {
    let mut rest = source;
    loop {
        rest = rest.trim_start_matches([' ', '\t', '\n', '\r', '\u{feff}']);
        if let Some(comment) = rest.strip_prefix("//") {
            rest = comment.split_once('\n').map_or("", |(_, after)| after);
        } else if let Some(comment) = rest.strip_prefix("/*") {
            rest = comment.split_once("*/").map_or("", |(_, after)| after);
        } else {
            return !rest.starts_with('<');
        }
    }
}
