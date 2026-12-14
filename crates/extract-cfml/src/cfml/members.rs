use super::CfmlExtractor;
use ::extract_base::markup::contains_edge;
use ::shared_model::{EdgeKind, NodeKind, Visibility};
use ::tree_sitter::Node;

// The fork's `extractFunctionTag` (cfml-extractor.ts).

impl CfmlExtractor<'_> {
    /// `<cffunction name="…" access="…" returntype="…">…</cffunction>`; a tag with no name (or an empty one)
    /// declares nothing. Inside a class (`parent_class_name` set) it is a method qualified `<Class>::<name>`, the
    /// generic extractor's shape, so type-validated method resolution can match it; otherwise a top-level function
    /// qualified by the file. `container_id` gets the `contains` edge, so a top-level function is still contained
    /// by the file. `access` gives the visibility: `private`, `package` (internal), any other written value public.
    /// The body, at any depth (inside `<cfif>`, `<cfloop>`, `<cftry>`), is the function's: its `<cfscript>` and
    /// `<cfquery>` bodies and tag expressions.
    pub(super) fn extract_function_tag(&mut self, tag: Node, container_id: &str, parent_class_name: Option<&str>) {
        let Some(name) = self.tag_attr(tag, "name").filter(|n| !n.is_empty()) else {
            return;
        };
        let (kind, qualified_name) = match parent_class_name {
            Some(class) => (NodeKind::Method, format!("{class}::{name}")),
            None => (NodeKind::Function, format!("{}::{name}", self.file_path)),
        };
        let mut function = self.tag_node(kind, &name, qualified_name, tag);
        function.visibility = match self.tag_attr(tag, "access").as_deref() {
            Some("private") => Some(Visibility::Private),
            Some("package") => Some(Visibility::Internal),
            Some("") | None => None,
            Some(_) => Some(Visibility::Public),
        };
        function.return_type = self.tag_attr(tag, "returntype");
        let id = function.id.clone();
        self.result.nodes.push(function);
        self.result.edges.push(contains_edge(container_id, &id));
        self.delegate_nested_tags(tag, &id, None, false);
    }
}

// The fork's `extractIncludeTag` (cfml-extractor.ts, #2651).

impl CfmlExtractor<'_> {
    /// `<cfinclude template="formlistshared.cfm">` includes the template as cfscript's `include "…";` does, so it
    /// is extracted the same way: an import node in the scope it sits in (the function, the component, or a
    /// template's file) and an `imports` reference from that scope, which the resolver links to the file. The node
    /// is qualified like the generic extractor's import nodes, under the scope's own name and without the file path
    /// (`baseform::formlistshared.cfm`; a method's whole qualified name; nothing at file scope). A template built at
    /// runtime (`template="#dir#/x.cfm"`) names no file the index can link, so it gives nothing.
    pub(super) fn extract_include_tag(&mut self, tag: Node, scope_id: &str) {
        let Some(Some(value)) = self.tag_attr_value_node(tag, "template", true) else {
            return;
        };
        let template = self.source[value.byte_range()].trim().to_string();
        if template.is_empty() {
            return;
        }
        let prefix = match self.result.nodes.iter().find(|n| n.id == scope_id) {
            None => String::new(),
            Some(scope) if scope.kind == NodeKind::File => String::new(),
            Some(scope) if scope.kind == NodeKind::Method => scope.qualified_name.clone(),
            Some(scope) => scope.name.clone(),
        };
        let qualified_name = match prefix.is_empty() {
            true => template.clone(),
            false => format!("{prefix}::{template}"),
        };
        let mut import = self.tag_node(NodeKind::Import, &template, qualified_name, tag);
        import.signature = Some(self.source[tag.byte_range()].trim().to_string());
        let id = import.id.clone();
        self.result.nodes.push(import);
        self.result.edges.push(contains_edge(scope_id, &id));
        let reference = self.file_ref(scope_id, template, EdgeKind::Imports, tag);
        self.result.unresolved_references.push(reference);
    }
}
