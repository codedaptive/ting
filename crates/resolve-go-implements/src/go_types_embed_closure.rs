//! `GoTypes::embed_closure`: a Go type and every type it embeds, at any depth (fork 4fdda779,
//! callback-synthesizer.ts:1202-1219, `embeds` and `embedClosure`).

use std::collections::HashSet;

use crate::go_types::GoTypes;

impl GoTypes<'_> {
    /// The types `id` embeds directly, in edge order.
    pub(crate) fn embeds(&self, id: &str) -> &[String] {
        self.embeds.get(id).map_or(&[], Vec::as_slice)
    }

    /// `id` first, then each type reached through embedding, once, in the order first reached by a depth-first walk
    /// that takes the last pending type next. Go lets a struct embed a pointer to itself, or to one embedding it back,
    /// so a type already reached is not walked again.
    pub(crate) fn embed_closure(&self, id: &str) -> Vec<String> {
        let mut reached = vec![id.to_string()];
        let mut seen = HashSet::from([id.to_string()]);
        let mut pending = vec![id.to_string()];
        while let Some(at) = pending.pop() {
            for target in self.embeds(&at) {
                if seen.insert(target.clone()) {
                    reached.push(target.clone());
                    pending.push(target.clone());
                }
            }
        }
        reached
    }
}
