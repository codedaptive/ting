//! Case 7: real extraction -> index/resolver driver -> Store for JS/TS super calls.
//! Literal targets/lines/confidence: fork 4fdda779 on this fixture.
//! Four owner fixtures are unchanged. Same-class-line calls are excluded; resolve owns that fix and its test.

use super::{call, fixture::Indexed, relationship, symbol};
use ::shared_model::{EdgeKind, NodeKind};

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_js_super_call_step_persists_fork_targets_and_declines_implements_only_methods", || {
        let index = Indexed::new(
            "js-super-call-case7-14904",
            &[
                ("src/shapes.js", include_str!("shapes.js")),
                ("src/typed.ts", include_str!("typed.ts")),
                ("src/alias.ts", include_str!("alias.ts")),
                ("src/parents.ts", include_str!("parents.ts")),
            ],
        );
        // These prerequisites are extracted and persisted, not nodes or supertypes injected by the test.
        for (file, child, parent_file, parent, kind) in [
            (
                "src/shapes.js",
                "B",
                "src/shapes.js",
                "A",
                EdgeKind::Extends,
            ),
            (
                "src/shapes.js",
                "C",
                "src/shapes.js",
                "B",
                EdgeKind::Extends,
            ),
            (
                "src/shapes.js",
                "Leaf",
                "src/shapes.js",
                "Root",
                EdgeKind::Extends,
            ),
            (
                "src/typed.ts",
                "Child",
                "src/typed.ts",
                "Base",
                EdgeKind::Extends,
            ),
            (
                "src/typed.ts",
                "Child",
                "src/typed.ts",
                "Peer",
                EdgeKind::Implements,
            ),
            (
                "src/alias.ts",
                "Cached2",
                "src/parents.ts",
                "Store2",
                EdgeKind::Extends,
            ),
            (
                "src/alias.ts",
                "Users",
                "src/parents.ts",
                "Repo",
                EdgeKind::Extends,
            ),
            (
                "src/alias.ts",
                "Kid",
                "src/parents.ts",
                "Base2",
                EdgeKind::Extends,
            ),
            (
                "src/alias.ts",
                "Kid",
                "src/parents.ts",
                "Peer2",
                EdgeKind::Implements,
            ),
        ] {
            assert_eq!(symbol(&index, file, child).kind, NodeKind::Class);
            assert_eq!(symbol(&index, parent_file, parent).kind, NodeKind::Class);
            relationship(&index, (file, child), (parent_file, parent), kind);
        }
        // Own overrides, nearest ancestor, static member, arrow scope, aliased and default-imported parents.
        for (file, caller, target_file, target, line, column) in [
            ("src/shapes.js", "B::m", "src/shapes.js", "A::copy", 7, 9),
            (
                "src/shapes.js",
                "B::copy",
                "src/shapes.js",
                "A::copy",
                9,
                19,
            ),
            (
                "src/shapes.js",
                "B::make",
                "src/shapes.js",
                "A::make",
                10,
                25,
            ),
            (
                "src/shapes.js",
                "B::later::go",
                "src/shapes.js",
                "A::copy",
                11,
                29,
            ),
            (
                "src/shapes.js",
                "C::deep",
                "src/shapes.js",
                "B::copy",
                15,
                12,
            ),
            (
                "src/shapes.js",
                "Leaf::run",
                "src/shapes.js",
                "Root::start",
                24,
                10,
            ),
            (
                "src/typed.ts",
                "Child::save",
                "src/typed.ts",
                "Base::save",
                11,
                17,
            ),
            (
                "src/alias.ts",
                "Cached2::save",
                "src/parents.ts",
                "Store2::save",
                4,
                17,
            ),
            (
                "src/alias.ts",
                "Users::load",
                "src/parents.ts",
                "Repo::load",
                8,
                17,
            ),
        ] {
            assert_eq!(symbol(&index, target_file, target).kind, NodeKind::Method);
            call(
                &index,
                (file, caller),
                (target_file, target),
                (line, column),
                0.9,
                "instance-method",
            );
            let source = symbol(&index, file, caller);
            let edges = index
                .store
                .edges_out(&source.id, &[EdgeKind::Calls])
                .unwrap();
            assert_eq!(
                edges.len(),
                1,
                "one persisted call from {caller}: {edges:?}"
            );
        }
        // Both implements-only methods really exist; neither may become a super-call target.
        for (file, decoy) in [
            ("src/typed.ts", "Peer::extra"),
            ("src/parents.ts", "Peer2::extra"),
        ] {
            assert_eq!(symbol(&index, file, decoy).kind, NodeKind::Method);
        }
        for (file, caller, name, line) in [
            ("src/shapes.js", "B::n", "missing", 8),
            ("src/typed.ts", "Child::extra", "extra", 12),
            ("src/alias.ts", "Kid::extra", "extra", 12),
        ] {
            let source = symbol(&index, file, caller);
            let failed = index
                .store
                .failed_references_from_nodes(&[source.id.as_str()], &[EdgeKind::Calls.into()])
                .unwrap();
            let matching: Vec<_> = failed.iter().filter(|r| r.reference_name == name).collect();
            assert_eq!(
                matching.len(),
                1,
                "real extracted {caller} call was parked: {failed:?}"
            );
            assert_eq!(matching[0].file_path.as_deref(), Some(file));
            assert_eq!(matching[0].line, line, "fork-pinned decline site for {caller}");
            assert!(
                index
                    .store
                    .edges_out(&source.id, &[EdgeKind::Calls])
                    .unwrap()
                    .is_empty(),
                "{caller} must not acquire a call edge"
            );
        }
        assert_eq!(index.store.counts().unwrap().pending_references, 0);
    }),
];
