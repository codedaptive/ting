use ::resolve_base::context::ResolutionContext;
use ::shared::Node;

use super::{python_file_writes, ExternalWrites};

pub(crate) fn python_external_writes(global: &Node, ctx: &dyn ResolutionContext) -> ExternalWrites {
    let mut out = ExternalWrites::default();
    let name = global.name.as_str();
    for file in write_candidates(name, ctx) {
        if file == global.file_path {
            continue;
        }
        let contribution = python_file_writes(&file, global, ctx);
        out.writers.extend(contribution.writers);
        out.writes.extend(contribution.writes);
        if contribution.unknown {
            out.unknown = true;
            return out;
        }
    }
    out
}

fn write_candidates(name: &str, ctx: &dyn ResolutionContext) -> Vec<String> {
    let spellings = [format!(".{name}"), format!("'{name}"), format!("\"{name}")];
    let mut files: Vec<String> = ctx
        .get_all_files()
        .into_iter()
        .filter(|f| f.ends_with(".py") || f.ends_with(".pyi"))
        .filter(|f| {
            ctx.read_file(f).is_some_and(|text| {
                text.contains("__dict__") || spellings.iter().any(|s| text.contains(s.as_str()))
            })
        })
        .collect();
    files.sort();
    files
}
