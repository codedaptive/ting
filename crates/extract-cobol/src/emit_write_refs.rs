//! cobol.ts:272-296: `references` for the data items a statement writes.

use super::{cobol_ref, js_trimmed, js_view_of, named_children};
use ::extract_base::tree_sitter::ExtractorContext;
use ::regex::bytes::Regex;
use ::shared::EdgeKind;
use ::source_files::js::js_regex;
use std::sync::LazyLock;
use ::tree_sitter::Node;

/// Special registers and CICS/SQL communication areas: runtime plumbing with no declaration node, so a write to
/// one would only add a reference nothing resolves.
static SPECIAL_REGISTER: LazyLock<Option<Regex>> = LazyLock::new(|| {
    js_regex(
        r"(?i)^(RETURN-CODE|SQLCODE|SQLSTATE|TALLY|EIB[A-Z-]+|DFH[A-Z-]+|WHEN-COMPILED|LENGTH|ADDRESS)$",
        "",
    )
});

/// A `references` reference from `from` to the base data name of each child of `statement` in each of `fields`
/// (its first `WORD`, past subscripts and OF qualifiers), at that word; special registers skipped. Write sites are
/// what an impact query on a data item needs; reads are not tracked.
pub(crate) fn emit_write_refs(statement: Node, fields: &[&str], from: &str, ctx: &mut ExtractorContext) {
    let source = ctx.walk_source();
    for field in fields {
        let mut cursor = statement.walk();
        let targets: Vec<Node> = statement.children_by_field_name(field, &mut cursor).collect();
        for word in targets.into_iter().filter_map(base_word) {
            let name = js_trimmed(source.node_text(word));
            if name.is_empty() || is_special_register(name) {
                continue;
            }
            cobol_ref(ctx, from, name, EdgeKind::References, word);
        }
    }
}

/// `target` itself when it is a `WORD`, else the first `WORD` among its named descendants, depth first.
fn base_word(target: Node) -> Option<Node> {
    if target.kind() == "WORD" {
        return Some(target);
    }
    named_children(target).into_iter().find_map(base_word)
}

fn is_special_register(name: &str) -> bool {
    SPECIAL_REGISTER.as_ref().is_some_and(|re| re.is_match(&js_view_of(name)))
}
