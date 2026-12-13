use extract_base_context::Passes;

pub(crate) static PASSES: Passes = Passes {
    visit_node: extract_base_declarations::visit_node,
    visit_body_node: extract_base_body::visit_body_node,
    extract_callable: extract_base_symbols::extract_callable,
    extract_import: extract_base_imports::extract_import,
    extract_call: extract_base_body::extract_call,
    extract_local_object: extract_base_objects::extract_local_object,
    extract_type_annotations_for: extract_base_types::extract_type_annotations_for,
    extract_type_refs_from_subtree_for: extract_base_types::extract_type_refs_from_subtree_for,
    extract_inheritance: extract_base_symbols::extract_inheritance,
    extract_decorators: extract_base_symbols::extract_decorators,
    extract_anonymous_class: extract_base_symbols::extract_anonymous_class,
    extract_instantiation: extract_base_symbols::extract_instantiation,
};
