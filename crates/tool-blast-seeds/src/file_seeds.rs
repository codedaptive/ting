//! `FileSeeds`: the seeds one changed file holds.

use tool_support::queries_shared::BlastNode;

/// The symbols that own a changed file's code lines, in the order first found, and whether the file node is a
/// seed too (the fork's `{ symbols, file }`, blast.ts:194).
#[derive(Debug, Default)]
pub struct FileSeeds {
    pub symbols: Vec<BlastNode>,
    pub file: bool,
}

impl FileSeeds {
    /// Adds `node` as an owner. A node already present keeps its place and takes the new value, as the fork's
    /// `Map.set` on an existing id does (blast.ts:206, 256).
    pub(crate) fn add(&mut self, node: BlastNode) {
        match self.symbols.iter_mut().find(|n| n.id == node.id) {
            Some(slot) => *slot = node,
            None => self.symbols.push(node),
        }
    }
}
