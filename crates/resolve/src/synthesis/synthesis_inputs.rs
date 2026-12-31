use std::collections::HashSet;

use super::jsx::imported_tag_modules;
use super::react_component::lazy_value_modules;
use super::synthesis_inputs_parallel;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::project_config::ProjectConfig;

const BATCH: usize = 4096;

pub fn synthesis_inputs(ctx: &dyn ResolutionContext) -> Vec<String> {
    let cfg = ProjectConfig::default();
    let mut found = Vec::new();
    let mut seen = HashSet::new();
    let mut add = |file: String| {
        if seen.insert(file.clone()) {
            found.push(file);
        }
    };
    let files = ctx.get_all_files();
    for batch in files.chunks(BATCH) {
        let scans = synthesis_inputs_parallel(ctx, batch);
        for (file, scan) in batch.iter().zip(scans) {
            let Some((dynamic_import, markup)) = scan else {
                continue;
            };
            let mut reads = Vec::new();
            if dynamic_import {
                reads.extend(lazy_value_modules(file, ctx, &cfg));
            }
            if let Some(content) = markup {
                reads.extend(imported_tag_modules(ctx, &cfg, file, &content));
            }
            add(file.clone());
            reads
                .into_iter()
                .filter(|read| ctx.is_indexed_file(read))
                .for_each(&mut add);
        }
    }
    found
}
