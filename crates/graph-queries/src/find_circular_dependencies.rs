//! `GraphQueryManager::find_circular_dependencies`: file import cycles (the fork's queries.ts at 4fdda779).

use super::file_import_pairs::file_import_pairs;
use super::find_file_cycles::find_file_cycles;
use super::graph_query_manager::GraphQueryManager;

impl GraphQueryManager<'_> {
    /// The groups of files that all reach each other through `imports` edges between stored nodes in different
    /// files, each of more than one file: files in byte order inside a group, groups by size and then by first file
    /// in the fork's `localeCompare` order.
    pub fn find_circular_dependencies(&self) -> Vec<Vec<String>> {
        find_file_cycles(&file_import_pairs(self.reader))
    }
}
