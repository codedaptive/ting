// codechi:test rit
//! Dart library visibility and ranking through the existing exact-name matcher.

use crate::name_match::{match_by_exact_name, ExactNameMemo};
use crate::rust::RustMemo;
use crate::driver::go::GoMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, Node, NodeKind, Visibility};

fn declaration(id: &str, name: &str, file: &str, kind: NodeKind) -> Node {
    node(id, kind, name, name, file, Language::Dart, 1)
}

fn target(
    files: &[(&str, &str)], nodes: &[Node], file: &str, line: u32, name: &str,
    kind: EdgeKind, language: Language,
) -> Option<String> {
    let mut ctx = MemoryContext::default();
    for (path, text) in files {
        ctx.add_file(path, text);
    }
    for n in nodes {
        let mut n = n.clone();
        n.language = language;
        ctx.add_node(n);
    }
    let source = files.iter().find(|(path, _)| *path == file).unwrap().1;
    let mut r = uref("caller", name, kind.into(), file, language, line);
    r.column = u32::try_from(source.lines().nth(usize::try_from(line - 1).unwrap()).unwrap().find(name).unwrap()).unwrap();
    match_by_exact_name(&r, &ctx, &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default())
        .map(|m| m.target_node_id)
}

const PACKAGE: (&str, &str) = ("pubspec.yaml", "name: example\n");

// Fork name-matcher.ts:14603, 5207; dart-libraries.ts:583-621, 747.
#[test]
fn part_call_selects_its_library_not_a_sibling() {
    let files = [PACKAGE, ("lib/async.dart", "part 'async.g.dart';\nvoid family() {}\n"),
        ("lib/async.g.dart", "part of 'async.dart';\nvoid run() { family(); }\n"),
        ("lib/annotated.dart", "void family() {}\n")];
    let nodes = [declaration("sibling", "family", "lib/annotated.dart", NodeKind::Function),
        declaration("own", "family", "lib/async.dart", NodeKind::Function)];
    assert_eq!(target(&files, &nodes[..1], "lib/async.g.dart", 2, "family", EdgeKind::Calls, Language::Kotlin).as_deref(), Some("sibling"));
    assert_eq!(target(&files, &nodes, "lib/async.g.dart", 2, "family", EdgeKind::Calls, Language::Dart).as_deref(), Some("own"));
}

// Fork name-matcher.ts:14603, 5207; dart-libraries.ts:747-754.
#[test]
fn unimported_top_level_function_is_refused() {
    let files = [PACKAGE, ("lib/main.dart", "void run() { family(); }\n"),
        ("lib/other.dart", "void family() {}\n")];
    let nodes = [declaration("other", "family", "lib/other.dart", NodeKind::Function)];
    assert_eq!(target(&files, &nodes, "lib/main.dart", 1, "family", EdgeKind::Calls, Language::Kotlin).as_deref(), Some("other"));
    assert_eq!(target(&files, &nodes, "lib/main.dart", 1, "family", EdgeKind::Calls, Language::Dart), None);
}

// Fork name-matcher.ts:14603; dart-libraries.ts:416-457, 516-542, 747-754.
#[test]
fn package_uri_import_keeps_its_function() {
    let files = [PACKAGE, ("lib/main.dart", "import 'package:example/tool.dart';\nvoid run() { family(); }\n"),
        ("lib/tool.dart", "void family() {}\n"), ("lib/other.dart", "void family() {}\n")];
    let nodes = [declaration("other", "family", "lib/other.dart", NodeKind::Function),
        declaration("imported", "family", "lib/tool.dart", NodeKind::Function)];
    assert_eq!(target(&files, &nodes[..1], "lib/main.dart", 2, "family", EdgeKind::Calls, Language::Kotlin).as_deref(), Some("other"));
    assert_eq!(target(&files, &nodes, "lib/main.dart", 2, "family", EdgeKind::Calls, Language::Dart).as_deref(), Some("imported"));
}

