//! `FileTags::destructured_at_top` (4fdda779 callback-synthesizer.ts:2724-2738).

use crate::file_tags::FileTags;
use resolve_jsx_scopes::patterns_bind;
use resolve_jsx_scopes::top_level_patterns;

impl FileTags<'_> {
    /// Whether the file destructures `name` at its top (`top_level_patterns`), once per name. Read only off code: a
    /// file `jsx_code` can't read binds nothing here.
    pub(crate) fn destructured_at_top(&self, name: &str) -> bool {
        if let Some(&binds) = self.top_binds.borrow().get(name) {
            return binds;
        }
        let binds = self.code.is_some_and(|code| {
            let patterns = self.top_patterns.get_or_init(|| top_level_patterns(code));
            !patterns.is_empty() && patterns_bind(code, patterns, name)
        });
        self.top_binds.borrow_mut().insert(name.to_string(), binds);
        binds
    }
}
