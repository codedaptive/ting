//! `find_named_copybooks`: the COBOL copybooks a query names.

use ::shared_model::EdgeKind;
use ::shared_model::Language;
use graph_reader::GraphReader;

use super::copybook_member_tokens::copybook_member_tokens;
use super::max_copybook_includes::MAX_COPYBOOK_INCLUDES;
use super::named_copybook::NamedCopybook;

/// The copybooks `query` names (fork #2342). A token qualifies when the index holds a COBOL include of that
/// member or a copybook file of that name; a same-named PROGRAM (`COACTUPC.cbl` for `COACTUPC`) is not one, so a
/// file counts only when it is a `.cpy` file or an include resolved to it (an incoming `imports` edge). A project
/// without COBOL files answers after one read.
pub fn find_named_copybooks(reader: &dyn GraphReader, query: &str) -> Vec<NamedCopybook> {
    let tokens = copybook_member_tokens(query);
    if tokens.is_empty() || !reader.has_files_of_language(Language::Cobol) {
        return Vec::new();
    }
    let mut named = Vec::new();
    for member in tokens {
        let includes = reader.cobol_includes_by_member(&member, MAX_COPYBOOK_INCLUDES);
        let files: Vec<_> = reader
            .cobol_files_by_stem(&member)
            .into_iter()
            .filter(|file| {
                file.file_path.to_ascii_lowercase().ends_with(".cpy")
                    || !reader
                        .incoming_edges(&file.id, &[EdgeKind::Imports])
                        .is_empty()
            })
            .collect();
        if includes.is_empty() && files.is_empty() {
            continue;
        }
        named.push(NamedCopybook {
            member,
            files,
            includes,
        });
    }
    named
}
