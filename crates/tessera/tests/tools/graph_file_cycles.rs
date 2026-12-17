// codechi:test rit
//! `GraphQueryManager::find_circular_dependencies` over a real index: each test writes a small project, indexes it
//! with sync's `index_repo` (extract's extraction, resolve's resolution, the store lane's real database, through
//! `indexed_repo`), opens it as the tools do and asks the graph for its groups of mutually importing files. Each is
//! a `rit_`: it runs the sync, extract, resolve and store lanes' code for real under the tools' query. The cases and
//! their fixtures are the fork's (4fdda779 `__tests__/file-cycles.test.ts`, `__tests__/cli-cycles.test.ts`).
//! For the test fake, where the fork expects no group although the files reach each other, the test first shows the
//! edges that join the two files both ways, so an answer that counted any edge but `imports` would fail it. The Next
//! pages (this index does not join them yet) and the Go package (the fork shows no edges either,
//! file-cycles.test.ts:138-144) check the answer only.

use std::collections::BTreeSet;

use ::graph::graph::queries::GraphQueryManager;
use ::graph::graph::reader::GraphReader;
use ::shared::NodeKind;

use crate::indexed_repo::IndexedRepo;

/// The groups the indexed `files` give.
fn cycles(label: &str, files: &[(&str, &str)]) -> Vec<Vec<String>> {
    let repo = IndexedRepo::new(label, files);
    let project = repo.project();
    GraphQueryManager::new(project.graph()).find_circular_dependencies()
}

/// The groups the indexed `files` give, and the distinct cross-file (source, target) pairs of edges of every kind.
fn cycles_and_pairs(label: &str, files: &[(&str, &str)]) -> (Vec<Vec<String>>, BTreeSet<(String, String)>) {
    let repo = IndexedRepo::new(label, files);
    let project = repo.project();
    let graph = project.graph();
    let file_of: std::collections::HashMap<String, String> = NodeKind::ALL
        .iter()
        .flat_map(|kind| graph.nodes_by_kind(*kind))
        .map(|node| (node.id, node.file_path))
        .collect();
    let ids: Vec<String> = file_of.keys().cloned().collect();
    let pairs = graph
        .outgoing_edges_from(&ids, &[])
        .into_iter()
        .filter_map(|edge| Some((file_of.get(&edge.source)?.clone(), file_of.get(&edge.target)?.clone())))
        .filter(|(source, target)| source != target)
        .collect();
    (GraphQueryManager::new(graph).find_circular_dependencies(), pairs)
}

fn group(files: &[&str]) -> Vec<Vec<String>> {
    vec![files.iter().map(|file| file.to_string()).collect()]
}

fn pair(source: &str, target: &str) -> (String, String) {
    (source.to_string(), target.to_string())
}

#[test]
fn rit_a_loop_through_a_barrel_is_one_group() {
    let found = cycles(
        "cycles-barrel",
        &[
            ("src/index.ts", "export * from './a';\n"),
            ("src/a.ts", "import { helper } from './helper';\nexport function a() { return helper(); }\n"),
            ("src/helper.ts", "import { a } from './index';\nexport function helper() { return a; }\n"),
        ],
    );
    assert_eq!(found, group(&["src/a.ts", "src/helper.ts", "src/index.ts"]));
}

#[test]
fn rit_a_python_loop_is_one_group() {
    let found = cycles(
        "cycles-python",
        &[
            ("a.py", "from b import bb\n\ndef aa():\n    return bb()\n"),
            ("b.py", "from a import aa\n\ndef bb():\n    return aa()\n"),
        ],
    );
    assert_eq!(found, group(&["a.py", "b.py"]));
}

#[test]
fn rit_an_interface_call_reaching_a_test_fake_is_not_an_import() {
    let (found, pairs) = cycles_and_pairs(
        "cycles-fake",
        &[
            (
                "src/pool.ts",
                "export interface Worker { post(task: string): void }\nexport function run(worker: Worker) { worker.post(\"x\"); }\n",
            ),
            (
                "src/pool.test.ts",
                "import { run, Worker } from './pool';\nclass FakeWorker implements Worker { post(task: string): void { void task; } }\nexport function check() { run(new FakeWorker()); }\n",
            ),
        ],
    );
    assert!(pairs.contains(&pair("src/pool.ts", "src/pool.test.ts")), "{pairs:?}");
    assert!(pairs.contains(&pair("src/pool.test.ts", "src/pool.ts")), "{pairs:?}");
    assert_eq!(found, Vec::<Vec<String>>::new());
}

// The fork also shows the pages' `<Link href>` edges both ways first (file-cycles.test.ts:118-137). Resolve has no
// Next.js router yet (crates/resolve/src/frameworks has none), so this index joins the two pages by no edge and only the
// answer is checked: this test cannot yet tell a link counted as an import from no link at all.
#[test]
fn rit_two_next_pages_linking_to_each_other_give_no_group() {
    let found = cycles(
        "cycles-next",
        &[
            ("package.json", "{\"name\":\"site\",\"dependencies\":{\"next\":\"15.0.0\",\"react\":\"19.0.0\"}}"),
            (
                "app/page.tsx",
                "import Link from 'next/link';\nexport default function Home() { return <Link href=\"/about\">About</Link>; }\n",
            ),
            (
                "app/about/page.tsx",
                "import Link from 'next/link';\nexport default function About() { return <Link href=\"/\">Home</Link>; }\n",
            ),
        ],
    );
    assert_eq!(found, Vec::<Vec<String>>::new());
}

#[test]
fn rit_one_go_package_calling_itself_is_not_an_import() {
    let found = cycles(
        "cycles-go",
        &[
            ("go.mod", "module example.com/m\n\ngo 1.21\n"),
            ("one.go", "package m\n\nfunc One() { Two() }\n"),
            ("two.go", "package m\n\nfunc Two() { One() }\n"),
        ],
    );
    assert_eq!(found, Vec::<Vec<String>>::new());
}

#[test]
fn rit_two_files_importing_each_other_leave_their_importer_out() {
    let found = cycles(
        "cycles-ab",
        &[
            ("src/a.ts", "import { b } from './b';\nexport function a() { return b(); }\n"),
            ("src/b.ts", "import { a } from './a';\nexport function b() { return a(); }\n"),
            ("src/plain.ts", "import { a } from './a';\nexport const plain = a;\n"),
        ],
    );
    assert_eq!(found, group(&["src/a.ts", "src/b.ts"]));
}

#[test]
fn rit_an_import_one_way_is_no_group() {
    let found = cycles(
        "cycles-none",
        &[
            ("src/a.ts", "export function a() { return 1; }\n"),
            ("src/b.ts", "import { a } from './a';\nexport function b() { return a(); }\n"),
        ],
    );
    assert_eq!(found, Vec::<Vec<String>>::new());
}

#[test]
fn rit_a_ring_of_fourteen_files_is_one_group_in_byte_order() {
    let files: Vec<(String, String)> = (0..14)
        .map(|i| {
            let next = (i + 1) % 14;
            (
                format!("src/f{i:02}.ts"),
                format!("import {{ f{next} }} from './f{next:02}';\nexport function f{i}() {{ return f{next}(); }}\n"),
            )
        })
        .collect();
    let borrowed: Vec<(&str, &str)> = files.iter().map(|(path, text)| (path.as_str(), text.as_str())).collect();
    let found = cycles("cycles-ring", &borrowed);
    let expected: Vec<String> = (0..14).map(|i| format!("src/f{i:02}.ts")).collect();
    assert_eq!(found, vec![expected]);
}
