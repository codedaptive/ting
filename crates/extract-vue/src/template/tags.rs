use std::collections::HashSet;
use std::ops::Range;

/// An open element of the template, with what it binds for its subtree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MarkupFrame {
    /// The element name as written.
    pub(crate) tag: String,
    /// The `v-for` aliases and slot props it binds; None when it binds none.
    pub(crate) locals: Option<HashSet<String>>,
    /// It carries `v-pre`: Vue does not compile its subtree.
    pub(crate) pre: bool,
}

/// An opening tag of the template.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct OpenTag {
    /// The element name as written.
    pub(crate) name: String,
    /// Its attributes, in order.
    pub(crate) attrs: Vec<TagAttr>,
    /// The offset just past the tag (past its `>` or `/>`), or the scanned range's end.
    pub(crate) close: usize,
    /// It ends `/>`.
    pub(crate) self_closing: bool,
}

/// One attribute of an opening tag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TagAttr {
    /// Its name as written: `:to`, `@click`, `v-for`, `#default`.
    pub(crate) name: String,
    /// Where its value lies in the component file (inside any quotes); None for an attribute without `=`.
    pub(crate) value: Option<Range<usize>>,
}

/// The HTML elements that never have children: no closing tag, no scope of their own.
pub(crate) const VOID_ELEMENTS: [&str; 14] =
    ["area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source", "track", "wbr"];
