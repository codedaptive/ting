//! A PHP `use` name as the namespace-qualified form classes are stored under (f2b04c92 tree-sitter.ts:5161-5173).

use extract_base_context::Walker as _;
use ::shared_model::EdgeKind;
use ::tree_sitter::Node;
use crate::context::NativeWalker;

/// `Foo\Bar\Baz` links `Foo\Bar::Baz`, so a contract name shared across namespaces (`Factory`, `Guard`) resolves
/// to the right definition. A global-namespace class already matches by its simple name and links nothing here.
pub(crate) fn push_php_use_ref(ctx: &mut NativeWalker, fqn: &str, at: Node) {
    let clean = fqn.strip_prefix('\\').unwrap_or(fqn);
    if let Some(separator) = clean.rfind('\\') {
        ctx.add_ref(
            format!("{}::{}", &clean[..separator], &clean[separator + 1..]),
            EdgeKind::Imports,
            at,
        );
    }
}
