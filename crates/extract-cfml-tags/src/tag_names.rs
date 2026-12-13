use super::CfmlExtractor;
use ::extract_base::tree_sitter::named_children;
use ::tree_sitter::Node;

// The fork's `cfStartTag` (cfml-extractor.ts).

impl CfmlExtractor<'_> {
    /// A generic `cf_tag`'s start tag (`cf_start_tag` or `cf_start_tag_with_selfclose`), where its name and
    /// attributes live.
    pub(super) fn cf_start_tag<'t>(&self, tag: Node<'t>) -> Option<Node<'t>> {
        tag.named_children(&mut tag.walk()).find(|c| matches!(c.kind(), "cf_start_tag" | "cf_start_tag_with_selfclose"))
    }
}

// The fork's `cfTagName` (cfml-extractor.ts).

impl CfmlExtractor<'_> {
    /// A generic `cf_tag`'s name from its start tag, lowercased, without the `cf` prefix (`<cfLoop>` is `loop`).
    pub(super) fn cf_tag_name(&self, tag: Node) -> Option<String> {
        let start = self.cf_start_tag(tag)?;
        let mut cursor = start.walk();
        let name = start.named_children(&mut cursor).find(|c| c.kind() == "cf_tag_name")?;
        Some(self.source[name.byte_range()].to_lowercase())
    }
}

// The fork's `selfCloseTagName` (cfml-extractor.ts).

/// How far into the tag the fork looks for its name (`source.slice(start, start + 64)`).
const NAME_WINDOW: usize = 64;

impl CfmlExtractor<'_> {
    /// A void tag's name, lowercased, without the `cf` prefix (`<cfInclude …>` is `include`): the grammar keeps no
    /// node for it, so it is the text after `<cf` (any case) matching `[A-Za-z_]\w*`, within the tag's first 64
    /// characters.
    pub(super) fn self_close_tag_name(&self, tag: Node) -> Option<String> {
        let window: String = self.source[tag.start_byte()..].chars().take(NAME_WINDOW).collect();
        let rest = window.get(3..).filter(|_| window.get(..3).is_some_and(|p| p.eq_ignore_ascii_case("<cf")))?;
        let name: String = rest.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
        name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_').then(|| name.to_lowercase())
    }
}

// The fork's `tagAttr` (cfml-extractor.ts).

impl CfmlExtractor<'_> {
    /// The text of attribute `name` on `tag`: `None` when the tag has no such attribute, an empty string when its
    /// value is not plain text (see `tag_attr_value_node`).
    pub(super) fn tag_attr(&self, tag: Node, name: &str) -> Option<String> {
        let value = self.tag_attr_value_node(tag, name, false)?;
        Some(value.map_or_else(String::new, |v| self.source[v.byte_range()].to_string()))
    }
}

// The fork's `tagAttrValueNode` (cfml-extractor.ts).

impl CfmlExtractor<'_> {
    /// The `attribute_value` of attribute `name` (any case) among `tag`'s direct `cf_attribute` children and those
    /// in its `cf_tag_attributes`: `None` when the tag has no such attribute, `Some(None)` when its value is not plain
    /// text (empty, or a `#hash#` expression). With `whole_value`, also `Some(None)` when only part of the value is
    /// plain text (`template="#dir#/x.cfm"`). The first attribute of the name decides.
    pub(super) fn tag_attr_value_node<'t>(&self, tag: Node<'t>, name: &str, whole_value: bool) -> Option<Option<Node<'t>>> {
        let mut cursor = tag.walk();
        let attrs: Vec<Node<'t>> = tag
            .named_children(&mut cursor)
            .flat_map(|child| match child.kind() {
                "cf_attribute" => vec![child],
                "cf_tag_attributes" => named_children(child).into_iter().filter(|a| a.kind() == "cf_attribute").collect(),
                _ => Vec::new(),
            })
            .collect();
        let attr = attrs.into_iter().find(|attr| {
            named_children(*attr)
                .into_iter()
                .find(|c| c.kind() == "cf_attribute_name")
                .is_some_and(|n| self.source[n.byte_range()].to_lowercase() == name.to_lowercase())
        })?;
        // Values come quoted (`name="init"`) or bare (`name=init`, legal and common in older CFML).
        let wrapper = named_children(attr)
            .into_iter()
            .find(|c| matches!(c.kind(), "quoted_cf_attribute_value" | "cf_attribute_value"));
        if whole_value && wrapper.is_none_or(|w| w.named_child_count() != 1) {
            return Some(None);
        }
        Some(wrapper.and_then(|w| named_children(w).into_iter().find(|c| c.kind() == "attribute_value")))
    }
}
