use ::tree_sitter::Node;
use extract_base_positions::WalkSource;

// dartConstructorSignature, fork 4fdda779 languages/dart.ts:332-351.

fn is_ctor_signature(kind: &str) -> bool {
    matches!(kind, "factory_constructor_signature" | "constructor_signature")
}

/// The constructor signature `node` is, or the one a `method_signature` wraps (`factory Foo.create()`).
pub(super) fn dart_constructor_signature(node: Node) -> Option<Node> {
    if is_ctor_signature(node.kind()) || is_dart_bodiless_ctor(node.kind()) {
        return Some(node);
    }
    if node.kind() != "method_signature" {
        return None;
    }
    node.named_children(&mut node.walk()).find(|c| is_ctor_signature(c.kind()))
}

// dartCtorInfo, fork 4fdda779 languages/dart.ts:369-393.

/// `(class name, constructor name)` for a constructor `node`: `<Class>.<name>` is a named constructor, a bare
/// `<Class>` the unnamed one (named as its class). tree-sitter-dart misparses `@override (T) m()` as a
/// one-identifier constructor, so a signature whose first identifier is not the enclosing type's name is the
/// method it is, and gives None. Only the identifiers before the parameters count: a redirecting factory names
/// its target after them (`factory Foo() = _Impl.named;`).
pub(super) fn dart_ctor_info<'s>(node: Node, source: WalkSource<'s>) -> Option<(&'s str, &'s str)> {
    let ctor = dart_constructor_signature(node)?;
    let ids: Vec<&str> = ctor
        .named_children(&mut ctor.walk())
        .take_while(|c| c.kind() != "formal_parameter_list")
        .filter(|c| c.kind() == "identifier")
        .map(|c| source.node_text(c))
        .collect();
    let class_name = dart_enclosing_type_name(node, source)?;
    if *ids.first()? != class_name {
        return None;
    }
    Some((class_name, ids.get(1).copied().unwrap_or(class_name)))
}

// dartEnclosingTypeName, fork 4fdda779 languages/dart.ts:353-367.

/// The `name` of the nearest class, mixin, extension, extension type or enum around `node`; None when there is
/// none, or when the nearest one has no name.
pub(super) fn dart_enclosing_type_name<'s>(node: Node, source: WalkSource<'s>) -> Option<&'s str> {
    let mut parent = node.parent();
    while let Some(p) = parent {
        if matches!(
            p.kind(),
            "class_definition"
                | "mixin_declaration"
                | "extension_declaration"
                | "extension_type_declaration"
                | "enum_declaration"
        ) {
            return p.child_by_field_name("name").map(|name| source.node_text(name));
        }
        parent = p.parent();
    }
    None
}

// DART_BODILESS_CTORS, fork 4fdda779 languages/dart.ts:322-330.

/// `const Foo.bar();` and a redirecting factory `const factory Foo.bar() = _Bar;` never have a body and each
/// parse as a signature kind of its own.
pub(super) fn is_dart_bodiless_ctor(kind: &str) -> bool {
    matches!(
        kind,
        "constant_constructor_signature" | "redirecting_factory_constructor_signature"
    )
}
