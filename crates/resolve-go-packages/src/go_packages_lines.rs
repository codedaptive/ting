//! `GoPackages::lines`.

use std::rc::Rc;

use resolve_base_model::context::ResolutionContext;

use crate::go_packages::GoPackages;

impl GoPackages {
    /// `file`'s lines split at `\n` or `\r\n`, a final empty line kept; `None` for a file that cannot be read (fork
    /// `src/resolution/name-matcher.ts:26751`, `readFile(...).split(/\r?\n/)`).
    pub fn lines(&self, ctx: &dyn ResolutionContext, file: &str) -> Option<Rc<Vec<String>>> {
        if let Some(hit) = self.lines.borrow().get(file) {
            return hit.clone();
        }
        let found = ctx.read_file(file).map(|text| {
            Rc::new(text.split('\n').map(|line| line.strip_suffix('\r').unwrap_or(line).to_string()).collect())
        });
        self.lines.borrow_mut().insert(file.to_string(), found.clone());
        found
    }
}
