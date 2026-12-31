// codechi:test rit
//! Fork `dart-libraries.ts:806-811`: `dartPrivateVisible`.

use super::dart_private_visible::dart_private_visible;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;

fn visible(files: &[(&str, &str)], decl: &str) -> bool {
    let mut ctx = MemoryContext::default();
    for (path, text) in files {
        ctx.add_file(path, text);
    }
    dart_private_visible("lib/main.dart", decl, &ctx, &ExactNameMemo::default())
}

#[test]
fn dart_a_part_shares_privates_without_a_pubspec() {
    let files = [("lib/main.dart", "part 'p.dart';\n"), ("lib/p.dart", "part of 'main.dart';\n")];
    assert!(visible(&files, "lib/p.dart"));
    assert!(!visible(&files, "lib/other.dart"));
}

#[test]
fn dart_an_unknown_library_sees_no_other_files_privates() {
    assert!(!visible(&[], "lib/other.dart"));
}
