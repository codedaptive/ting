//! `DartMemo`: Dart's scope evidence, kept in `ExactNameMemo`.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use resolve_dart_chain_text::DartChainMemo;
use resolve_dart_directives::DartLibraries;
use resolve_dart_bindings::DartFileScopes;

/// The memos of Dart's library-visibility filters and ranking (fork `dart-libraries.ts` `Memo` at 4fdda779): each
/// file's directives, the pub packages, their `path:` dependencies, library names, each file's library, parts,
/// exports, scope and imports. The library model locks them for one question at a time. Beside them, each file's
/// parameter and local scopes (`local_scope`), and the chain-link typing's memos (`chain`). `clear` drops them all.
#[derive(Debug, Default)]
pub struct DartMemo {
    pub libraries: Mutex<DartLibraries>,
    /// Per file: the parameters and locals it binds, `None` for a file that cannot be read (fork
    /// `dart-local-scope.ts` `memos`, `:43`).
    pub local_scopes: Mutex<HashMap<String, Option<Arc<DartFileScopes>>>>,
    /// The chain-link typing's memos: each file's blanked code, name uses, return types, lineages, extension owners,
    /// getters and setters (fork `name-matcher.ts` at 4fdda779). A holder never keeps the lock across a call that
    /// may take it again.
    pub chain: Mutex<DartChainMemo>,
}
