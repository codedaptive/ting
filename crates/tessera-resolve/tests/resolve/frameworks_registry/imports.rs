use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_part_a_a_framework_answer_to_an_import_stays_in_its_family_while_a_call_may_cross", || {
        // Fork gateFrameworkLanguage (index.ts 4521–4528): a call's framework answer is the bridge exception; a non-call
        // reference's answer must stay in its own code family. The same-family import is the control.
        let rust = hand_node(NodeKind::Function, "zz_fam_rust", "zz_fam_rust", "src/lib.rs", Language::Rust, 1);
        let swift = hand_node(NodeKind::Function, "zz_fam_swift", "zz_fam_swift", "App/Lib.swift", Language::Swift, 1);
        let mut ctx = MemoryContext::default();
        ctx.add_file("src/lib.rs", "pub fn zz_fam_rust() {}\n");
        ctx.add_file("App/Lib.swift", "func zz_fam_swift() {}\n");
        ctx.add_file("App/Caller.swift", "import Lib\n");
        ctx.add_node(rust.clone());
        ctx.add_node(swift.clone());
        let mut registry = FrameworkRegistry::default();
        registry.register(Arc::new(
            Fake::new("bridge-like")
                .languages(&[Language::Swift])
                .claims("zz_fam_rust")
                .claims("zz_fam_swift")
                .answers("zz_fam_rust", &rust.id, 0.8)
                .answers("zz_fam_swift", &swift.id, 0.8),
        ));
        let resolver = ReferenceResolver::new(&ctx).with_frameworks(registry);
        let from = "fn:App/Caller.swift:caller:1";
        let import = |name: &str| reference(from, name, ReferenceKind::Edge(EdgeKind::Imports), Language::Swift, "App/Caller.swift", 1);
        let call = |name: &str| reference(from, name, ReferenceKind::Edge(EdgeKind::Calls), Language::Swift, "App/Caller.swift", 2);
        assert!(resolver.resolve_one(&import("zz_fam_rust")).is_none(), "a cross-family import was answered");
        assert_eq!(
            resolver.resolve_one(&import("zz_fam_swift")).map(|a| a.target_node_id),
            Some(swift.id.clone())
        );
        assert_eq!(
            resolver.resolve_one(&call("zz_fam_rust")).map(|a| a.target_node_id),
            Some(rust.id.clone())
        );
    }),
    ("rit_part_a_a_framework_at_point_eight_beats_an_import_at_point_seven", || {
        let (frame, _) = pair_targets();
        assert_eq!(pair_answer(0.8, 0.7), Some(frame.id));
    }),
    ("rit_part_a_an_import_at_point_eight_beats_a_framework_at_point_seven", || {
        let (_, imported) = pair_targets();
        assert_eq!(pair_answer(0.7, 0.8), Some(imported.id));
    }),
    ("rit_part_a_a_framework_and_an_import_at_equal_point_eight_give_the_framework_the_answer", || {
        // Discovery order: the framework candidate is pushed first, and the final pick keeps the first of equal confidences.
        let (frame, _) = pair_targets();
        assert_eq!(pair_answer(0.8, 0.8), Some(frame.id));
    }),
    ("rit_part_a_a4_a_configured_answer_keeps_its_override_kind_metadata_and_fan_out_through_create_edges_and_persist", || {
        // Custom composition, labelled as such: `build_with` runs the driver and `create_edges`, and `persist` writes the
        // nodes and edges with `StoreBatch` and reads them back. Unlike `store_run`, it does not resolve pending store references.
        let primary = hand_node(NodeKind::Function, "zz_fan_primary", "zz_fan_primary", "App/Primary.swift", Language::Swift, 1);
        let second = hand_node(NodeKind::Function, "zz_fan_second", "zz_fan_second", "App/Second.swift", Language::Swift, 1);
        let mut registry = FrameworkRegistry::default();
        registry.register(Arc::new(
            Fake::new("configured")
                .languages(&[Language::Swift])
                .claims("zz_fan")
                .answers("zz_fan", &primary.id, 0.8)
                .edge_kind(EdgeKind::References)
                .metadata("role", "primary")
                .also_target(&second.id, "role", "second"),
        ));
        let built = Project::new()
            .src("App/Caller.swift", "func caller() { zz_fan() }\n")
            .node(primary.clone())
            .node(second.clone())
            .build_with(registry);
        let caller = built.named("caller")[0].id.clone();
        let original = built
            .resolved()
            .iter()
            .find(|r| r.original.reference_name == "zz_fan")
            .expect("the framework answer")
            .original
            .clone();
        let stored = persist(&built);
        let fan: Vec<&Edge> = stored
            .iter()
            .filter(|e| e.source == caller && e.kind == EdgeKind::References)
            .collect();
        let mut targets: Vec<&str> = fan.iter().map(|e| e.target.as_str()).collect();
        targets.sort();
        let mut expected = vec![primary.id.as_str(), second.id.as_str()];
        expected.sort();
        assert_eq!(targets, expected);
        for edge in &fan {
            let meta = edge.metadata.as_ref().expect("edge metadata");
            assert_eq!(meta.get("refName").and_then(|v| v.as_str()), Some("zz_fan"));
            assert_eq!(meta.get("refKind").and_then(|v| v.as_str()), Some("calls"));
            assert_eq!(meta.get("confidence").and_then(|v| v.as_f64()), Some(0.8));
            assert_eq!(meta.get("resolvedBy").and_then(|v| v.as_str()), Some("framework"));
            assert_eq!(edge.kind, EdgeKind::References);
            assert_eq!(edge.line, Some(original.line));
            assert_eq!(edge.column, Some(original.column));
        }
        let text = |target: &str, key: &str| {
            fan.iter()
                .find(|e| e.target == target)
                .and_then(|e| e.metadata.as_ref())
                .and_then(|m| m.get(key))
                .and_then(|v| v.as_str())
                .map(str::to_string)
        };
        assert_eq!(text(&primary.id, "role").as_deref(), Some("primary"));
        assert_eq!(text(&second.id, "role").as_deref(), Some("second"));
        // The fork stamps `framework` on the primary target's metadata only (index.ts 1832); an also-target carries only its
        // own metadata entry (createEdges, index.ts 2051–2071).
        assert_eq!(text(&primary.id, "framework").as_deref(), Some("configured"));
        assert_eq!(text(&second.id, "framework"), None);
    }),
];
