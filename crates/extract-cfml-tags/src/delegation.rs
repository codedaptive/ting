use super::CfmlExtractor;
use ::extract_base::tree_sitter::extract_tree_sitter;
use ::tree_sitter::Node;
use extract_cfml_query::CfqueryExtractor;
use extract_cfml_script::CfscriptExtractor;

// The fork's `delegateNestedTags` (cfml-extractor.ts).

impl CfmlExtractor<'_> {
    /// Visits `node`'s named children (see `visit_tag`): a `<cfscript>` or `<cfquery>` inside `<cfif>`, `<cfloop>` or
    /// `<cftry>` is a normal child, possibly several levels deep, unlike `<cfcomponent>`'s body. `parent_class` rides
    /// along so a `<cfscript>` at component scope makes its functions the component's methods.
    pub(super) fn delegate_nested_tags(
        &mut self,
        node: Node,
        container_id: &str,
        parent_class: Option<&str>,
        decl_scope: bool,
    ) {
        let mut cursor = node.walk();
        let children: Vec<Node> = node.named_children(&mut cursor).collect();
        for child in children {
            self.visit_tag(child, node.kind(), container_id, parent_class, decl_scope);
        }
    }
}

// The fork's `delegateQueryTag` (cfml-extractor.ts).

impl CfmlExtractor<'_> {
    /// Extracts a `<cfquery>…</cfquery>` SQL body with the cfquery grammar: its `#hash#` expressions
    /// (`#getCurrentUser().getId()#` in a WHERE clause) are real CFML calls, which the cfml grammar keeps as opaque
    /// SQL text. The grammar models no other symbol, so only its references are merged (`merge_query_refs`); the
    /// block's errors are the file's (`add_block_errors`). A tag without a body gives nothing.
    pub(super) fn delegate_query_tag(&mut self, query_tag: Node, parent_id: &str) {
        let mut cursor = query_tag.walk();
        let content = query_tag.named_children(&mut cursor).find(|c| c.kind() == "cf_query_content");
        let Some(content) = content else {
            return;
        };
        let start_row = u32::try_from(content.start_position().row).unwrap_or(u32::MAX);
        let mut result = extract_tree_sitter(self.file_path, &self.source[content.byte_range()], &CfqueryExtractor);
        let errors = std::mem::take(&mut result.errors);
        let mut target = extract_cfml_blocks::BlockTarget {
            file_path: self.file_path,
            language: self.language,
            result: &mut self.result,
        };
        let line = u32::try_from(query_tag.start_position().row + 1).unwrap_or(u32::MAX);
        target.merge_query_refs(result, start_row, parent_id);
        target.add_block_errors(errors, line, "cfquery", start_row);
    }
}

// The fork's `delegateScriptTag` (cfml-extractor.ts).

impl CfmlExtractor<'_> {
    /// Extracts a `<cfscript>…</cfscript>` body with the cfscript grammar and merges it into the file
    /// (`merge_script_result`), lines moved down to the body's; the block's errors are the file's
    /// (`add_block_errors`). A tag without a body gives nothing.
    pub(super) fn delegate_script_tag(&mut self, script_tag: Node, parent_id: &str, parent_class: Option<&str>) {
        let mut cursor = script_tag.walk();
        let content = script_tag.named_children(&mut cursor).find(|c| c.kind() == "cf_script_content");
        let Some(content) = content else {
            return;
        };
        let start_row = u32::try_from(content.start_position().row).unwrap_or(u32::MAX);
        let mut result = extract_tree_sitter(self.file_path, &self.source[content.byte_range()], &CfscriptExtractor);
        let errors = std::mem::take(&mut result.errors);
        let mut target = extract_cfml_blocks::BlockTarget {
            file_path: self.file_path,
            language: self.language,
            result: &mut self.result,
        };
        let line = u32::try_from(script_tag.start_position().row + 1).unwrap_or(u32::MAX);
        target.merge_script_result(result, start_row, parent_id, parent_class);
        target.add_block_errors(errors, line, "cfscript", start_row);
    }
}
