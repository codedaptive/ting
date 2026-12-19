use super::{module_config_snapshot, resolved_module_config_snapshot_with_base};
use crate::context::ResolutionContext;

pub fn resolved_module_config_snapshot(ctx: &dyn ResolutionContext, previous: Option<&str>) -> String {
    resolved_module_config_snapshot_with_base(ctx, &module_config_snapshot(ctx, previous))
}
