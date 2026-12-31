use std::path::Path;

use super::unnamed_match::UnnamedMatch;
use crate::discover::relative_path;
use super::include_walk::IncludeWalk;

impl IncludeWalk<'_> {
    pub(super) fn visit(&mut self, abs: &Path, is_dir: bool, unnamed: Option<&UnnamedMatch>) {
        let Some(mut rel) = relative_path(self.root, abs) else {
            return;
        };
        if is_dir {
            rel.push('/');
        }
        if self.defaults.ignores(&rel) || self.excluded(&rel) {
            return;
        }
        if !is_dir && !self.included_source(&rel, unnamed) {
            return;
        }
        if let Some(item) = unnamed {
            if is_dir && !self.claim_folder(&rel, &item.key) {
                return;
            }
            if let Some(stats) = self.stats.as_deref_mut() {
                if self.unnamed_held.insert(item.key.clone()) {
                    stats.not_indexed_unnamed += 1;
                }
            }
        } else if is_dir {
            self.walk(abs);
        } else if self.seen.insert(rel.clone()) {
            self.out.push(rel);
        }
    }
}
