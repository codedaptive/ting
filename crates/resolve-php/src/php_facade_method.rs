//! `php_facade_method`: the method a Laravel facade hands a static call on to.

use crate::php_own_method::php_own_method;
use crate::php_supertype_qns::php_supertype_qns;
use crate::php_type_method::php_type_method;
use crate::php_type_qn::php_type_qn;
use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_model::context::file_lines;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

/// The method `name` of the class Laravel facade `facade` hands static calls on to (fork `phpFacadeMethod`,
/// `name-matcher.ts:9397-9410`): `facade` must have a supertype whose qualified name ends `::Facade` and declare its
/// own `getFacadeAccessor`, whose lines hold `return <Class>::class;`; that class name is resolved in the facade's
/// file and its method found by `php_type_method`. An accessor returning a container key (`'cache'`) names no class.
pub fn php_facade_method(facade: &Node, name: &str, ctx: &dyn ResolutionContext) -> Option<Node> {
    if !php_supertype_qns(facade, ctx).iter().any(|qn| qn.ends_with("::Facade")) {
        return None;
    }
    let accessor = php_own_method(facade, "getFacadeAccessor", ctx)?;
    let lines = file_lines(ctx, &facade.file_path).unwrap_or_else(|| Vec::new().into());
    let line = |n: u32| usize::try_from(n).unwrap_or(usize::MAX);
    let from = line(accessor.start_line).saturating_sub(1).min(lines.len());
    let to = line(accessor.end_line).clamp(from, lines.len());
    let text = lines[from..to].join("\n");
    let re = cached_regex(r"(?-u:\b)return\s+(\\?[A-Za-z_][A-Za-z0-9_\\]*)::class\s*;")?;
    let named = re.captures(&text)?;
    php_type_method(&php_type_qn(&named[1], &facade.file_path, ctx), name, ctx).flatten()
}
