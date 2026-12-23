// codechi:test rit
//! Explore's "Interface dispatch" section over a real index: it is printed only for an unfocused query that names two
//! or more callables (fork 4fdda779 tools.ts `buildFlowFromNamedSymbols`, the `named.size < 2` return). Joins the
//! narrative's call site (`build_flow_narrative`, which passes the flow and the session focus to
//! `polymorphic_section`) with sync's `index_repo` and the registered `explore`. The fixture is one file: an
//! interface `RowStore` and eight classes implementing its `insert`, so `insert` is a method with many
//! implementations.
use serde_json::json;

use super::indexed_repo::IndexedRepo;
use super::tool_explore_calls::{explore, explore_focused};

const HEADING: &str = "**Interface dispatch (a named method has many implementations)**";

fn row_stores() -> String {
    let mut text = String::from("export interface RowStore {\n  insert(row: string): number;\n}\n");
    for i in 0..8 {
        text.push_str(&format!(
            "\nexport class Store{i} implements RowStore {{\n  insert(row: string): number {{\n    return row.length + {i};\n  }}\n}}\n"
        ));
    }
    text
}

fn repo(label: &str) -> IndexedRepo {
    IndexedRepo::new(label, &[("src/stores/row_store.ts", row_stores().as_str())])
}

#[test]
fn rit_two_named_callables_unfocused_print_the_interface_dispatch_section() {
    let repo = repo("explore-dispatch-two");
    let t = explore(&repo, json!({"query":"insert Store0 Store1"}));
    assert!(t.contains(HEADING), "{t}");
    assert!(
        t.contains("- `insert` → runtime dispatch to **8** types implementing `RowStore`"),
        "{t}"
    );
}

#[test]
fn rit_one_named_callable_prints_no_interface_dispatch_section() {
    let repo = repo("explore-dispatch-one");
    let t = explore(&repo, json!({"query":"insert Store0"}));
    assert!(t.contains("**`src/stores/row_store.ts`**"), "{t}");
    assert!(!t.contains(HEADING), "{t}");
}

#[test]
fn rit_a_focused_query_prints_no_interface_dispatch_section() {
    let repo = repo("explore-dispatch-focused");
    let t = explore_focused(&repo, &["src/stores"], json!({"query":"insert Store0 Store1"}));
    assert!(t.contains("**`src/stores/row_store.ts`**"), "{t}");
    assert!(!t.contains(HEADING), "{t}");
}
