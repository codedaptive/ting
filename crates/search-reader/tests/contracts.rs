use search_reader::{PhraseMatches, SearchReader};
use search_writer::SearchWriter;
use shared::test_support::TempDir;
use shared::{Language, Node, NodeKind};
use store::location::DATABASE_FILENAME;
mod cases {
    mod admission;
    mod legacy;
    mod migration;
    mod phrases;
    mod revisions;
    mod vocabulary;
}
/// A function node `id` named `name` in `file`, with qualified name `file::name` and no docstring or signature.
fn node(id: &str, name: &str, file: &str) -> Node {
    Node {
        id: id.into(),
        kind: NodeKind::Function,
        name: name.into(),
        qualified_name: format!("{file}::{name}"),
        file_path: file.into(),
        language: Language::Typescript,
        start_line: 1,
        end_line: 2,
        start_column: 0,
        end_column: 0,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: None,
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at: 0,
    }
}
