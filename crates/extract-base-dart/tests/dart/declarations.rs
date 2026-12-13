use super::{extract_tree_sitter, node, DartExtractor};

#[test]
fn zit_enum_value_is_an_enum_member() {
    let result = extract_tree_sitter("annotations.dart", "enum Retry { never, always }\n", &DartExtractor);
    assert_eq!(node(&result, "Retry::always").kind.as_str(), "enum_member");
}

#[test]
fn zit_mixin_and_its_method() {
    let result = extract_tree_sitter(
        "mixins.dart",
        "mixin LoggerMixin {\n  void log(String message) {}\n}\n",
        &DartExtractor,
    );
    assert_eq!(node(&result, "LoggerMixin").kind.as_str(), "class");
    assert_eq!(node(&result, "LoggerMixin::log").kind.as_str(), "method");
}

#[test]
fn zit_extension_type_and_getter_are_owned() {
    let result = extract_tree_sitter(
        "probe.dart",
        "extension type MetersT(double value) {\n  double get km => value / 1000;\n  void report() {\n    print(km);\n  }\n}\n",
        &DartExtractor,
    );
    assert_eq!(node(&result, "MetersT").kind.as_str(), "class");
    assert_eq!(node(&result, "MetersT::km").kind.as_str(), "method");
}

#[test]
fn zit_static_method_flag() {
    let result = extract_tree_sitter("utils.dart", "class Utils {\n  static void doWork() {}\n}\n", &DartExtractor);
    assert_eq!(node(&result, "Utils::doWork").is_static, Some(true));
}

#[test]
fn zit_top_level_visibility_follows_underscore() {
    let result = extract_tree_sitter(
        "helpers.dart",
        "void _privateHelper() {}\n\nvoid publicFunction() {}\n",
        &DartExtractor,
    );
    assert_eq!(node(&result, "_privateHelper").visibility, Some("private".parse().unwrap()));
    assert_eq!(node(&result, "publicFunction").visibility, Some("public".parse().unwrap()));
}

#[test]
fn zit_field_doc_does_not_leak_to_next_method() {
    let result = extract_tree_sitter("lib/counter.dart", "class Counter {\n  /// The cached value.\n  @JsonKey(name: 'value')\n  final int value;\n  @override\n  void afterField() {}\n}\n", &DartExtractor);
    assert_eq!(node(&result, "Counter::afterField").docstring, None);
}
