use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    // fork const-alias-flow.test.ts:119 'links a conditional to both the members it can hold, and the flow carries on
    // through it', and :156 'a flow keeps going when neither the const nor the member is one the query names', the second
    // row: the same project with four namesake `extname` methods beside it. The flow (tools crates) is replaced by its
    // stored edges: getMime calls the const, which links to both members, and each member calls validateString.
    ("zit_links_a_conditional_to_both_the_members_it_can_hold_and_the_flow_carries_on_through_it", || {
        let others = "export class Other0 { extname() {} }\nexport class Other1 { extname() {} }\n\
export class Other2 { extname() {} }\nexport class Other3 { extname() {} }\n";
        let rows: [(&str, &[(&str, &str)]); 2] = [
            ("alone", &[("path.ts", PATHS), ("mime.ts", MIME)]),
            ("with namesakes", &[("path.ts", PATHS), ("mime.ts", MIME), ("others.ts", others)]),
        ];
        for (row, files) in rows {
            let p = synthesized(files);
            let get_mime = p.nodes_named("getMime", "mime.ts").remove(0);
            assert_eq!(calls_of(&p, &get_mime), strings(&["path.ts:extname"]), "{row}: getMime");
            assert_eq!(
                alias_targets(&p, "path.ts", "extname"),
                strings(&["path.ts:posix::extname", "path.ts:win32::extname"]),
                "{row}: extname"
            );
            for member in ["win32::extname", "posix::extname"] {
                let m = p.node(member, NodeKind::Function);
                assert_eq!(calls_of(&p, &m), strings(&["path.ts:validateString"]), "{row}: {member} -> validateString");
            }
        }
    }),
    // fork const-alias-flow.test.ts:135 'keeps the import on the const, as #2945 left it'
    ("zit_keeps_the_import_on_the_const", || {
        let p = synthesized(&[("path.ts", PATHS), ("mime.ts", MIME)]);
        let get_mime = p.nodes_named("getMime", "mime.ts").remove(0);
        let targets: Vec<_> = p.calls_out(&get_mime.id).iter()
            .map(|e| p.store().node_by_id(&e.target).expect("read node").expect("target node"))
            .map(|n| (n.kind, n.file_path, n.qualified_name))
            .collect();
        assert_eq!(targets, [(NodeKind::Constant, "path.ts".into(), "extname".into())]);
    }),
    // fork const-alias-flow.test.ts:147 'says what bridged the hop, and where'. The `describeSynthesizedHop` summary is
    // the tools crates' and is not checked; `via` (what it summarizes) is.
    ("zit_says_what_bridged_the_hop_and_where", || {
        let p = synthesized(&[("path.ts", PATHS)]);
        let alias = alias_node(&p, "path.ts", "extname");
        assert_eq!(alias.kind, NodeKind::Constant);
        let heuristic: Vec<::shared_model::Edge> = p
            .store()
            .edges_out(&alias.id, &[])
            .expect("read edges")
            .into_iter()
            .filter(|e| e.provenance == Some(Provenance::Heuristic))
            .collect();
        assert!(!heuristic.is_empty(), "a heuristic edge out of extname");
        let registered_at = format!("path.ts:{}", alias.start_line);
        for edge in &heuristic {
            assert_eq!(edge.kind, EdgeKind::Calls);
            assert_eq!(edge.line, Some(alias.start_line));
            let m = edge.metadata.as_ref().expect("metadata");
            assert_eq!(m.get("synthesizedBy").and_then(|v| v.as_str()), Some("const-alias"));
            assert_eq!(m.get("registeredAt").and_then(|v| v.as_str()), Some(registered_at.as_str()));
            let via = m.get("via").and_then(|v| v.as_str());
            assert!(matches!(via, Some("win32.extname" | "posix.extname")), "via {via:?}");
        }
    }),
    // fork const-alias-flow.test.ts:172 'links a plain alias, `??`, `||` and a cast'
    ("zit_links_a_plain_alias_nullish_or_and_a_cast", || {
        let p = synthesized(&[(
            "m.ts",
            "export const a = { f() {}, g: () => 1, h: function () {} };
export const b = { f() {} };
export const plain = a.f;
export const nullish = a.g ?? b.f;
export const either = a.h || b.f;
export const cast = a.f as () => void;
",
        )]);
        assert_rows(
            &p,
            &[
                ("m.ts", "plain", &["m.ts:a::f"]),
                ("m.ts", "nullish", &["m.ts:a::g", "m.ts:b::f"]),
                ("m.ts", "either", &["m.ts:a::h", "m.ts:b::f"]),
                ("m.ts", "cast", &["m.ts:a::f"]),
            ],
        );
    }),
];
