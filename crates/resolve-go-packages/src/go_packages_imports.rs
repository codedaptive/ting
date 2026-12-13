//! `GoPackages::imports`.

use std::rc::Rc;

use resolve_base_model::context::ResolutionContext;

use crate::go_file_imports::go_file_imports;
use crate::go_import::GoImport;
use crate::go_packages::GoPackages;

impl GoPackages {
    /// The names `file`'s imports bind (`go_file_imports`), empty for a file that cannot be read (fork
    /// `src/resolution/import-resolver.ts:2326-2375`, through the context's `getImportMappings`).
    pub fn imports(&self, ctx: &dyn ResolutionContext, file: &str) -> Rc<Vec<GoImport>> {
        if let Some(hit) = self.imports.borrow().get(file) {
            return Rc::clone(hit);
        }
        let found = Rc::new(ctx.read_file(file).map(|text| go_file_imports(&text)).unwrap_or_default());
        self.imports.borrow_mut().insert(file.to_string(), Rc::clone(&found));
        found
    }
}
