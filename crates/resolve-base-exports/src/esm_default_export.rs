//! `esm_default_export`: the declaration a module default-exports.

use super::stated_default_export::StatedDefault;
use super::stated_default_export::stated_default_export;
use super::unstated_default_guess::unstated_default_guess;
use resolve_base_model::context::ResolutionContext;
use ::shared_model::Node;

/// What `file`'s own `export default` statement declares or names, and nothing for an anonymous default. Only a default
/// the statement leaves unnamed (`export default memo(Card)`, `new Service()`), or a module with no statement, falls
/// back: to the component a single-file component file is, else to the first exported function or class.
pub fn esm_default_export(file: &str, ctx: &dyn ResolutionContext) -> Option<Node> {
    match stated_default_export(file, ctx) {
        StatedDefault::Anonymous => None,
        StatedDefault::Node(node) => Some(node),
        StatedDefault::Unstated => unstated_default_guess(file, ctx),
    }
}
