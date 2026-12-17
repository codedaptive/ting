//! The key a base's methods pair by (4fdda779, callback-synthesizer.ts:1844, `keyOf`).

use resolve_go_standard::go_method_key;
use ::shared_model::{Language, Node, NodeKind};

/// The key `base`'s methods and their implementations pair by (4fdda779:1844): `go_method_key` when `base` is a Go
/// interface, so an unexported namesake in another package is another method; otherwise the method's name, whatever
/// language the methods are in.
pub(crate) fn method_key(base: &Node) -> fn(&Node) -> String {
    if base.language == Language::Go && base.kind == NodeKind::Interface {
        go_method_key
    } else {
        |method| method.name.clone()
    }
}
