// codechi:test rit
//! A sync links const aliases to the same targets as a fresh index and marks synthesis pending: the fork's
//! `__tests__/const-alias-flow.test.ts:485-559` at 4fdda779 and its synthesis gate at `src/index.ts:1259-1266`.

use ::index::{sync_repo, IndexOptions, NoSearchSink};
use ::resolve::synthesis::SYNTHESIS_PENDING_KEY;
use ::shared::NodeKind;
use ::store::Store;

use crate::sync_rebind_support::indexed;

const USE_LATE: &str = "import * as fns from './fns';\nexport const late = fns.join;\n";
const OTHER: &str = "export function other() {}\n";
const JOIN: &str = "export function join() {}\n";

fn alias_targets(store: &Store, file: &str, name: &str) -> Vec<String> {
    let alias = store
        .nodes_by_file(file)
        .unwrap()
        .into_iter()
        .find(|node| {
            node.name == name && matches!(node.kind, NodeKind::Constant | NodeKind::Variable)
        })
        .unwrap_or_else(|| panic!("{file}: {name}"));
    let mut targets: Vec<_> = store
        .edges_out(&alias.id, &[])
        .unwrap()
        .into_iter()
        .filter(|edge| {
            edge.metadata
                .as_ref()
                .and_then(|m| m.get("synthesizedBy"))
                .and_then(|value| value.as_str())
                == Some("const-alias")
        })
        .map(|edge| {
            let target = store
                .node_by_id(&edge.target)
                .unwrap()
                .expect("alias target exists");
            format!("{}:{}", target.file_path, target.qualified_name)
        })
        .collect();
    targets.sort();
    targets
}

/// Resolve is off so synthesis cannot rerun and clear the pending mark before it is read.
#[test]
fn zit_marks_synthesis_pending_only_for_an_aliased_definition() {
    let rows = [
        ("aliased target added", "fns.ts", format!("{OTHER}{JOIN}"), true),
        ("plain file added", "plain.ts", "export function plain() {}\n".to_string(), false),
    ];
    for (case, path, body, expected_pending) in rows {
        let fixture = indexed(case, &[("use.ts", USE_LATE), ("fns.ts", OTHER)]);
        let key = fixture.store.metadata(SYNTHESIS_PENDING_KEY).unwrap();
        assert_ne!(key.as_deref(), Some("1"), "{case}: cold key {key:?}");
        assert!(
            fixture.store.pending_references_after(0, 1, None).unwrap().is_empty(),
            "{case}: cold key {key:?}, references pending"
        );
        fixture.write(path, &body);
        let options = IndexOptions { indexed_at: Some(2_000), resolve: false, ..IndexOptions::default() };
        let synced = sync_repo(&fixture.root, &fixture.store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert!(synced.success, "{case}: cold key {key:?}, sync {synced:?}");
        let key = fixture.store.metadata(SYNTHESIS_PENDING_KEY).unwrap();
        assert_eq!(key.as_deref() == Some("1"), expected_pending, "{case}: key {key:?}");
    }
}

#[test]
fn zit_links_an_alias_added_by_sync() {
    let fixture = indexed(
        "const-alias-added",
        &[
            ("a.ts", "export const a = { f() {} };\n"),
            ("b.ts", "export const b = 1;\n"),
        ],
    );
    fixture.write("b.ts", "import { a } from './a';\nexport const b = a.f;\n");
    fixture.sync();
    assert_eq!(alias_targets(&fixture.store, "b.ts", "b"), ["a.ts:a::f"]);
}

#[test]
fn zit_links_a_target_added_after_the_alias() {
    let fixture = indexed(
        "const-alias-late-target",
        &[("fns.ts", OTHER), ("use.ts", USE_LATE)],
    );
    assert_eq!(
        alias_targets(&fixture.store, "use.ts", "late"),
        Vec::<String>::new()
    );
    fixture.write("fns.ts", &format!("{OTHER}{JOIN}"));
    fixture.sync();
    assert_eq!(
        alias_targets(&fixture.store, "use.ts", "late"),
        ["fns.ts:join"]
    );
}

#[test]
fn zit_links_a_target_among_many_new_definitions() {
    let fixture = indexed(
        "const-alias-many-targets",
        &[("fns.ts", OTHER), ("use.ts", USE_LATE)],
    );
    let many: String = (0..80)
        .map(|i| format!("export function f{i}() {{}}\n"))
        .collect();
    fixture.write("fns.ts", &format!("{OTHER}{JOIN}{many}"));
    fixture.sync();
    assert_eq!(
        alias_targets(&fixture.store, "use.ts", "late"),
        ["fns.ts:join"]
    );
}

#[test]
fn zit_links_a_target_in_an_added_file() {
    let fixture = indexed("const-alias-added-file", &[("use.ts", USE_LATE)]);
    fixture.write("fns.ts", JOIN);
    fixture.sync();
    assert_eq!(
        alias_targets(&fixture.store, "use.ts", "late"),
        ["fns.ts:join"]
    );
}

#[test]
fn zit_drops_the_link_when_sync_removes_the_target() {
    let fixture = indexed(
        "const-alias-removed-target",
        &[
            (
                "fns.ts",
                "export function join() {}\nexport function other() {}\n",
            ),
            (
                "use.ts",
                "import * as fns from './fns';\nexport const alias = fns.join;\n",
            ),
        ],
    );
    assert_eq!(
        alias_targets(&fixture.store, "use.ts", "alias"),
        ["fns.ts:join"]
    );
    fixture.write("fns.ts", OTHER);
    fixture.sync();
    assert_eq!(
        alias_targets(&fixture.store, "use.ts", "alias"),
        Vec::<String>::new()
    );
}
