//! `parse_swift`: one Swift parse's reading for the orphan rules.

use std::collections::HashMap;

use extract_base::swift::SwiftExtractor;
use extract_base::tree_sitter::LanguageHooks;
use tree_sitter::Node;

use super::add_decl::add_decl;
use super::parse_tree::parse_tree;
use super::point_row_col::point_row_col;
use super::swift_protocol_requirements::swift_protocol_requirements;
use super::{Decl, FileParse};

type Decls = HashMap<(u32, String), Vec<Decl>>;

/// Swift node kinds that keep their descendants' type paths; every other node makes its descendants local.
/// `directive` is here because a compilation condition (`#if`) does not introduce a scope.
const SWIFT_TYPE_PATH_ANCESTORS: [&str; 7] = [
    "source_file",
    "class_declaration",
    "protocol_declaration",
    "class_body",
    "enum_class_body",
    "protocol_body",
    "directive",
];

/// The `@Test` / `@main` marks of `source` and, for every Swift type, extension and protocol, its type path and (for
/// a protocol) its requirement names; `None` when the Swift grammar cannot be set or the parse runs past the
/// request-time budget. The source goes through the Swift extractor's own pre-parse transform first, so positions
/// are the ones the index records.
///
/// A type path is an extension's name as written (`extension K.Builder` is `K.Builder`), or a type's own name,
/// prefixed with the path of the type or extension holding it. A declaration inside any code body, including inside
/// a local type, has no type path. Functions and initializers are kept only when they carry `@Test` or `@main`.
pub fn parse_swift(source: &str) -> Option<FileParse> {
    let text = <SwiftExtractor as LanguageHooks>::pre_parse(&SwiftExtractor, source, "");
    let tree = parse_tree(&SwiftExtractor, &text)?;
    let mut decls = Decls::new();
    let mut stack = vec![(tree.root_node(), String::new(), false)];
    while let Some((n, container, local)) = stack.pop() {
        let inner = match n.kind() {
            "class_declaration" | "protocol_declaration" => type_decl(n, &text, &container, local, &mut decls),
            "function_declaration" | "init_declaration" => {
                function_decl(n, &text, &mut decls);
                None
            }
            _ => None,
        }
        .unwrap_or(container);
        let inner_local = local || !SWIFT_TYPE_PATH_ANCESTORS.contains(&n.kind());
        let mut cursor = n.walk();
        for c in n.named_children(&mut cursor) {
            stack.push((c, inner.clone(), inner_local));
        }
    }
    Some(FileParse { decls, cfg_test: Vec::new() })
}

/// Records the type, extension or protocol `n` and returns its type path (`None`: unnamed or local).
fn type_decl(n: Node, source: &str, container: &str, local: bool, decls: &mut Decls) -> Option<String> {
    let name_node = n.child_by_field_name("name")?;
    let ids = if name_node.kind() == "user_type" {
        swift_type_identifiers(name_node, source)
    } else {
        vec![&source[name_node.byte_range()]]
    };
    let name = ids.last().copied().unwrap_or(&source[name_node.byte_range()]).to_string();
    let extension = n.kind() == "class_declaration"
        && n.child_by_field_name("declaration_kind").is_some_and(|k| &source[k.byte_range()] == "extension");
    let own = if extension { ids.join(".") } else { name.clone() };
    let type_path = (!local).then(|| if container.is_empty() { own } else { format!("{container}.{own}") });
    let attrs = swift_attribute_names(n, source);
    let requirements = (n.kind() == "protocol_declaration")
        .then(|| n.child_by_field_name("body").map(|b| swift_protocol_requirements(b, source)).unwrap_or_default());
    let (row, col) = point_row_col(n.start_position());
    add_decl(
        decls,
        Decl {
            row,
            col,
            name,
            test: attrs.contains(&"Test"),
            main: attrs.contains(&"main"),
            type_path: type_path.clone(),
            extension,
            requirements,
        },
    );
    type_path
}

/// Records the function or initializer `n` when it carries `@Test` or `@main`.
fn function_decl(n: Node, source: &str, decls: &mut Decls) {
    let attrs = swift_attribute_names(n, source);
    let (test, main) = (attrs.contains(&"Test"), attrs.contains(&"main"));
    if !test && !main {
        return;
    }
    let name = if n.kind() == "init_declaration" {
        Some("init")
    } else {
        n.child_by_field_name("name").map(|x| &source[x.byte_range()])
    };
    let Some(name) = name else {
        return;
    };
    let (row, col) = point_row_col(n.start_position());
    let decl = Decl { row, col, name: name.to_string(), test, main, type_path: None, extension: false, requirements: None };
    add_decl(decls, decl);
}

/// The identifiers of a Swift `user_type` (`K.Builder` is `K`, `Builder`).
fn swift_type_identifiers<'a>(user_type: Node, source: &'a str) -> Vec<&'a str> {
    let mut cursor = user_type.walk();
    user_type
        .named_children(&mut cursor)
        .filter(|c| c.kind() == "type_identifier")
        .map(|c| &source[c.byte_range()])
        .collect()
}

/// The names of the attributes among a Swift declaration's `modifiers` (`@Test(...)` is `Test`, `@main` is `main`).
fn swift_attribute_names<'a>(decl: Node, source: &'a str) -> Vec<&'a str> {
    let mut cursor = decl.walk();
    let modifiers: Vec<Node> = decl.named_children(&mut cursor).filter(|m| m.kind() == "modifiers").collect();
    modifiers
        .iter()
        .flat_map(|m| m.named_children(&mut m.walk()).collect::<Vec<_>>())
        .filter(|a| a.kind() == "attribute")
        .filter_map(|a| {
            let t = a.named_child(0).filter(|t| t.kind() == "user_type")?;
            swift_type_identifiers(t, source).last().copied()
        })
        .collect()
}
