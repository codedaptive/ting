use crate::context::ResolutionContext;

use super::config_file_digest;

pub fn config_file_entry(ctx: &dyn ResolutionContext, rel: &str) -> String {
    ctx.read_file(rel).map_or_else(
        || "absent".to_string(),
        |text| config_file_digest(rel, &text, ctx.project_root().as_deref()),
    )
}
