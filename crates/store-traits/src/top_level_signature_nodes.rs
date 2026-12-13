//! `TopLevelSignatureNodes`: the full nodes behind `TopLevelSignatureReads`, of one layer. A `pub trait` in a module
//! code outside the crate cannot name, so only the crate implements it, as `LayeredRowIds`.

use shared::Language;
use shared::Node;
use shared::NodeKind;
use store_kit::StoreError;

/// The nodes whose signatures `TopLevelSignatureReads::top_level_signatures_mentioning` answers, filtered and ordered
/// as it states, whole: a layer above drops the base rows its shadow hides (by node id) and re-sorts. `Store` answers
/// its own rows (`reads/top_level_signature_nodes`); `LayeredStore` answers its merged view
/// (`layered_top_level_signature_nodes`).
pub trait TopLevelSignatureNodes {
    /// The matching nodes in kind, file path, start line, id order; any of the three lists empty answers nothing.
    fn top_level_signature_nodes(
        &self,
        kinds: &[NodeKind],
        languages: &[Language],
        names: &[&str],
    ) -> Result<Vec<Node>, StoreError>;
}
