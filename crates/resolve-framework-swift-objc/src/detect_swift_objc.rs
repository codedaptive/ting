//! Bridging applies only when both source languages participate in the index.

use ::resolve_base_model::context::ResolutionContext;

pub(crate) fn detect_swift_objc(ctx: &dyn ResolutionContext) -> bool {
    let mut has_swift = false;
    let mut has_objc = false;
    for file in ctx.get_all_files() {
        has_swift |= file.ends_with(".swift");
        has_objc |= file.ends_with(".m") || file.ends_with(".mm");
        if has_swift && has_objc {
            return true;
        }
    }
    false
}
