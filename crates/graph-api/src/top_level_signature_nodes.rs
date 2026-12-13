use super::*;

/// Read the complete nodes behind matching top-level signatures.
pub trait TopLevelSignatureNodes {
    /// The matching nodes in kind, file path, start line, id order; any of the three lists empty answers nothing.
    fn top_level_signature_nodes(
        &self,
        kinds: &[NodeKind],
        languages: &[Language],
        names: &[&str],
    ) -> Result<Vec<Node>, GraphError>;
}
