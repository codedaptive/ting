use crate::SymbolLookupHost;
use graph_api::FileReads;
use graph_data::GraphError;
use shared_model::Node;
use std::collections::HashSet;
use tool_protocol::ProjectHandle;

/// Use one project's exact reader, ranked search and generated-file flags in a symbol lookup.
pub struct ProjectLookup<'a>(pub &'a dyn ProjectHandle);

impl SymbolLookupHost for ProjectLookup<'_> {
    fn nodes_by_name(&self, name: &str) -> Vec<Node> {
        self.0.reader().nodes_by_name(name)
    }

    fn search_nodes(&self, query: &str, limit: usize) -> Vec<Node> {
        match self.0.search().search_nodes(query, &[], limit) {
            Ok(hits) => hits.into_iter().map(|hit| hit.node).collect(),
            Err(reason) => {
                let layer = self.0.graph().layer_id();
                self.0.record_error(GraphError::Unreadable(format!(
                    "cannot read the index at {}: {reason}", layer.path().display()
                )));
                Vec::new()
            }
        }
    }

    fn generated_file_predicate(&self, paths: &[String]) -> Box<dyn Fn(&str) -> bool + '_> {
        generated_files(self.0.graph(), paths, |error| self.0.record_error(error))
    }
}

/// Read each requested header flag once. Filename conventions apply even outside the request.
pub fn generated_files(
    graph: &dyn FileReads,
    paths: &[String],
    mut failure: impl FnMut(GraphError),
) -> Box<dyn Fn(&str) -> bool> {
    let unique: HashSet<&str> = paths.iter().map(String::as_str).collect();
    let flagged: HashSet<String> = unique.into_iter().filter(|path| {
        match graph.file_by_path(path) {
            Ok(record) => record.is_some_and(|f| f.generated == Some(true)),
            Err(error) => {
                failure(error);
                false
            }
        }
    }).map(str::to_owned).collect();
    Box::new(move |path| flagged.contains(path) || shared_files::is_generated_file(path))
}
