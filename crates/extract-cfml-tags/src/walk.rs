use super::CfmlExtractor;
use ::tree_sitter::Node;

// The generic `cf_tag` case of the fork's `visitTag` (cfml-extractor.ts).

impl CfmlExtractor<'_> {
    /// A `<cfinterface>` at declaration scope outside any component is extracted whole and returns true. A
    /// `<cfloop condition="hasNext()">` records its condition, the one common tag attribute whose plain-text value
    /// is a CFML expression rather than a literal, and returns false, as every other tag does, so its children are
    /// walked.
    pub(super) fn visit_cf_tag(
        &mut self,
        tag: Node,
        container_id: &str,
        parent_class: Option<&str>,
        decl_scope: bool,
    ) -> bool {
        let name = self.cf_tag_name(tag);
        if name.as_deref() == Some("interface") && decl_scope && parent_class.is_none() {
            self.extract_interface_tag(tag, container_id);
            return true;
        }
        if name.as_deref() == Some("loop") {
            let start = self.cf_start_tag(tag).unwrap_or(tag);
            if let Some(Some(condition)) = self.tag_attr_value_node(start, "condition", false) {
                self.add_tag_expression(condition, container_id);
            }
        }
        false
    }
}

// The fork's `visitTag` (cfml-extractor.ts).

/// Tags whose own children include an expression: `<cfset …>`, `<cfif …>`, `<cfelseif …>`, `<cfreturn …>`, and
/// `#…#`.
const TAG_EXPRESSION_PARENTS: [&str; 5] = ["cf_set_tag", "cf_if_tag", "cf_elseif_tag", "cf_return_tag", "hash_expression"];

/// The expression types (shared with the cfscript grammar) that can contain a call. A positive list, so a tag's
/// markup (body content, its `var` keyword, an ERROR) is never taken for an expression; a bare identifier or literal
/// calls nothing and is skipped.
const TAG_EXPRESSION_TYPES: [&str; 19] = [
    "call_expression",
    "member_expression",
    "subscript_expression",
    "new_expression",
    "assignment_expression",
    "augmented_assignment_expression",
    "binary_expression",
    "unary_expression",
    "update_expression",
    "ternary_expression",
    "elvis_expression",
    "parenthesized_expression",
    "sequence_expression",
    "string",
    "array",
    "object",
    "ordered_struct",
    "function_expression",
    "arrow_function",
];

impl CfmlExtractor<'_> {
    /// Visits one node of tag markup whose parent is of kind `parent_kind`. `container_id` is the scope the node
    /// sits in (the function whose body it is, else the component, else the file) and owns its calls. `decl_scope`
    /// is true outside function bodies, where a `<cffunction>` declares a function of that scope; `parent_class` is
    /// set at component or interface scope, where those functions are methods.
    /// - `<cfscript>` and `<cfquery>` bodies go to their own grammars (only the query tag's attributes are walked on).
    /// - A `<cffunction>` is extracted when reached at declaration scope, at any depth: `<cfprocessingdirective>` or
    ///   `<cfsilent>` around a scope's functions keeps them the scope's. Never through an ERROR node, which at file
    ///   scope is typically a `<cfcomponent>` the parser lost, whose methods must not become top-level functions.
    ///   Inside a function body CFML rejects a `<cffunction>`, so it is skipped.
    /// - `<cfinclude>` is an include wherever it is written; its attributes are walked on for `#hash#` expressions.
    /// - An expression in tag position (the value of `<cfset>`, the condition of `<cfif>`/`<cfelseif>`, the operand of
    ///   `<cfreturn>`, a `#hash#` anywhere in markup) is recorded for `extract_tag_expressions`; the grammar parses
    ///   these with cfscript's expression rules, so the parent's kind tells the expression from the tag around it.
    pub(super) fn visit_tag(
        &mut self,
        node: Node,
        parent_kind: &str,
        container_id: &str,
        parent_class: Option<&str>,
        decl_scope: bool,
    ) {
        match node.kind() {
            "cf_script_tag" => return self.delegate_script_tag(node, container_id, parent_class),
            "cf_query_tag" => self.delegate_query_tag(node, container_id),
            "cf_function_tag" if decl_scope => return self.extract_function_tag(node, container_id, parent_class),
            "cf_function_tag" => return,
            "cf_selfclose_tag" => {
                if self.self_close_tag_name(node).as_deref() == Some("include") {
                    self.extract_include_tag(node, container_id);
                }
            }
            "cf_tag" => {
                if self.visit_cf_tag(node, container_id, parent_class, decl_scope) {
                    return;
                }
            }
            kind if TAG_EXPRESSION_PARENTS.contains(&parent_kind) && TAG_EXPRESSION_TYPES.contains(&kind) => {
                return self.add_tag_expression(node, container_id);
            }
            _ => {}
        }
        self.delegate_nested_tags(node, container_id, parent_class, decl_scope && node.kind() != "ERROR");
    }
}

// The fork's `walkProgram` (cfml-extractor.ts).

impl CfmlExtractor<'_> {
    /// Walks `root`'s children with one forward cursor, not an index loop: `extract_component` consumes a run of
    /// following siblings as the component body, so the walk resumes after what it consumed rather than visiting
    /// those cffunction and cfscript siblings again as top-level symbols. Outside a component is template scope: a
    /// cffunction there (rare, but legal in a `.cfm`) is a top-level function contained by the file, and template
    /// code's calls are the file's.
    pub(super) fn walk_program(&mut self, root: Node, file_id: &str) {
        let mut child = root.named_child(0);
        while let Some(node) = child {
            if node.kind() == "cf_component_open_tag" {
                child = self.extract_component(node, file_id).next_sibling();
                continue;
            }
            self.visit_tag(node, root.kind(), file_id, None, true);
            child = node.next_sibling();
        }
    }
}
