//! `read_scopes`: every parameter, loop variable and local a Dart file binds.

use std::collections::HashMap;

use crate::bind_locals::bind_locals;
use crate::bind_parameters::bind_parameters;
use resolve_dart_lexer::blank_dart_literals;
use resolve_dart_lexer::blank_type_arguments;
use crate::dart_file_scopes::DartFileScopes;
use resolve_dart_lexer::is_dart_reserved;
use crate::match_brackets::match_brackets;
use resolve_dart_blocks::Scope;

/// Every parameter, loop variable and local a Dart file binds, with its scope (fork `readScopes`,
/// `dart-local-scope.ts:122-139`), read from the source with its literals, comments and type arguments blanked. `_`
/// and reserved words bind nothing. Offsets are bytes of `source`.
pub fn read_scopes(source: &str) -> DartFileScopes {
    let line_starts = std::iter::once(0).chain(source.match_indices('\n').map(|(at, _)| at + 1)).collect();
    let code = blank_type_arguments(&blank_dart_literals(source));
    let brackets = match_brackets(&code);
    let mut names: HashMap<String, Vec<Scope>> = HashMap::new();
    let mut bind = |name: &[u8], start: usize, end: usize, function: bool| {
        if name == b"_" || is_dart_reserved(name) {
            return;
        }
        let scope = Scope { start, end, function };
        names.entry(String::from_utf8_lossy(name).into_owned()).or_default().push(scope);
    };
    let parameter_lists = bind_parameters(&code, &brackets, &mut bind);
    bind_locals(&code, &brackets, &parameter_lists, &mut bind);
    DartFileScopes { line_starts, names }
}