// Fork name-matcher.ts:14603; dart-libraries.ts:516-542, 747-754.
#[test]
fn relative_import_keeps_its_function() {
    let files = [PACKAGE, ("lib/main.dart", "import 'tool.dart';\nvoid run() { family(); }\n"),
        ("lib/tool.dart", "void family() {}\n"), ("lib/other.dart", "void family() {}\n")];
    let nodes = [declaration("other", "family", "lib/other.dart", NodeKind::Function),
        declaration("imported", "family", "lib/tool.dart", NodeKind::Function)];
    assert_eq!(target(&files, &nodes[..1], "lib/main.dart", 2, "family", EdgeKind::Calls, Language::Kotlin).as_deref(), Some("other"));
    assert_eq!(target(&files, &nodes, "lib/main.dart", 2, "family", EdgeKind::Calls, Language::Dart).as_deref(), Some("imported"));
}

// Fork name-matcher.ts:14603; dart-libraries.ts:46-56, 289-302, 632-675, 747-754.
#[test]
fn show_and_hide_filter_an_export_chain() {
    let files = [PACKAGE, ("lib/main.dart", "import 'barrel.dart' show family;\nvoid run() { family(); }\n"),
        ("lib/barrel.dart", "export 'hidden.dart' hide family;\nexport 'visible.dart' show family;\n"),
        ("lib/hidden.dart", "void family() {}\n"), ("lib/visible.dart", "void family() {}\n")];
    let nodes = [declaration("hidden", "family", "lib/hidden.dart", NodeKind::Function),
        declaration("visible", "family", "lib/visible.dart", NodeKind::Function)];
    assert_eq!(target(&files, &nodes[..1], "lib/main.dart", 2, "family", EdgeKind::Calls, Language::Kotlin).as_deref(), Some("hidden"));
    assert_eq!(target(&files, &nodes, "lib/main.dart", 2, "family", EdgeKind::Calls, Language::Dart).as_deref(), Some("visible"));
}

// Fork name-matcher.ts:14552-14553, 14603; dart-libraries.ts:747-754.
#[test]
fn type_reference_obeys_library_imports() {
    let files = [PACKAGE, ("lib/main.dart", "import 'visible.dart';\nReport value;\n"),
        ("lib/hidden.dart", "class Report {}\n"), ("lib/visible.dart", "class Report {}\n")];
    let nodes = [declaration("hidden", "Report", "lib/hidden.dart", NodeKind::Class),
        declaration("visible", "Report", "lib/visible.dart", NodeKind::Class)];
    assert_eq!(target(&files, &nodes[..1], "lib/main.dart", 2, "Report", EdgeKind::References, Language::Kotlin).as_deref(), Some("hidden"));
    assert_eq!(target(&files, &nodes, "lib/main.dart", 2, "Report", EdgeKind::References, Language::Dart).as_deref(), Some("visible"));
}

// Fork name-matcher.ts:14552-14553, 14603; dart-libraries.ts:747-754.
#[test]
fn extends_reference_obeys_library_imports() {
    let files = [PACKAGE, ("lib/main.dart", "import 'visible.dart';\nclass Child extends Report {}\n"),
        ("lib/hidden.dart", "class Report {}\n"), ("lib/visible.dart", "class Report {}\n")];
    let nodes = [declaration("hidden", "Report", "lib/hidden.dart", NodeKind::Class),
        declaration("visible", "Report", "lib/visible.dart", NodeKind::Class)];
    assert_eq!(target(&files, &nodes[..1], "lib/main.dart", 2, "Report", EdgeKind::Extends, Language::Kotlin).as_deref(), Some("hidden"));
    assert_eq!(target(&files, &nodes, "lib/main.dart", 2, "Report", EdgeKind::Extends, Language::Dart).as_deref(), Some("visible"));
}

// Fork name-matcher.ts:5235-5245, 14603; dart-libraries.ts:761-766.
#[test]
fn prefixed_type_only_sees_that_prefixs_exports() {
    let files = [PACKAGE, ("lib/main.dart", "import 'barrel.dart' as p;\nimport 'other.dart';\np.Report value;\n"),
        ("lib/barrel.dart", "export 'visible.dart' show Report;\n"),
        ("lib/other.dart", "class Report {}\n"), ("lib/visible.dart", "class Report {}\n")];
    let nodes = [declaration("other", "Report", "lib/other.dart", NodeKind::Class),
        declaration("prefixed", "Report", "lib/visible.dart", NodeKind::Class)];
    assert_eq!(target(&files, &nodes[..1], "lib/main.dart", 3, "Report", EdgeKind::References, Language::Kotlin).as_deref(), Some("other"));
    assert_eq!(target(&files, &nodes, "lib/main.dart", 3, "Report", EdgeKind::References, Language::Dart).as_deref(), Some("prefixed"));
}

