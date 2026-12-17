// codechi:test rit
//! Fork `dart-libraries.ts:747-754`: `dartLibrarySees`.

use super::dart_library_sees::dart_library_sees;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;

fn sees(files: &[(&str, &str)], decl: &str, name: &str) -> bool {
    let mut ctx = MemoryContext::default();
    for (path, text) in files {
        ctx.add_file(path, text);
    }
    dart_library_sees("lib/main.dart", decl, name, &ctx, &ExactNameMemo::default())
}

#[test]
fn dart_an_import_brings_in_public_names_only() {
    let files = [("pubspec.yaml", "name: app\n"), ("lib/main.dart", "import 'tool.dart';\n"), ("lib/tool.dart", "")];
    assert!(sees(&files, "lib/tool.dart", "run"));
    assert!(!sees(&files, "lib/tool.dart", "_run"));
    assert!(!sees(&files, "lib/other.dart", "run"));
}

// dart-lang/path: an unnamed `library;` after a header comment, imported by `package:` URI from a root package.
#[test]
fn dart_a_root_package_uri_reaches_an_unnamed_library() {
    let library = "// Copyright.\n\n/// Doc.\nlibrary;\n\nimport 'src/context.dart';\n\
                   export 'src/context.dart' hide createInternal;\n\nString join(String a, String b) => a;\n";
    let mut ctx = MemoryContext::default();
    ctx.add_file("pubspec.yaml", "name: path\n");
    ctx.add_file("lib/path.dart", library);
    ctx.add_file("lib/src/context.dart", "class Context {}\n");
    ctx.add_file("test/path_map_test.dart", "import 'package:path/path.dart';\n");
    let memo = ExactNameMemo::default();
    assert!(dart_library_sees("test/path_map_test.dart", "lib/path.dart", "join", &ctx, &memo));
    assert!(dart_library_sees("test/path_map_test.dart", "lib/src/context.dart", "Context", &ctx, &memo));
    assert!(!dart_library_sees("test/path_map_test.dart", "lib/src/context.dart", "createInternal", &ctx, &memo));
}

#[test]
fn dart_an_unknown_library_sees_everything() {
    assert!(sees(&[("lib/main.dart", "")], "lib/other.dart", "run"));
}
