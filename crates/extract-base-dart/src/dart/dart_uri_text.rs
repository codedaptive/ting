//! dartUriText, fork 4fdda779 languages/dart.ts:513-517.

use super::navigation::dart_child;
use ::tree_sitter::Node;
use extract_base_positions::WalkSource;

/// The URI a directive's `uri` node holds with every quote removed (`x.g.dart` for `'x.g.dart'`); empty when
/// there is no `uri` or it holds no `string_literal`.
pub(super) fn dart_uri_text(uri: Option<Node>, source: &WalkSource<'_>) -> String {
    uri.and_then(|uri| dart_child(uri, "string_literal"))
        .map(|literal| {
            source
                .node_text(literal)
                .chars()
                .filter(|c| !matches!(c, '\'' | '"'))
                .collect()
        })
        .unwrap_or_default()
}
