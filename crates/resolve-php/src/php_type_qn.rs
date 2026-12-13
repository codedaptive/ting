//! `php_type_qn`: the qualified name a PHP class name refers to.

use crate::php_file_scope::php_file_scope;
use resolve_base_model::context::ResolutionContext;

/// The qualified name (`A\B::C`) the class name `name`, written in `file`, refers to (fork `phpTypeQn`,
/// `name-matcher.ts:9302-9314`): a leading `\` makes it fully qualified; else its first segment is looked up among
/// the file's `use` aliases, and failing that it is taken as inside the file's namespace. The last `\` becomes `::`.
pub fn php_type_qn(name: &str, file: &str, ctx: &dyn ResolutionContext) -> String {
    let fqn = match name.strip_prefix('\\') {
        Some(full) => full.to_string(),
        None => {
            let scope = php_file_scope(file, ctx);
            let (head, rest) = name.split_once('\\').map_or((name, None), |(h, r)| (h, Some(r)));
            match scope.uses.iter().find(|(alias, _)| alias == head) {
                Some((_, imported)) if !imported.is_empty() => {
                    rest.map_or_else(|| imported.clone(), |r| format!("{imported}\\{r}"))
                }
                _ if !scope.namespace.is_empty() => format!("{}\\{name}", scope.namespace),
                _ => name.to_string(),
            }
        }
    };
    match fqn.rfind('\\') {
        Some(at) => format!("{}::{}", &fqn[..at], &fqn[at + 1..]),
        None => fqn,
    }
}
