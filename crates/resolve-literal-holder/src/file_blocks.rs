//! `file_blocks`: a file's block index, blanked and indexed once while its text stays the same (fork
//! name-matcher.ts:15923).

use crate::js_block_index::JsBlockIndex;
use ::strip_comments_strings::blank_string_contents;
use ::strip_comments_languages::{strip_comments_for_regex, CommentLang};
use std::cell::RefCell;
use std::rc::Rc;

/// Files whose block index one thread keeps; past it the least recently used file is evicted. Only a holder in the
/// reference's own file is asked for (`match_object_path_member`), and a resolver thread meets references in row-id
/// order, a file's together: extraction writes a file's references at once, and `plan_chunks` keeps each file's run in
/// one chunk unless it is longer than a chunk. So the repeats come from the file being resolved now, and a few recent
/// files cover them, while the memo holds at most this many sources and indexes.
const FILE_BLOCKS_CAPACITY: usize = 16;

/// The block index of `source`, the text of `path` read just now, with comments and string contents blanked (fork
/// `jsBlockIndex`, kept per context in name-matcher.ts:15923). This thread keeps the last `FILE_BLOCKS_CAPACITY`
/// files' indexes, most recent first, each with the path and the exact text it was built from. A hit needs both to
/// match, so the index is always the one `source` itself gives: a file whose text has changed misses, its old entry
/// is replaced, and no cache clear has to reach this memo.
pub(crate) fn file_blocks(path: &str, source: &str) -> Rc<JsBlockIndex> {
    thread_local! {
        static FILE_BLOCKS: RefCell<Vec<(String, Rc<str>, Rc<JsBlockIndex>)>> = const { RefCell::new(Vec::new()) };
    }
    FILE_BLOCKS.with(|memo| {
        let mut memo = memo.borrow_mut();
        let same_path = memo.iter().position(|(held, _, _)| held == path).map(|at| memo.remove(at));
        let entry = match same_path {
            Some(entry) if *entry.1 == *source => entry,
            _ => (
                path.to_string(),
                Rc::from(source),
                Rc::new(JsBlockIndex::read(&blank_string_contents(
                    &strip_comments_for_regex(source, CommentLang::TypeScript),
                    None,
                ))),
            ),
        };
        let index = Rc::clone(&entry.2);
        memo.insert(0, entry);
        memo.truncate(FILE_BLOCKS_CAPACITY);
        index
    })
}
