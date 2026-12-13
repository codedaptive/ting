//! C++ stack construction, `Calculator calc(0)` / `Widget w{1, 2}` (f2b04c92 tree-sitter.ts:6644-6735, #1035, #1839).

use ::tree_sitter::Node;
use extract_base_positions::WalkSource;

/// Whether the declaration instantiates its type, and one constructor arity per constructed object. The `type` must
/// be a class-like named type (`type_identifier`, `template_type`, `qualified_identifier`); primitives, `auto` and
/// sized specifiers construct no class, and `extern T x;` constructs nothing. A bare declarator is default
/// construction (arity 0); `(args)` or `{args}` carry constructor arguments; an object array's braces hold elements,
/// each with its own arity, with the unbraced rest of its bound default-constructed. Pointer, reference and function
/// declarators construct nothing (`T c();` is the most vexing parse).
pub fn cpp_stack_constructions(node: Node, source: &WalkSource<'_>) -> (bool, Vec<usize>) {
    let class_type = node
        .child_by_field_name("type")
        .is_some_and(|t| matches!(t.kind(), "type_identifier" | "template_type" | "qualified_identifier"));
    if !class_type {
        return (false, Vec::new());
    }
    let mut instantiates = false;
    let mut arities = Vec::new();
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        match child.kind() {
            "storage_class_specifier" if source.node_text(child) == "extern" => return (false, Vec::new()),
            "identifier" => arities.push(0),
            "array_declarator" if object_array(child) => arities.push(0),
            "init_declarator" => {
                let declarator = child
                    .child_by_field_name("declarator")
                    .filter(|d| matches!(d.kind(), "identifier" | "array_declarator"));
                let value = child
                    .child_by_field_name("value")
                    .filter(|v| matches!(v.kind(), "argument_list" | "initializer_list"));
                let (Some(declarator), Some(value)) = (declarator, value) else {
                    continue;
                };
                instantiates = true;
                if declarator.kind() == "identifier" {
                    arities.push(entries(value).len());
                } else if object_array(declarator) {
                    element_arities(value, 0, &dimensions(declarator, source), &mut arities);
                }
            }
            _ => {}
        }
    }
    (instantiates, arities)
}

/// An array declarator whose innermost declarator is a plain name, not a pointer or reference.
fn object_array(node: Node) -> bool {
    let mut element = node.child_by_field_name("declarator");
    while let Some(array) = element.filter(|e| e.kind() == "array_declarator") {
        element = array.child_by_field_name("declarator");
    }
    element.is_some_and(|e| e.kind() == "identifier")
}

/// Each bracket's bound, first bracket first; None for a bound that is no decimal literal.
fn dimensions(declarator: Node, source: &WalkSource<'_>) -> Vec<Option<usize>> {
    let mut dimensions = Vec::new();
    let mut array = Some(declarator);
    while let Some(a) = array.filter(|a| a.kind() == "array_declarator") {
        let size = a.child_by_field_name("size").map_or("", |s| source.node_text(s));
        let bound = (!size.is_empty() && size.bytes().all(|b| b.is_ascii_digit()))
            .then(|| size.parse::<u64>().ok())
            .flatten()
            .filter(|n| *n <= (1u64 << 53) - 1)
            .and_then(|n| usize::try_from(n).ok());
        dimensions.insert(0, bound);
        array = a.child_by_field_name("declarator");
    }
    dimensions
}

fn element_arities(list: Node, depth: usize, dimensions: &[Option<usize>], arities: &mut Vec<usize>) {
    let entries = entries(list);
    let mut elided = false;
    for entry in &entries {
        if depth + 1 < dimensions.len() {
            match entry.kind() {
                "initializer_list" => element_arities(*entry, depth + 1, dimensions, arities),
                // An unbraced multidimensional layout needs type information.
                _ => elided = true,
            }
        } else if entry.kind() == "initializer_list" {
            arities.push(self::entries(*entry).len());
        } else {
            arities.push(1);
        }
    }
    let unfilled = dimensions[depth].is_some_and(|bound| bound > entries.len());
    if !elided && (entries.is_empty() || unfilled) {
        arities.push(0);
    }
}

fn entries(list: Node) -> Vec<Node> {
    let mut cursor = list.walk();
    list.named_children(&mut cursor).filter(|c| c.kind() != "comment").collect()
}
