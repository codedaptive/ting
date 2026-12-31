// codechi:test rit
//! JSON projection and key order (fork 4fdda779 src/bin/codegraph.ts:2955-2983).

use super::{implementations_json, CollectedImplementations, ImplementationRow, ImplementationsAnswer};
use super::collect_implementations_tests::node;
use ::graph::graph::type_hierarchy::HierarchyRelation;
use ::shared::Language;

fn answer() -> ImplementationsAnswer<'static> {
    ImplementationsAnswer {
        symbol: "Root", depth: 2, file: None, filtered_out: false, note: None,
        collected: vec![
            CollectedImplementations {
                group: vec![node("Root", "a.ts", Language::Typescript, 1), node("Overload", "a.ts", Language::Typescript, 2)],
                rows: vec![
                    ImplementationRow { node: node("Child", "c.ts", Language::Typescript, 3), relation: HierarchyRelation::Implements, depth: 1, via: None, test: true, synthesized: false },
                    ImplementationRow { node: node("Grand", "d.ts", Language::Typescript, 4), relation: HierarchyRelation::Extends, depth: 2, via: Some("Child".into()), test: false, synthesized: true },
                ], direct_subtypes: 1, bounded: true,
            },
            CollectedImplementations { group: vec![node("Other", "b.ts", Language::Typescript, 5)], rows: vec![], direct_subtypes: 0, bounded: false },
        ],
    }
}

#[test]
fn zut_json_has_ordered_keys_flat_targets_and_relation_strings() {
    assert_eq!(serde_json::to_string(&implementations_json(&answer())).unwrap(), concat!(
        "{\"symbol\":\"Root\",\"depth\":2,\"targets\":[",
        "{\"name\":\"Root\",\"kind\":\"class\",\"filePath\":\"a.ts\",\"startLine\":1,\"id\":\"Root\",\"qualifiedName\":\"Root\",\"language\":\"typescript\"},",
        "{\"name\":\"Overload\",\"kind\":\"class\",\"filePath\":\"a.ts\",\"startLine\":2,\"id\":\"Overload\",\"qualifiedName\":\"Overload\",\"language\":\"typescript\"},",
        "{\"name\":\"Other\",\"kind\":\"class\",\"filePath\":\"b.ts\",\"startLine\":5,\"id\":\"Other\",\"qualifiedName\":\"Other\",\"language\":\"typescript\"}],",
        "\"ambiguous\":true,\"filteredOut\":false,\"definitions\":[",
        "{\"definition\":{\"name\":\"Root\",\"kind\":\"class\",\"filePath\":\"a.ts\",\"startLine\":1,\"id\":\"Root\",\"qualifiedName\":\"Root\",\"language\":\"typescript\"},",
        "\"roots\":[\"Root\",\"Overload\"],\"directSubtypes\":1,\"bounded\":true,\"implementations\":[",
        "{\"name\":\"Child\",\"kind\":\"class\",\"filePath\":\"c.ts\",\"startLine\":3,\"qualifiedName\":\"Child\",\"language\":\"typescript\",\"relation\":\"implements\",\"depth\":1,\"test\":true,\"synthesized\":false},",
        "{\"name\":\"Grand\",\"kind\":\"class\",\"filePath\":\"d.ts\",\"startLine\":4,\"qualifiedName\":\"Grand\",\"language\":\"typescript\",\"relation\":\"extends\",\"depth\":2,\"via\":\"Child\",\"test\":false,\"synthesized\":true}]},",
        "{\"definition\":{\"name\":\"Other\",\"kind\":\"class\",\"filePath\":\"b.ts\",\"startLine\":5,\"id\":\"Other\",\"qualifiedName\":\"Other\",\"language\":\"typescript\"},",
        "\"roots\":[\"Other\"],\"directSubtypes\":0,\"bounded\":false,\"implementations\":[]}]}",
    ));
}

#[test]
fn zut_optional_file_and_note_appear_in_order_when_present() {
    let mut value = answer();
    value.file = Some("missing.ts");
    value.filtered_out = true;
    value.note = Some("no match".into());
    let json = implementations_json(&value);
    let keys: Vec<_> = json.as_object().unwrap().keys().map(String::as_str).collect();
    assert_eq!(keys, ["symbol", "depth", "targets", "ambiguous", "file", "filteredOut", "note", "definitions"]);
    assert_eq!(json["file"], "missing.ts");
    assert_eq!(json["filteredOut"], true);
    assert_eq!(json["note"], "no match");
}
