//! Shared grammar, language hook and metadata checks for the walker.
use crate::{ExtractCancel, ExtractorContext, LanguageExtractor, WalkState};
use extract_base_positions::{parse_source, ParseEncoding, WalkSource};
use shared_model::Language;
use ::tree_sitter::Parser;

mod hooks;

/// Load the grammar and compare hook answers on equivalent UTF-8 and UTF-16 trees.
/// Every case supplies its own expected language and a representative source file.
pub fn language(
    adapter: &dyn LanguageExtractor,
    expected: Language,
    path: &str,
    source: &str,
    new_walk: for<'a> fn(WalkState<'a>, Language) -> Box<ExtractorContext<'a>>,
) {
    assert_eq!(adapter.language(), expected);
    mappings(adapter);
    let hooks = adapter.hooks();
    let text = hooks.pre_parse(source, path);
    assert_eq!(text, hooks.pre_parse(source, path));
    assert_eq!(hooks.recover_mangled_name("plain".into()), "plain");
    assert_eq!(hooks.re_export_as_written(source), hooks.re_export_as_written(source));

    let mut parser = Parser::new();
    parser.set_language(&adapter.grammar()).expect("loadable grammar");
    let (a, bytes) = parse_source(&mut parser, &text, ParseEncoding::Utf8).unwrap();
    let (b, units) = parse_source(&mut parser, &text, ParseEncoding::Utf16).unwrap();
    let left = a.root_node();
    let right = b.root_node();
    assert!(!left.has_error(), "{path}: {}", left.to_sexp());
    assert_eq!(left.to_sexp(), right.to_sexp(), "{path}");
    let utf8 = WalkSource { text: &text, layer: &bytes };
    let utf16 = WalkSource { text: &text, layer: &units };
    for index in 0..left.named_child_count() {
        let x = left.named_child(index).unwrap();
        let y = right.named_child(index).unwrap();
        assert_eq!(utf8.node_text(x), utf16.node_text(y));
        hooks::compare(adapter, path, x, &utf8, y, &utf16);
    }

    let cancel = ExtractCancel::new();
    let state = WalkState {
        file_path: path, source: &text, layer: &bytes,
        result: Default::default(), node_stack: vec![format!("file:{path}")], cancel: &cancel,
    };
    let mut walk = new_walk(state, expected);
    let scope = walk.node_stack.clone();
    hooks.begin_file(left, &mut *walk);
    assert_eq!(walk.node_stack, scope);
    let handled = hooks.visit_node(left, &mut *walk);
    if !handled && !cancel.is_set() {
        for child in left.named_children(&mut left.walk()) {
            hooks.visit_node(child, &mut *walk);
            if adapter.import_types().contains(&child.kind()) {
                hooks.extract_import(child, &utf8, &mut *walk);
            }
            if adapter.class_types().contains(&child.kind()) {
                hooks.synthesize_members(child, &mut *walk);
            }
        }
        let mut stack = vec![left];
        while let Some(node) = stack.pop() {
            if adapter.call_types().contains(&node.kind()) {
                hooks.extract_call(node, &mut *walk);
            }
            stack.extend(node.named_children(&mut node.walk()));
        }
    }
    assert_eq!(walk.node_stack, scope);
    assert!(walk.result.nodes.iter().all(|n| n.file_path == path && n.language == expected));
    for r in &walk.result.unresolved_references {
        assert!(scope.contains(&r.from_node_id) || walk.result.nodes.iter().any(|n| n.id == r.from_node_id));
    }
}

fn mappings(adapter: &dyn LanguageExtractor) {
    let options = adapter.options();
    let mappings = [
        adapter.function_types(), adapter.class_types(), adapter.method_types(), adapter.interface_types(),
        adapter.struct_types(), adapter.union_types(), adapter.enum_types(), adapter.enum_member_types(),
        adapter.type_alias_types(), adapter.field_types(), adapter.property_types(), adapter.variable_types(),
        adapter.import_types(), adapter.call_types(), adapter.instantiation_types(), adapter.package_types(),
        options.extra_class_types,
    ];
    for names in mappings.into_iter().chain([options.docstring_step_over, options.decorator_step_over]) {
        for (i, name) in names.iter().enumerate() {
            assert!(!name.is_empty() && !names[..i].contains(name), "{names:?}");
        }
    }
    let fields = [adapter.name_field(), adapter.body_field(), adapter.params_field()];
    if fields.contains(&"") {
        // A hook may own all declarations without registering any grammar fields.
        assert_eq!(fields, ["", "", ""]);
        assert!(mappings.iter().all(|names| names.is_empty()));
    }
    assert!(!adapter.return_field().is_empty());
}

mod walker;
pub use walker::{walker, SOURCE};
