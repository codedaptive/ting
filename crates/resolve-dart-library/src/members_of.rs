//! `members_of`: a Dart library's files.

use std::collections::VecDeque;
use std::sync::Arc;

use crate::directives_of::directives_of;
use resolve_dart_packages::LibraryCx;
use resolve_dart_packages::resolve_dart_uri;

/// The walk stops reading files' parts once it holds this many (fork `dart-libraries.ts:610`).
const MEMBER_CAP: usize = 1000;

/// A library's files: the library, then its parts and theirs, breadth first (fork `membersOf`,
/// `dart-libraries.ts:605-622`).
pub(crate) fn members_of(library: &str, cx: &mut LibraryCx<'_>) -> Arc<Vec<String>> {
    if let Some(known) = cx.memo.members.get(library) {
        return known.clone();
    }
    let mut files = vec![library.to_owned()];
    let mut queue = VecDeque::from([library.to_owned()]);
    while files.len() < MEMBER_CAP {
        let Some(file) = queue.pop_front() else {
            break;
        };
        let parts = directives_of(&file, cx).map(|d| d.parts.clone()).unwrap_or_default();
        for part in parts.iter().flat_map(|uri| resolve_dart_uri(&file, uri, cx)) {
            if !files.contains(&part) {
                files.push(part.clone());
                queue.push_back(part);
            }
        }
    }
    let files = Arc::new(files);
    cx.memo.members.insert(library.to_owned(), files.clone());
    files
}
