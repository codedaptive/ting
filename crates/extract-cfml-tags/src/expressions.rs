use super::CfmlExtractor;
use ::kernel::textutil::utf16_len;
use ::tree_sitter::Node;
use extract_cfml_blocks::TagExpression;

// The source synthesis of the fork's `extractTagExpressions` (cfml-extractor.ts).

impl CfmlExtractor<'_> {
    /// One cfscript source holding every recorded tag expression, sorted by start: copied out in order, each ended
    /// with a `;`, with the line breaks between them kept, so every line number is the file's. Sets each
    /// expression's `text_column`, its start column (UTF-16 units) in the result.
    pub(super) fn tag_expression_source(&mut self) -> String {
        self.tag_expressions.sort_by_key(|e| e.start_byte);
        let mut text = String::new();
        let (mut pos, mut column) = (0usize, 0u32);
        for expr in &mut self.tag_expressions {
            if pos > 0 {
                text.push(';');
                column += 1;
            }
            let breaks = self.source.get(pos..expr.start_byte).map_or(0, |gap| gap.matches('\n').count());
            if breaks > 0 {
                text.push_str(&"\n".repeat(breaks));
                column = 0;
            }
            expr.text_column = column;
            let written = &self.source[expr.start_byte..expr.end_byte];
            text.push_str(written);
            let width = |s: &str| u32::try_from(utf16_len(s)).unwrap_or(u32::MAX);
            column = match written.rfind('\n') {
                Some(at) => width(&written[at + 1..]),
                None => column + width(written),
            };
            pos = expr.end_byte;
        }
        text
    }
}

// The fork's `addTagExpression` (cfml-extractor.ts).

impl CfmlExtractor<'_> {
    /// Records the expression `node`, owned by `scope_id`, for `extract_tag_expressions`; an empty one is skipped.
    pub(super) fn add_tag_expression(&mut self, node: Node, scope_id: &str) {
        if node.end_byte() <= node.start_byte() {
            return;
        }
        let (line, column) = self.position(node.start_position(), node.start_byte());
        self.tag_expressions.push(TagExpression {
            start_byte: node.start_byte(),
            end_byte: node.end_byte(),
            row: line - 1,
            column,
            text_column: 0,
            scope_id: scope_id.to_string(),
        });
    }
}
