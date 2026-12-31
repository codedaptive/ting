// codechi:test zit
//! `get_module_structure`: files grouped by directory.

use ::shared::Language;
use crate::graph::queries::GraphQueryManager;
use crate::graph::reader::InMemoryGraph;
use crate::graph::test_support::file;

#[test]
fn groups_files_by_directory_with_dot_for_the_root() {
    let ts = Language::Typescript;
    let g = InMemoryGraph::new(
        vec![],
        vec![],
        vec![
            file("src/b.ts", ts),
            file("a.ts", ts),
            file("src/a.ts", ts),
            file("lib/x/y.ts", ts),
        ],
    );
    let got = GraphQueryManager::new(&g).get_module_structure();
    let want: Vec<(String, Vec<String>)> = vec![
        (".".into(), vec!["a.ts".into()]),
        ("lib/x".into(), vec!["lib/x/y.ts".into()]),
        ("src".into(), vec!["src/a.ts".into(), "src/b.ts".into()]),
    ];
    assert_eq!(got, want);
}
