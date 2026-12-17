// codechi:test zit
use super::{
    callable_test_support::CallableFixture,
    extract_tree_sitter,
    test_support::{named, refs},
};

#[test]
fn owned_methods_and_arrow_members_keep_their_calls_and_values_use_the_owner() {
    let result = extract_tree_sitter(
        "test.ts",
        "const api = { go() { target(); }, save: () => work(), n: build() };",
        &CallableFixture {
            variables: &["lexical_declaration"],
            methods: &["method_definition"],
            ..Default::default()
        },
    );
    assert_eq!(named(&result, "go").qualified_name, "api::go");
    assert_eq!(named(&result, "save").qualified_name, "api::save");
    assert_eq!(refs(&result, &named(&result, "go").id), ["target"]);
    assert_eq!(refs(&result, &named(&result, "save").id), ["work"]);
    assert_eq!(refs(&result, &named(&result, "api").id), ["build"]);
}

#[test]
fn a_quoted_owned_method_key_names_the_function_without_its_quotes() {
    let result = extract_tree_sitter(
        "test.ts",
        "const api = { \"load\"() { target(); } };",
        &CallableFixture {
            variables: &["lexical_declaration"],
            methods: &["method_definition"],
            ..Default::default()
        },
    );
    let names: Vec<&str> = result.nodes.iter().map(|n| n.name.as_str()).collect();
    assert!(names.contains(&"load"), "{names:?}");
    let load = named(&result, "load");
    assert_eq!(load.qualified_name, "api::load");
    assert_eq!(refs(&result, &load.id), ["target"]);
}

#[test]
fn a_quoted_owned_pair_key_names_the_function_without_its_quotes() {
    let result = extract_tree_sitter(
        "test.ts",
        "const api = { \"save\": () => work() };",
        &CallableFixture {
            variables: &["lexical_declaration"],
            ..Default::default()
        },
    );
    let save = named(&result, "save");
    assert_eq!(save.qualified_name, "api::save");
    assert_eq!(refs(&result, &save.id), ["work"]);
}

use crate::tree_sitter::members_types::native_fixture;
use crate::tree_sitter::members_types::observe;
#[path = "value_declarations/recovery_u1_objects.rs"]
mod recovery_u1_objects;
#[path = "value_declarations/recovery_u1_local_owner.rs"]
mod recovery_u1_local_owner;
#[path = "value_declarations/recovery_u1_object_paths.rs"]
mod recovery_u1_object_paths;
#[path = "value_declarations/recovery_u1_store_collections.rs"]
mod recovery_u1_store_collections;
#[cfg(test)]
#[path = "value_declarations/recovery_u1_obj_support.rs"]
mod recovery_u1_obj_support;
#[cfg(test)]
#[path = "value_declarations/recovery_u1_obj_assigned_scopes.rs"]
mod recovery_u1_obj_assigned_scopes;
#[cfg(test)]
#[path = "value_declarations/recovery_u1_obj_returned_shapes.rs"]
mod recovery_u1_obj_returned_shapes;
#[cfg(test)]
#[path = "value_declarations/recovery_u1_obj_rtk_shapes.rs"]
mod recovery_u1_obj_rtk_shapes;
#[cfg(test)]
#[path = "value_declarations/recovery_u1_obj_gate_keys.rs"]
mod recovery_u1_obj_gate_keys;
