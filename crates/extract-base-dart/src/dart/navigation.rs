use ::tree_sitter::Node;
use extract_base_positions::WalkSource;
use extract_base_syntax::dart_prev_named;

// The `node.namedChildren.find((c) => c.type === kind)` lookup languages/dart.ts uses throughout (fork 4fdda779).

/// The first named child of `node` whose kind is `kind`.
pub(super) fn dart_child<'tree>(node: Node<'tree>, kind: &str) -> Option<Node<'tree>> {
    node.named_children(&mut node.walk()).find(|c| c.kind() == kind)
}

// dartNextNamed, fork 4fdda779 languages/dart.ts:158-163.

/// The named sibling after `node`, past any comments (the grammar keeps a comment as a sibling of a chain).
pub(super) fn dart_next_named(node: Node) -> Option<Node> {
    let mut next = node.next_named_sibling();
    while let Some(n) = next.filter(|n| matches!(n.kind(), "comment" | "documentation_comment")) {
        next = n.next_named_sibling();
    }
    next
}

// The member a Dart accessor selector names, as languages/dart.ts:293-296, 441-444 and 469-473 find it (fork
// 4fdda779).

/// The `identifier` of the `.member` or `?.member` accessor inside `selector`; None for any other selector (an
/// argument part, type arguments, an index).
pub(super) fn dart_selector_member(selector: Node) -> Option<Node> {
    selector
        .named_children(&mut selector.walk())
        .find(|c| {
            matches!(
                c.kind(),
                "unconditional_assignable_selector" | "conditional_assignable_selector"
            )
        })
        .and_then(|accessor| dart_child(accessor, "identifier"))
}

// dartTypeArgumentsReceiver, fork 4fdda779 languages/dart.ts:417-428.

/// The type a call written with type arguments goes through, `BlocProvider` in `BlocProvider<CounterCubit>.value(…)`,
/// when `selector` is the `<…>` between the type and `.value`. Only a constructor is called that way.
pub(super) fn dart_type_arguments_receiver<'s>(selector: Option<Node>, source: WalkSource<'s>) -> Option<&'s str> {
    let selector = selector.filter(|s| {
        s.kind() == "selector" && s.named_child_count() == 1 && s.named_child(0).is_some_and(|c| c.kind() == "type_arguments")
    })?;
    dart_prev_named(selector)
        .filter(|t| t.kind() == "identifier")
        .map(|t| source.node_text(t))
}

// The `argument_part` test languages/dart.ts:301, 492-493 and 792 make (fork 4fdda779).

/// Whether `node` is a selector holding an `argument_part`: the `(…)` of a call.
pub(super) fn is_dart_call_selector(node: Node) -> bool {
    node.kind() == "selector" && node.named_children(&mut node.walk()).any(|c| c.kind() == "argument_part")
}
