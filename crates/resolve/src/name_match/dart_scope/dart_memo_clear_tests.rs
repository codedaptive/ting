// codechi:test rit
//! `DartMemo::clear` forgets the Dart library model, each file's local scopes and the chain-link typing's memos, so
//! all are worked out again from the files as they are now.

use std::sync::Arc;

use super::chain_text;
use super::dart_memo::DartMemo;
use super::library::in_same_dart_library;
use super::local_scope::DartFileScopes;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;

/// A package whose `lib/main.dart` holds `lib/p.dart` as a part.
fn library_with_part() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file("pubspec.yaml", "name: app\n");
    ctx.add_file("lib/main.dart", "part 'p.dart';\n");
    ctx.add_file("lib/p.dart", "part of 'main.dart';\n");
    ctx
}

// Fork 4fdda779 dart-local-scope.ts:46-48 (`clearDartLocalScopeMemos`): clearing drops every file's local scopes.
#[test]
fn zut_dart_memo_clear_drops_local_scopes() {
    let memo = DartMemo::default();
    let mut scopes = memo.local_scopes.lock().unwrap();
    scopes.insert("lib/a.dart".to_owned(), Some(Arc::new(DartFileScopes::default())));
    scopes.insert("lib/missing.dart".to_owned(), None);
    drop(scopes);
    memo.clear();
    assert!(memo.local_scopes.lock().unwrap().is_empty());
}

mod integration {
    use super::*;

    // Fork 4fdda779 name-matcher.ts:22577.
    #[test]
    fn zit_dart_memo_clear_forgets_cached_chain_code() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("lib/a.dart", "first();\n");
        let memo = ExactNameMemo::default();
        assert_eq!(super::chain_text::dart_code_of("lib/a.dart", &ctx, &memo).unwrap().text, "first();\n");

        ctx.add_file("lib/a.dart", "second();\n");
        memo.files.lock().unwrap().clear();
        assert_eq!(super::chain_text::dart_code_of("lib/a.dart", &ctx, &memo).unwrap().text, "first();\n");

        memo.dart.clear();
        assert_eq!(super::chain_text::dart_code_of("lib/a.dart", &ctx, &memo).unwrap().text, "second();\n");
    }

    // Fork 4fdda779 dart-libraries.ts:398-400 (`clearDartLibraryMemos`), 792-796 (`inSameDartLibrary`).
    #[test]
    fn zit_dart_memo_keeps_libraries_until_cleared() {
        let mut ctx = library_with_part();
        let memo = ExactNameMemo::default();
        assert!(in_same_dart_library("lib/main.dart", "lib/p.dart", &ctx, &memo));
        ctx.add_file("lib/main.dart", "void main() {}\n");
        memo.files.lock().unwrap().clear();
        assert!(in_same_dart_library("lib/main.dart", "lib/p.dart", &ctx, &memo));
        memo.files.lock().unwrap().clear();
        memo.dart.clear();
        assert!(!in_same_dart_library("lib/main.dart", "lib/p.dart", &ctx, &memo));
    }
}