// Fork name-matcher.ts:5224-5226, 14604; dart-libraries.ts:806-810.
#[test]
fn private_declaration_in_another_library_is_refused_even_on_a_chain() {
    let files = [PACKAGE, ("lib/main.dart", "void run() { obj._helper(); }\n"),
        ("lib/other.dart", "void _helper() {}\n")];
    let mut private = declaration("other", "_helper", "lib/other.dart", NodeKind::Function);
    private.visibility = Some(Visibility::Private);
    let nodes = [private];
    assert_eq!(target(&files, &nodes, "lib/main.dart", 1, "_helper", EdgeKind::Calls, Language::Kotlin).as_deref(), Some("other"));
    assert_eq!(target(&files, &nodes, "lib/main.dart", 1, "_helper", EdgeKind::Calls, Language::Dart), None);
}

// Fork name-matcher.ts:5224-5226, 14604; dart-libraries.ts:604-621, 806-810.
#[test]
fn private_declaration_in_a_part_of_the_same_library_is_kept() {
    let files = [PACKAGE, ("lib/main.dart", "part 'helper.dart';\nvoid run() { _helper(); }\n"),
        ("lib/helper.dart", "part of 'main.dart';\nvoid _helper() {}\n")];
    let mut private = declaration("part", "_helper", "lib/helper.dart", NodeKind::Function);
    private.visibility = Some(Visibility::Private);
    let nodes = [private];
    assert_eq!(target(&files, &nodes, "lib/main.dart", 2, "_helper", EdgeKind::Calls, Language::Kotlin).as_deref(), Some("part"));
    assert_eq!(target(&files, &nodes, "lib/main.dart", 2, "_helper", EdgeKind::Calls, Language::Dart).as_deref(), Some("part"));
}

// Fork name-matcher.ts:5253-5257, 14688; dart-libraries.ts:792-795.
#[test]
fn own_library_function_shadows_imported_namesake() {
    let files = [PACKAGE, ("lib/main.dart", "import 'other.dart';\npart 'own.dart';\nvoid run() { family(); }\n"),
        ("lib/own.dart", "part of 'main.dart';\nvoid family() {}\n"), ("lib/other.dart", "void family() {}\n")];
    let nodes = [declaration("imported", "family", "lib/other.dart", NodeKind::Function),
        declaration("own", "family", "lib/own.dart", NodeKind::Function)];
    assert_eq!(target(&files, &nodes[..1], "lib/main.dart", 3, "family", EdgeKind::Calls, Language::Kotlin).as_deref(), Some("imported"));
    assert_eq!(target(&files, &nodes, "lib/main.dart", 3, "family", EdgeKind::Calls, Language::Dart).as_deref(), Some("own"));
}

// Fork name-matcher.ts:5253-5257, 14689; dart-libraries.ts:792-795.
#[test]
fn own_library_type_shadows_imported_namesake() {
    let files = [PACKAGE, ("lib/main.dart", "import 'other.dart';\npart 'own.dart';\nReport value;\n"),
        ("lib/own.dart", "part of 'main.dart';\nclass Report {}\n"), ("lib/other.dart", "class Report {}\n")];
    let nodes = [declaration("imported", "Report", "lib/other.dart", NodeKind::Class),
        declaration("own", "Report", "lib/own.dart", NodeKind::Class)];
    assert_eq!(target(&files, &nodes[..1], "lib/main.dart", 3, "Report", EdgeKind::References, Language::Kotlin).as_deref(), Some("imported"));
    assert_eq!(target(&files, &nodes, "lib/main.dart", 3, "Report", EdgeKind::References, Language::Dart).as_deref(), Some("own"));
}

// Fork name-matcher.ts:5166-5171, 14688.
#[test]
fn subclass_override_beats_interface_member() {
    let files = [PACKAGE, ("lib/main.dart", "class Child implements Contract {\n  void run() { emit(); }\n  void emit() {}\n}\n"),
        ("lib/contract.dart", "abstract class Contract {\n  void emit();\n}\n")];
    let child = declaration("child", "Child", "lib/main.dart", NodeKind::Class);
    let interface = node("interface", NodeKind::Method, "emit", "Contract::emit", "lib/contract.dart", Language::Dart, 2);
    let override_node = node("override", NodeKind::Method, "emit", "Child::emit", "lib/main.dart", Language::Dart, 3);
    let nodes = [child, interface, override_node];
    assert_eq!(target(&files, &nodes[1..2], "lib/main.dart", 2, "emit", EdgeKind::Calls, Language::Kotlin).as_deref(), Some("interface"));
    assert_eq!(target(&files, &nodes, "lib/main.dart", 2, "emit", EdgeKind::Calls, Language::Dart).as_deref(), Some("override"));
}

