use super::CfmlExtractor;
use ::extract_base::markup::contains_edge;
use ::shared_model::{EdgeKind, NodeKind};
use ::tree_sitter::Node;

// The fork's `extractComponent` (cfml-extractor.ts).

impl CfmlExtractor<'_> {
    /// `<cfcomponent extends="Base" implements="IFoo,IBar">…</cfcomponent>`: an exported class named by its `name`
    /// attribute or else the file, contained by `container_id`, with its supertype references. The grammar's
    /// implicit-end-tag scanner gives the component's body (cffunction and cfscript tags) as the open tag's following
    /// siblings, not its children, so they are walked up to the matching close tag at component scope. Returns the
    /// last node consumed (the close tag, or the last sibling when it is missing), where the program walk resumes.
    pub(super) fn extract_component<'t>(&mut self, open_tag: Node<'t>, container_id: &str) -> Node<'t> {
        let name = self.tag_attr(open_tag, "name").unwrap_or_else(|| self.component_name_from_path());
        let qualified_name = format!("{}::{name}", self.file_path);
        let mut class = self.tag_node(NodeKind::Class, &name, qualified_name, open_tag);
        class.end_line = class.start_line;
        class.is_exported = Some(true);
        let id = class.id.clone();
        let index = self.result.nodes.len();
        self.result.nodes.push(class);
        self.result.edges.push(contains_edge(container_id, &id));
        let extends = self.tag_attr(open_tag, "extends").filter(|e| !e.is_empty());
        if let Some(extends) = extends {
            let reference = self.file_ref(&id, extends, EdgeKind::Extends, open_tag);
            self.result.unresolved_references.push(reference);
        }
        let implements = self.tag_attr(open_tag, "implements");
        self.push_inheritance_refs(&id, implements, EdgeKind::Implements, open_tag);
        let parent_kind = open_tag.parent().map_or("", |p| p.kind());
        let mut last = open_tag;
        let mut sibling = open_tag.next_sibling();
        while let Some(node) = sibling {
            last = node;
            if node.kind() == "cf_component_close_tag" {
                break;
            }
            // Component scope: cffunctions are its methods, and pseudo-constructor code's calls (a component-level
            // `<cfset init()>`) are the component's.
            self.visit_tag(node, parent_kind, &id, Some(&name), true);
            sibling = node.next_sibling();
        }
        self.result.nodes[index].end_line = u32::try_from(last.end_position().row + 1).unwrap_or(u32::MAX);
        last
    }
}

// The fork's `extractInterfaceTag` (cfml-extractor.ts, #2091).

impl CfmlExtractor<'_> {
    /// `<cfinterface extends="IBase,IOther">…</cfinterface>`: a generic `cf_tag` (the grammar has no rule of its
    /// own for it), whose `<cffunction>` signatures are ordinary nested children. Named like a component, by its
    /// `name` attribute or else the file, so `<cfcomponent implements="ISearchable">` resolves to it; exported,
    /// contained by `container_id`, with one `extends` reference per comma-separated name. Its functions are its
    /// methods.
    pub(super) fn extract_interface_tag(&mut self, tag: Node, container_id: &str) {
        let start_tag = self.cf_start_tag(tag).unwrap_or(tag);
        let name = self.tag_attr(start_tag, "name").unwrap_or_else(|| self.component_name_from_path());
        let qualified_name = format!("{}::{name}", self.file_path);
        let mut interface = self.tag_node(NodeKind::Interface, &name, qualified_name, tag);
        interface.is_exported = Some(true);
        let id = interface.id.clone();
        self.result.nodes.push(interface);
        self.result.edges.push(contains_edge(container_id, &id));
        let extends = self.tag_attr(start_tag, "extends");
        self.push_inheritance_refs(&id, extends, EdgeKind::Extends, start_tag);
        self.delegate_nested_tags(tag, &id, Some(&name), true);
    }
}

// The fork's `pushInheritanceRefs` (cfml-extractor.ts).

impl CfmlExtractor<'_> {
    /// One `kind` reference from `from` per name in the comma-separated attribute value `list`, trimmed, empty
    /// names skipped, each at the start of `tag`.
    pub(super) fn push_inheritance_refs(&mut self, from: &str, list: Option<String>, kind: EdgeKind, tag: Node) {
        let Some(list) = list else {
            return;
        };
        for name in list.split(',').map(str::trim).filter(|n| !n.is_empty()) {
            let reference = self.file_ref(from, name.to_string(), kind, tag);
            self.result.unresolved_references.push(reference);
        }
    }
}
