// codechi:test rit
//! objc-member-type-refs.test.ts:144-174 (fork 4fdda779): resolved member references are not explore flow.

use super::indexed_repo::IndexedRepo;
use ::shared::{EdgeKind, NodeKind};
use serde_json::json;

#[test]
fn rit_objc_indexed_explore_keeps_function_source_instead_of_struct_member_window() {
    let members = (0..600)
        .map(|i| format!("  Type{i} member_with_a_long_name_{i};"))
        .collect::<Vec<_>>()
        .join("\n");
    let types = (0..600)
        .map(|i| format!("typedef struct Type{i} {{ int x; }} Type{i};"))
        .collect::<Vec<_>>()
        .join("\n");
    let types_header = format!("@interface NSObject\n@end\n{types}\n");
    let reader_header = format!("#import \"Types.h\"\n@interface ReaderHost : NSObject\n@end\nstruct Reader {{\n{members}\n}};\n");
    let reader_source = "#import \"Reader.h\"\nstatic int lookup(int key) { return key + 1; }\nstatic int reader_size(struct Reader *r) { return 1; }\nint reader_get(struct Reader *r, int key) {\n  return lookup(key) + reader_size(r);\n}\n";
    let repo = IndexedRepo::new(
        "objc-members-explore",
        &[
            ("Types.h", &types_header),
            ("Reader.h", &reader_header),
            ("Reader.m", reader_source),
        ],
    );
    {
        let project = repo.project();
        let store = project.graph().store();
        let reader = store
            .nodes_by_name("Reader")
            .unwrap()
            .into_iter()
            .find(|node| node.kind == NodeKind::Struct)
            .expect("extracted Reader struct");
        let references = store
            .edges_out(&reader.id, &[EdgeKind::References])
            .unwrap();
        assert_eq!(
            references.len(),
            600,
            "resolved member references must be present before explore"
        );
        for edge in references {
            let target = store
                .node_by_id(&edge.target)
                .unwrap()
                .expect("stored type target");
            assert_eq!(target.file_path, "Types.h");
        }
    }
    let text = repo.text(
        "explore",
        json!({"query": "Reader reader_get reader_size lookup"}),
    );
    assert!(
        text.contains("return lookup(key) + reader_size(r);"),
        "{text}"
    );
    assert!(!text.contains("(references)"), "{text}");
    assert!(!text.contains("member_with_a_long_name_50"), "{text}");
}