// Fork name-matcher.ts:5166-5171, 14688: the nearer inherited implementation beats path proximity.
#[test]
fn nearer_inherited_member_beats_nearby_interface_declaration() {
    let files = [PACKAGE,
        ("lib/src/cubit.dart", "class Cubit extends BlocBase {\n  void run() { emit(); }\n}\n"),
        ("lib/base/bloc_base.dart", "class BlocBase implements Emittable {\n  void emit() {}\n}\n"),
        ("lib/src/emittable.dart", "abstract class Emittable {\n  void emit();\n}\n")];
    let nodes = [
        declaration("cubit", "Cubit", "lib/src/cubit.dart", NodeKind::Class),
        declaration("base", "BlocBase", "lib/base/bloc_base.dart", NodeKind::Class),
        node("interface", NodeKind::Method, "emit", "Emittable::emit", "lib/src/emittable.dart", Language::Dart, 2),
        node("implementation", NodeKind::Method, "emit", "BlocBase::emit", "lib/base/bloc_base.dart", Language::Dart, 2),
    ];
    assert_eq!(target(&files, &nodes, "lib/src/cubit.dart", 2, "emit", EdgeKind::Calls, Language::Kotlin).as_deref(), Some("interface"));
    assert_eq!(target(&files, &nodes, "lib/src/cubit.dart", 2, "emit", EdgeKind::Calls, Language::Dart).as_deref(), Some("implementation"));
}

/// dart-lang/path's `lib/path.dart` head: a header comment, an unnamed `library;`, then imports and an export with
/// `hide`; it declares the top-level `join` the package's tests call bare.
const PATH_LIBRARY: &str = "// Copyright (c) 2012, the Dart project authors.\n\n/// A comprehensive library.\n///\n\
    ///     import 'package:path/path.dart' as p;\nlibrary;\n\nimport 'src/context.dart';\nimport 'src/style.dart';\n\n\
    export 'src/context.dart' hide createInternal;\nexport 'src/style.dart';\n\nString join(String a, String b) => a;\n";

// Fork name-matcher.ts:14603, 5207; dart-libraries.ts:251-258 (`library;`), 517-537 (root package), 747-754:
// dart-lang/path's test/path_map_test.dart calls the `join` lib/path.dart declares, through `package:path/path.dart`.
#[test]
fn dart_root_package_import_of_an_unnamed_library_keeps_its_function() {
    let files = [("pubspec.yaml", "name: path\n"), ("lib/path.dart", PATH_LIBRARY),
        ("lib/src/context.dart", "class Context {\n  String join(String a, String b) => a;\n}\n"),
        ("lib/src/style.dart", "class Style {}\n"),
        ("test/path_map_test.dart", "import 'package:path/path.dart';\nimport 'package:test/test.dart';\n\nvoid main() {\n  map[join('foo', 'bar')] = 1;\n}\n")];
    let nodes = [node("method", NodeKind::Method, "join", "Context::join", "lib/src/context.dart", Language::Dart, 2),
        node("function", NodeKind::Function, "join", "join", "lib/path.dart", Language::Dart, 14)];
    assert_eq!(target(&files, &nodes, "test/path_map_test.dart", 5, "join", EdgeKind::Calls, Language::Dart).as_deref(), Some("function"));
}

// Guard: fork name-matcher.ts:14603; dart-libraries.ts:22-25, 684-688, 747-751.
#[test]
fn no_pubspec_leaves_unknown_library_visible() {
    let files = [("lib/main.dart", "void run() { family(); }\n"), ("lib/other.dart", "void family() {}\n")];
    let nodes = [declaration("other", "family", "lib/other.dart", NodeKind::Function)];
    assert_eq!(target(&files, &nodes, "lib/main.dart", 1, "family", EdgeKind::Calls, Language::Kotlin).as_deref(), Some("other"));
    assert_eq!(target(&files, &nodes, "lib/main.dart", 1, "family", EdgeKind::Calls, Language::Dart).as_deref(), Some("other"));
}
