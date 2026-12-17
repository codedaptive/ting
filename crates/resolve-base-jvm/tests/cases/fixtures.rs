//! In-memory JVM declarations and import references.

use resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use resolve_base_model::types::UnresolvedRef;
use ::shared_model::{EdgeKind, Language, Node, NodeKind, ReferenceKind};

pub(crate) fn reference(name: &str, path: &str, language: Language) -> UnresolvedRef {
    uref("caller", name, ReferenceKind::Edge(EdgeKind::Imports), path, language, 1)
}

pub(crate) fn declaration(id: &str, path: &str, decorator: Option<&str>) -> Node {
    let mut n = node(id, NodeKind::Class, "Foo", "com.acme::Foo", path, Language::Kotlin, 1);
    n.decorators = decorator.map(|d| vec![d.into()]);
    n
}
