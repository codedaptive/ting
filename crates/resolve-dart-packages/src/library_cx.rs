//! `LibraryCx`: what the Dart library model reads and where it keeps it.

use resolve_dart_directives::DartLibraries;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;

/// The context, the resolver's file reads (`files.file`, one read per path), and the library model's memos, locked
/// for one question (`LibraryCx::with`).
pub struct LibraryCx<'a> {
    pub ctx: &'a dyn ResolutionContext,
    pub files: &'a ExactNameMemo,
    pub memo: &'a mut DartLibraries,
}
