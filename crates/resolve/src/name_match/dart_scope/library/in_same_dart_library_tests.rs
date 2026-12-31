// codechi:test rit
//! Fork `dart-libraries.ts:792-796`: `inSameDartLibrary`.

use super::in_same_dart_library::in_same_dart_library;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;

fn same(files: &[(&str, &str)], decl: &str) -> bool {
    let mut ctx = MemoryContext::default();
    for (path, text) in files {
        ctx.add_file(path, text);
    }
    in_same_dart_library("lib/main.dart", decl, &ctx, &ExactNameMemo::default())
}

#[test]
fn dart_a_part_is_in_its_librarys_library() {
    let files = [("pubspec.yaml", "name: app\n"), ("lib/main.dart", "part 'p.dart';\n"), ("lib/p.dart", "part of 'main.dart';\n")];
    assert!(same(&files, "lib/p.dart"));
    assert!(!same(&files, "lib/other.dart"));
}

#[test]
fn dart_an_unknown_library_holds_only_the_file_itself() {
    assert!(!same(&[("lib/main.dart", "part 'p.dart';\n")], "lib/p.dart"));
    assert!(same(&[], "lib/main.dart"));
}
