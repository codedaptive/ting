use std::collections::HashSet;

use super::{JsImportResolver, REEXPORT_MAX_DEPTH};
use crate::context::ResolutionContext;
use crate::types::ReExport;
use ::shared::Language;

impl JsImportResolver {
    pub fn wildcard_chain(
        &self,
        ctx: &dyn ResolutionContext,
        file: &str,
        language: Language,
    ) -> Vec<String> {
        let mut files = vec![file.to_owned()];
        let mut visited = HashSet::from([file.to_owned()]);
        let mut start = 0;
        for _ in 0..REEXPORT_MAX_DEPTH {
            let end = files.len();
            if start == end {
                break;
            }
            for index in start..end {
                for export in self.file_re_exports(ctx, &files[index], language).iter() {
                    let ReExport::Wildcard { source } = export else {
                        continue;
                    };
                    let Some(next) = self.resolve_path(ctx, source, &files[index], language) else {
                        continue;
                    };
                    if visited.insert(next.clone()) {
                        files.push(next);
                    }
                }
            }
            start = end;
        }
        files
    }
}
