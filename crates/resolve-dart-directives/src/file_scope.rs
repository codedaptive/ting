//! `FileScope`: what a Dart file's library is made of.

use std::collections::HashSet;

/// The library files and the importing files of one Dart file (fork `FileScope`, `dart-libraries.ts:347-356`, its
/// `own` and `importers`). The fork's lazily read `imported` and `visible` are kept beside it in `DartLibraries`.
#[derive(Debug)]
pub struct FileScope {
    /// The library's files: the library, its parts, and the file itself.
    pub own: HashSet<String>,
    /// The files whose imports apply here: the file, and for a part each file up to its library.
    pub importers: Vec<String>,
}
