use super::CfmlExtractor;
use ::extract_base::markup::bare_ref;
use ::extract_base::markup::markup_file_node;
use ::extract_base::markup::markup_node;
use ::shared_model::EdgeKind;
use ::shared_model::Node;
use ::shared_model::NodeKind;
use ::shared_model::UnresolvedReference;
use ::source_model::js::js_view;
use ::tree_sitter::Point;

// The node object literal the fork's tag walk writes for a component, interface, function or include tag.

impl CfmlExtractor<'_> {
    /// A `kind` node `name`, qualified `qualified_name`, spanning `syntax` (lines one-based, columns in UTF-16
    /// units) in the file's language. Its id is the allocator's for `kind`, `name` and the span's start, so two
    /// tags of one name on one line differ by column.
    pub(super) fn tag_node(
        &mut self,
        kind: NodeKind,
        name: &str,
        qualified_name: String,
        syntax: ::tree_sitter::Node,
    ) -> Node {
        let (start_line, start_column) = self.position(syntax.start_position(), syntax.start_byte());
        let (end_line, end_column) = self.position(syntax.end_position(), syntax.end_byte());
        let id = self.node_ids.generate(self.file_path, kind.as_str(), name, start_line, start_column);
        let mut node = markup_node(id, kind, name, qualified_name, self.file_path, self.language, self.now);
        node.start_line = start_line;
        node.end_line = end_line;
        node.start_column = start_column;
        node.end_column = end_column;
        node
    }
}

// The reference object literal the fork's tag walk writes for a supertype or an include.

impl CfmlExtractor<'_> {
    /// A `kind` reference from `from` to `name` at the start of `syntax`, carrying the file's path and language.
    pub(super) fn file_ref(
        &self,
        from: &str,
        name: String,
        kind: EdgeKind,
        syntax: ::tree_sitter::Node,
    ) -> UnresolvedReference {
        let (line, column) = self.position(syntax.start_position(), syntax.start_byte());
        let mut reference = bare_ref(from, name, kind, line, column);
        reference.file_path = Some(self.file_path.to_string());
        reference.language = Some(self.language);
        reference
    }
}

// Tag-walk positions as the fork reads them from web-tree-sitter.

impl CfmlExtractor<'_> {
    /// The one-based line and zero-based UTF-16 column of `point` at byte `byte` of the file.
    pub(super) fn position(&self, point: Point, byte: usize) -> (u32, u32) {
        let line = u32::try_from(point.row + 1).unwrap_or(u32::MAX);
        (line, ::kernel::textutil::col16(self.source, &self.line_starts, point.row, byte))
    }
}

// The fork's `createFileNode` (cfml-extractor.ts).

impl CfmlExtractor<'_> {
    /// Adds the tag-based file's own file node, spanning the whole source, and returns its id. A tag-based file
    /// needs it made here: the tag walk has no other source of one, unlike a bare-script file, which takes the
    /// walker's. Named after the path's last `/` or `\` segment (the whole path when that is empty).
    pub(super) fn create_file_node(&mut self) -> String {
        let units: Vec<u16> = self.source.encode_utf16().collect();
        let mut node = markup_file_node(self.file_path, &js_view(&units), self.language, self.now);
        node.name =
            self.file_path.rsplit(['/', '\\']).next().filter(|s| !s.is_empty()).unwrap_or(self.file_path).to_string();
        let id = node.id.clone();
        self.result.nodes.push(node);
        id
    }
}

// The fork's `componentNameFromPath` (cfml-extractor.ts).

impl CfmlExtractor<'_> {
    /// The file name (after the last `/` or `\`; the whole path when that is empty) without a `.cfc`, `.cfm` or
    /// `.cfs` extension in any case: a CFC's component name is implicit from its file name.
    pub(super) fn component_name_from_path(&self) -> String {
        let file_name = self.file_path.rsplit(['/', '\\']).next().filter(|s| !s.is_empty()).unwrap_or(self.file_path);
        let stem_len = file_name.len().saturating_sub(4);
        match file_name.get(stem_len..) {
            Some(ext) if [".cfc", ".cfm", ".cfs"].iter().any(|e| ext.eq_ignore_ascii_case(e)) => {
                file_name[..stem_len].to_string()
            }
            _ => file_name.to_string(),
        }
    }
}
