//! `DartFileScopes`: the parameters and locals one Dart file binds.

use std::collections::HashMap;

use resolve_dart_blocks::Scope;

/// One Dart file's bindings (fork `DartFileScopes`, `dart-local-scope.ts:37-41`): the byte offset each line starts
/// at, and for each name the scopes it is bound in.
#[derive(Debug, Default)]
pub struct DartFileScopes {
    pub line_starts: Vec<usize>,
    pub names: HashMap<String, Vec<Scope>>,
}
