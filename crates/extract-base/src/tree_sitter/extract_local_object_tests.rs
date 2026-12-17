// codechi:test zit
use super::{
    callable_test_support::CallableFixture,
    extract_tree_sitter,
    test_support::{named, refs},
};

#[test]
fn local_object_methods_have_names_but_data_initializers_stay_with_the_enclosing_function() {
    let result = extract_tree_sitter(
        "test.ts",
        "function outer() { const api = { go(x = prepare()) { target(); }, n: build() }; }",
        &CallableFixture {
            methods: &["method_definition"],
            ..Default::default()
        },
    );
    assert_eq!(named(&result, "go").qualified_name, "outer::api::go");
    assert_eq!(
        refs(&result, &named(&result, "go").id),
        ["prepare", "target"]
    );
    assert_eq!(refs(&result, &named(&result, "outer").id), ["build"]);
}
