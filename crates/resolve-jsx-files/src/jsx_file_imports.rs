//! `JsxFile::imports`: local name → the project file it is imported from (4fdda779 callback-synthesizer.ts:2068-2078).

use std::collections::HashMap;

use ::resolve_base::import_path::resolve_import_path;

use crate::imports_of::ImportsOf;
use crate::jsx_file::JsxFile;

impl JsxFile<'_> {
    /// The file each imported name comes from, filled on the first call through `of` and read as `of.language`
    /// then. The mappings name the module as written; the file it is comes from the same resolution the import
    /// resolver uses (aliases, extensions, index files). A later mapping of a name replaces an earlier one.
    pub fn imports<'c>(&self, of: ImportsOf<'c>) -> &'c HashMap<String, String> {
        of.cell.get_or_init(|| {
            self.mappings()
                .iter()
                .filter_map(|m| {
                    let resolved = m.resolved_path.clone().or_else(|| {
                        resolve_import_path(&m.source, self.file, of.language, self.ctx, self.cfg)
                    });
                    resolved.map(|path| (m.local_name.clone(), path))
                })
                .collect()
        })
    }
}
