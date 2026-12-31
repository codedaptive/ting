// codechi:test rit
// Dart walker cases from the fork at 4fdda779. They run the whole walker, so they are integration tests.
use super::DartExtractor;
use crate::tree_sitter::extract_tree_sitter;
use ::shared::{ExtractionResult, Node};

mod integration {
    use super::*;

    fn node<'a>(result: &'a ExtractionResult, name: &str) -> &'a Node {
        result.nodes.iter().find(|n| n.qualified_name == name)
            .unwrap_or_else(|| panic!("missing {name}: {:?}", result.nodes))
    }

    // __tests__/extraction.test.ts:2758
    #[test]
    fn zit_class_and_private_method_visibility() {
        let result = extract_tree_sitter("service.dart", "class UserService {\n  void _privateMethod() {}\n}\n", &DartExtractor);
        assert_eq!(node(&result, "UserService").kind.as_str(), "class");
        assert_eq!(node(&result, "UserService").visibility, Some("public".parse().unwrap()));
        assert_eq!(node(&result, "UserService::_privateMethod").visibility, Some("private".parse().unwrap()));
    }

    // __tests__/extraction.test.ts:2758
    #[test]
    fn zit_async_method_includes_its_body() {
        let result = extract_tree_sitter("service.dart", "class UserService {\n  Future<User> findById(String id) async {\n    return await _db.query(id);\n  }\n}\n", &DartExtractor);
        let method = node(&result, "UserService::findById");
        assert_eq!(method.kind.as_str(), "method");
        assert_eq!(method.is_async, Some(true));
        assert!(method.end_line > method.start_line);
    }

    // __tests__/extraction.test.ts:2794
    #[test]
    fn zit_top_level_function_is_a_dart_function() {
        let result = extract_tree_sitter("utils.dart", "void topLevelFunction(String name) {\n  print(name);\n}\n", &DartExtractor);
        let function = node(&result, "topLevelFunction");
        assert_eq!(function.kind.as_str(), "function");
        assert_eq!(function.language.as_str(), "dart");
    }

    // __tests__/extraction.test.ts:2808
    #[test]
    fn zit_enum_declaration() {
        let result = extract_tree_sitter("models.dart", "enum Status { active, inactive, pending }\n", &DartExtractor);
        assert_eq!(node(&result, "Status").kind.as_str(), "enum");
    }

    // __tests__/dart-annotation-targets.test.ts:161
    #[test]
    fn zit_enum_value_is_an_enum_member() {
        let result = extract_tree_sitter("annotations.dart", "enum Retry { never, always }\n", &DartExtractor);
        assert_eq!(node(&result, "Retry::always").kind.as_str(), "enum_member");
    }

    // __tests__/extraction.test.ts:2819
    #[test]
    fn zit_mixin_and_its_method() {
        let result = extract_tree_sitter("mixins.dart", "mixin LoggerMixin {\n  void log(String message) {}\n}\n", &DartExtractor);
        assert_eq!(node(&result, "LoggerMixin").kind.as_str(), "class");
        assert_eq!(node(&result, "LoggerMixin::log").kind.as_str(), "method");
    }

    // __tests__/extraction.test.ts:2836
    #[test]
    fn zit_named_extension_is_a_class() {
        let result = extract_tree_sitter("extensions.dart", "extension StringExt on String {\n  bool get isBlank => trim().isEmpty;\n}\n", &DartExtractor);
        assert_eq!(node(&result, "StringExt").kind.as_str(), "class");
    }

    // __tests__/dart-extension-type.test.ts:38
    #[test]
    fn zit_extension_type_and_getter_are_owned() {
        let result = extract_tree_sitter("probe.dart", "extension type MetersT(double value) {\n  double get km => value / 1000;\n  void report() {\n    print(km);\n  }\n}\n", &DartExtractor);
        assert_eq!(node(&result, "MetersT").kind.as_str(), "class");
        assert_eq!(node(&result, "MetersT::km").kind.as_str(), "method");
    }

    // __tests__/dart-extension-type.test.ts:48
    #[test]
    fn zit_method_after_getter_keeps_its_body() {
        let result = extract_tree_sitter("probe.dart", "extension type MetersT(double value) {\n  double get km => value / 1000;\n  void report() {\n    print(km);\n  }\n}\n", &DartExtractor);
        let report = node(&result, "MetersT::report");
        assert!(report.end_line > report.start_line);
    }

    // __tests__/extraction.test.ts:2849
    #[test]
    fn zit_static_method_flag() {
        let result = extract_tree_sitter("utils.dart", "class Utils {\n  static void doWork() {}\n}\n", &DartExtractor);
        assert_eq!(node(&result, "Utils::doWork").is_static, Some(true));
    }

    // __tests__/extraction.test.ts:2863
    #[test]
    fn zit_async_top_level_function_flag() {
        let result = extract_tree_sitter("api.dart", "Future<String> fetchData() async {\n  return await http.get('/data');\n}\n", &DartExtractor);
        assert_eq!(node(&result, "fetchData").is_async, Some(true));
    }

    // __tests__/extraction.test.ts:2877
    #[test]
    fn zit_top_level_visibility_follows_underscore() {
        let result = extract_tree_sitter("helpers.dart", "void _privateHelper() {}\n\nvoid publicFunction() {}\n", &DartExtractor);
        assert_eq!(node(&result, "_privateHelper").visibility, Some("private".parse().unwrap()));
        assert_eq!(node(&result, "publicFunction").visibility, Some("public".parse().unwrap()));
    }

    // __tests__/dart-const-constructors.test.ts:222
    #[test]
    fn zit_named_const_constructor_is_a_method_with_signature_and_return_type() {
        let result = extract_tree_sitter("lib/bloc_provider.dart", "class BlocProvider<T> {\n  const BlocProvider.value({required T value}) : this._(value: value);\n  const BlocProvider._({T? value});\n}\n", &DartExtractor);
        let value = node(&result, "BlocProvider::value");
        assert_eq!(value.kind.as_str(), "method");
        assert_eq!(value.return_type.as_deref(), Some("BlocProvider"));
        assert_eq!(value.signature.as_deref(), Some("({required T value})"));
        assert_eq!(node(&result, "BlocProvider::_").kind.as_str(), "method");
    }

    // __tests__/dart-const-constructors.test.ts:232
    #[test]
    fn zit_named_factory_is_indexed_but_unnamed_factory_is_not() {
        let result = extract_tree_sitter("lib/new_car_state.dart", "class NewCarState {\n  const factory NewCarState.loading() = _Loading;\n  const factory NewCarState() = _Loading.named;\n}\n", &DartExtractor);
        assert_eq!(node(&result, "NewCarState::loading").signature.as_deref(), Some("()"));
        assert!(!result.nodes.iter().any(|n| n.qualified_name == "NewCarState::NewCarState"));
        assert!(!result.nodes.iter().any(|n| n.qualified_name == "NewCarState::named"));
    }

    // __tests__/dart-bodiless-member-docs.test.ts:118
    #[test]
    fn zit_bodiless_method_and_constructor_keep_docs() {
        let result = extract_tree_sitter("lib/user.dart", "abstract class Repository {\n  /// Loads the user with [id].\n  Future<User> load(String id);\n}\nclass User {\n  /// Creates a user from its parts.\n  User.parts(this.name) : id = 0;\n}\n", &DartExtractor);
        assert_eq!(node(&result, "Repository::load").docstring.as_deref(), Some("Loads the user with [id]."));
        assert_eq!(node(&result, "User::parts").docstring.as_deref(), Some("Creates a user from its parts."));
    }

    // __tests__/fixtures/kernel-parity/TortureDeclarationDocs.dart:19
    #[test]
    fn zit_bodiless_setter_mints_no_node() {
        let result = extract_tree_sitter("declaration.dart", "abstract class Repository {\n  /// Abstract setter doc (no node).\n  set size(int v);\n}\n", &DartExtractor);
        assert!(!result.nodes.iter().any(|n| n.name == "size"));
    }

    // __tests__/dart-annotated-member-docs.test.ts:199
    #[test]
    fn zit_annotated_function_keeps_dartdoc() {
        let result = extract_tree_sitter("lib/counter.dart", "/// Runs at startup.\n@pragma('vm:entry-point')\nvoid main() {}\n", &DartExtractor);
        assert_eq!(node(&result, "main").docstring.as_deref(), Some("Runs at startup."));
    }

    // __tests__/dart-annotated-member-docs.test.ts:206
    #[test]
    fn zit_annotated_member_keeps_multiline_dartdoc() {
        let result = extract_tree_sitter("lib/counter.dart", "class Counter {\n  /// Releases resources.\n  ///\n  /// Call it once.\n  @protected\n  @mustCallSuper\n  void dispose() {}\n}\n", &DartExtractor);
        assert_eq!(node(&result, "Counter::dispose").docstring.as_deref(), Some("Releases resources.\n\nCall it once."));
    }

    // __tests__/dart-annotated-member-docs.test.ts:239
    #[test]
    fn zit_stacked_annotations_decorate_the_member() {
        let result = extract_tree_sitter("lib/counter.dart", "class Counter {\n  @protected\n  @mustCallSuper\n  void dispose() {}\n}\n", &DartExtractor);
        let id = &node(&result, "Counter::dispose").id;
        let mut names: Vec<_> = result.unresolved_references.iter().filter(|r| &r.from_node_id == id && r.reference_kind.as_str() == "decorates").map(|r| r.reference_name.as_str()).collect();
        names.sort();
        assert_eq!(names, ["mustCallSuper", "protected"]);
    }

    // __tests__/dart-annotated-member-docs.test.ts:222
    #[test]
    fn zit_field_doc_does_not_leak_to_next_method() {
        let result = extract_tree_sitter("lib/counter.dart", "class Counter {\n  /// The cached value.\n  @JsonKey(name: 'value')\n  final int value;\n  @override\n  void afterField() {}\n}\n", &DartExtractor);
        assert_eq!(node(&result, "Counter::afterField").docstring, None);
    }

    // __tests__/dart-annotation-comments.test.ts:135
    #[test]
    fn zit_comments_between_stacked_annotations_do_not_hide_them() {
        let result = extract_tree_sitter("lib/counter.dart", "@a\n// one\n@b\n/** two */\n@c\nvoid stacked() {}\n", &DartExtractor);
        let id = &node(&result, "stacked").id;
        let names: Vec<_> = result.unresolved_references.iter().filter(|r| &r.from_node_id == id && r.reference_kind.as_str() == "decorates").map(|r| r.reference_name.as_str()).collect();
        assert_eq!(names, ["c", "b", "a"]);
    }

    // __tests__/kernel-dart-parity.test.ts:166
    #[test]
    fn zit_export_directive_mints_an_import_and_unresolved_uri() {
        let result = extract_tree_sitter("packages/riverpod/lib/riverpod.dart", "export 'src/core/foundation.dart';\n", &DartExtractor);
        assert!(result.nodes.iter().any(|n| n.kind.as_str() == "import" && n.name == "src/core/foundation.dart"));
        assert!(result.unresolved_references.iter().any(|r| r.reference_kind.as_str() == "imports" && r.reference_name == "src/core/foundation.dart"));
    }

    // __tests__/extraction.test.ts:5210
    #[test]
    fn zit_import_node_keeps_uri_and_signature() {
        let result = extract_tree_sitter("main.dart", "import 'dart:async';", &DartExtractor);
        let import = result.nodes.iter().find(|n| n.kind.as_str() == "import").unwrap();
        assert_eq!(import.name, "dart:async");
        assert_eq!(import.signature.as_deref(), Some("import 'dart:async';"));
    }

    // __tests__/extraction.test.ts:5220
    #[test]
    fn zit_package_import_node_keeps_uri() {
        let result = extract_tree_sitter("app.dart", "import 'package:flutter/material.dart';", &DartExtractor);
        let import = result.nodes.iter().find(|n| n.kind.as_str() == "import").unwrap();
        assert_eq!(import.name, "package:flutter/material.dart");
    }

    // __tests__/extraction.test.ts:5229
    #[test]
    fn zit_aliased_import_keeps_uri_and_alias() {
        let result = extract_tree_sitter("api.dart", "import 'package:http/http.dart' as http;", &DartExtractor);
        let import = result.nodes.iter().find(|n| n.kind.as_str() == "import").unwrap();
        assert_eq!(import.name, "package:http/http.dart");
        assert!(import.signature.as_deref().unwrap().contains("as http"));
    }

    // __tests__/extraction.test.ts:5239
    #[test]
    fn zit_multiple_imports_have_distinct_nodes() {
        let result = extract_tree_sitter("main.dart", "import 'dart:async';\nimport 'dart:convert';\nimport 'package:flutter/material.dart';\n", &DartExtractor);
        let mut names: Vec<_> = result.nodes.iter().filter(|n| n.kind.as_str() == "import").map(|n| n.name.as_str()).collect();
        names.sort();
        assert_eq!(names, ["dart:async", "dart:convert", "package:flutter/material.dart"]);
    }

    // __tests__/extraction.test.ts:5256
    #[test]
    fn zit_relative_import_node_keeps_uri() {
        let result = extract_tree_sitter("lib/main.dart", "import '../utils/helpers.dart';", &DartExtractor);
        let import = result.nodes.iter().find(|n| n.kind.as_str() == "import").unwrap();
        assert_eq!(import.name, "../utils/helpers.dart");
    }

    // __tests__/dart-part-directives.test.ts:146
    #[test]
    fn zit_part_directive_is_an_import_node() {
        let result = extract_tree_sitter("lib/src/framework.dart", "part 'core/element.dart';\npart \"core/container.dart\";\n", &DartExtractor);
        let mut imports: Vec<_> = result.nodes.iter().filter(|n| n.kind.as_str() == "import").map(|n| (n.name.as_str(), n.signature.as_deref())).collect();
        imports.sort();
        assert_eq!(imports, [("core/container.dart", Some("part \"core/container.dart\";")), ("core/element.dart", Some("part 'core/element.dart';"))]);
    }

    // __tests__/dart-part-directives.test.ts:167
    #[test]
    fn zit_part_of_records_no_import() {
        let result = extract_tree_sitter("lib/src/core/element.dart", "part of '../framework.dart';\n\nclass Element {}\n", &DartExtractor);
        assert!(!result.nodes.iter().any(|n| n.kind.as_str() == "import"));
        assert!(!result.unresolved_references.iter().any(|r| r.reference_kind.as_str() == "imports"));
    }

    // __tests__/dart-import-uris.test.ts:179
    #[test]
    fn zit_external_import_uris_are_unresolved() {
        let result = extract_tree_sitter("packages/riverpod/lib/src/core/container.dart", "import 'dart:async';\n\nimport 'package:meta/meta.dart';\n", &DartExtractor);
        let mut refs: Vec<_> = result.unresolved_references.iter().filter(|r| r.reference_kind.as_str() == "imports").map(|r| r.reference_name.as_str()).collect();
        refs.sort();
        assert_eq!(refs, ["dart:async", "package:meta/meta.dart"]);
    }

    // __tests__/dart-typedef-refs.test.ts:134
    #[test]
    fn zit_legacy_typedef_is_named_for_alias_not_return_type() {
        let result = extract_tree_sitter("lib/typedefs.dart", "typedef Report LegacyMaker(int n);\n", &DartExtractor);
        assert_eq!(node(&result, "LegacyMaker").kind.as_str(), "type_alias");
        assert!(!result.nodes.iter().any(|n| n.kind.as_str() == "type_alias" && n.name == "Report"));
    }

    // __tests__/dart-typedef-refs.test.ts:163
    #[test]
    fn zit_typedef_references_aliased_types_not_type_parameters() {
        let result = extract_tree_sitter("lib/typedefs.dart", "typedef Mapper<T> = T Function(Report r);\ntypedef Reports = List<Report>;\n", &DartExtractor);
        let mapper = &node(&result, "Mapper").id;
        let reports = &node(&result, "Reports").id;
        let mut refs: Vec<_> = result.unresolved_references.iter().filter(|r| r.reference_kind.as_str() == "references" && (&r.from_node_id == mapper || &r.from_node_id == reports)).map(|r| (if &r.from_node_id == mapper { "Mapper" } else { "Reports" }, r.reference_name.as_str())).collect();
        refs.sort();
        assert_eq!(refs, [("Mapper", "Report"), ("Reports", "List"), ("Reports", "Report")]);
    }

    // __tests__/dart-generic-calls.test.ts:68
    #[test]
    fn zit_generic_calls_and_comparisons_have_fork_reference_positions() {
        let source = "int g(Ref ref) => ref.read<int>(1);\n\nvoid f(Ref ref) {\n  final a = ref.watch<int>(p);\n  ref.read<Repo>(repoProvider);\n  print(ref.watch<int>(p) + 1);\n  final b = a < B > (c);\n  final d = a<b>(c);\n}\n";
        let result = extract_tree_sitter("lib/providers.dart", source, &DartExtractor);
        let mut refs: Vec<_> = result.unresolved_references.iter().filter(|r| matches!(r.reference_kind.as_str(), "calls" | "references")).map(|r| {
            let owner = result.nodes.iter().find(|n| n.id == r.from_node_id).unwrap();
            format!("{} {} {} {}:{}", owner.name, r.reference_kind.as_str(), r.reference_name, r.line, r.column)
        }).collect();
        refs.sort();
        assert_eq!(refs, ["f calls print 6:7", "f calls ref.read 5:10", "f calls ref.watch 4:21", "f calls ref.watch 6:17", "f references Ref 3:7", "f references Repo 5:11", "g calls ref.read 1:26", "g references Ref 1:6"]);
    }

    // __tests__/dart-annotation-targets.test.ts:154
    #[test]
    fn zit_static_constant_is_owned_by_class() {
        let result = extract_tree_sitter("counter.dart", "class Todos {\n  static const marker = Riverpod();\n}\n", &DartExtractor);
        assert_eq!(node(&result, "Todos::marker").kind.as_str(), "constant");
    }

    // __tests__/dart-annotation-targets.test.ts:156
    #[test]
    fn zit_top_level_constant_is_extracted() {
        let result = extract_tree_sitter("annotations.dart", "const riverpod = Riverpod();\n", &DartExtractor);
        assert_eq!(node(&result, "riverpod").kind.as_str(), "constant");
    }
}
