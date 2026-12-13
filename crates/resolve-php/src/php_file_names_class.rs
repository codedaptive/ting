//! `php_file_names_class`: whether a PHP file can name a class by its short name.

use crate::php_file_scope::php_file_scope;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

/// Whether `file` names class `candidate` by its short name, under any alias (fork `phpFileNamesClass`,
/// `name-matcher.ts:9370-9382`): the class is in the file's namespace (or both have none), or a `use` imports it;
/// compared lowercased, as PHP class names are. Drupal's `$entity` is no views plugin `Entity` in a namespace the
/// file never mentions.
pub fn php_file_names_class(candidate: &Node, file: &str, ctx: &dyn ResolutionContext) -> bool {
    let scope = php_file_scope(file, ctx);
    let fqn = candidate.qualified_name.replace("::", "\\").to_lowercase();
    let own = if scope.namespace.is_empty() {
        candidate.name.clone()
    } else {
        format!("{}\\{}", scope.namespace, candidate.name)
    };
    fqn == own.to_lowercase() || scope.uses.iter().any(|(_, used)| used.to_lowercase() == fqn)
}
