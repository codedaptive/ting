//! Real extraction -> index/resolve -> Store, for two TS this-field base-walk calls.
//! Owner fixture preserved verbatim; fork 4fdda779 name-matcher.ts:30892–30909 and :30600–30626.
//! Imported field types, outside packages, wrapper returns and property-shadow fallbacks are outside this test.

use crate::promoted_rits::fixture;

use ::shared_model::{EdgeKind, NodeKind};
use fixture::Indexed;

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_this_field_calls_walk_the_declaring_base_and_the_field_types_base", || {
        let file = "src/same_file.ts";
        let index = Indexed::new(
            "ts-this-field-bases-14583",
            &[(file, include_str!("same_file.ts"))],
        );
        let nodes = index.store.nodes_by_file(file).unwrap();
        let symbol = |qualified: &str, kind: NodeKind, line: u32| {
            let matching: Vec<_> = nodes
                .iter()
                .filter(|node| node.qualified_name == qualified)
                .collect();
            assert_eq!(matching.len(), 1, "one extracted {qualified}: {nodes:?}");
            let node = matching[0];
            assert_eq!((node.kind, node.start_line), (kind, line), "{node:?}");
            node
        };
        // These are real extracted declarations, not rows supplied to the resolver by the test.
        for (qualified, line) in [
            ("Mailer", 1),
            ("Holder", 9),
            ("Child", 16),
            ("EngineBase", 25),
            ("Engine", 33),
            ("Garage", 37),
            ("Mechanic", 41),
        ] {
            symbol(qualified, NodeKind::Class, line);
        }
        for (caller, caller_line, target, target_line, call_line) in [
            ("Child::notify", 17, "Mailer::send", 2, 18),
            ("Mechanic::fix", 42, "EngineBase::start", 26, 43),
        ] {
            let source = symbol(caller, NodeKind::Method, caller_line);
            let target = symbol(target, NodeKind::Method, target_line);
            let calls = index
                .store
                .edges_out(&source.id, &[EdgeKind::Calls])
                .unwrap();
            assert_eq!(
                calls.len(),
                1,
                "one persisted call from {caller}: {calls:?}"
            );
            let edge = &calls[0];
            assert_eq!(
                edge.target, target.id,
                "{caller} must reach {}",
                target.qualified_name
            );
            assert_eq!((edge.line, edge.column), (Some(call_line), Some(4)));
            let metadata = edge.metadata.as_ref().expect("resolved call metadata");
            assert_eq!(
                metadata.get("confidence").and_then(|v| v.as_f64()),
                Some(0.85)
            );
            assert_eq!(
                metadata.get("resolvedBy").and_then(|v| v.as_str()),
                Some("instance-method")
            );
        }
        assert_eq!(index.store.counts().unwrap().pending_references, 0);
    }),
];
