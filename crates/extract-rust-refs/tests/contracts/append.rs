use extract_rust_refs::append_rust_macro_calls;
use ::shared::{EdgeKind, Language, NodeKind, ReferenceKind, UnresolvedReference};

#[test]
fn appended_refs_keep_kernel_shape_order_and_original_results() {
    let source = "fn owner() {\n    outside();\n    m!(first());\n    m!(second());\n}\n";
    let mut result = extract_kernel::extract_file("shape.rs", source, Language::Rust).unwrap();
    let original = result.clone();
    append_rust_macro_calls(&mut result, source);
    assert_eq!(result.nodes, original.nodes);
    assert_eq!(result.edges, original.edges);
    assert_eq!(
        &result.unresolved_references[..original.unresolved_references.len()],
        original.unresolved_references
    );
    let appended = &result.unresolved_references[original.unresolved_references.len()..];
    assert_eq!(appended.len(), 2);
    for (reference, name, line, column) in [
        (&appended[0], "first", 3, 7),
        (&appended[1], "second", 4, 7),
    ] {
        assert_eq!(
            (
                reference.reference_name.as_str(),
                reference.line,
                reference.column
            ),
            (name, line, column)
        );
        assert_eq!(
            reference.reference_kind,
            ReferenceKind::Edge(EdgeKind::Calls)
        );
        assert_eq!(
            (
                reference.file_path.as_ref(),
                reference.language,
                reference.candidates.as_ref(),
                reference.row_id
            ),
            (None, None, None, None)
        );
        let owner = result
            .nodes
            .iter()
            .find(|node| node.id == reference.from_node_id)
            .unwrap();
        assert_eq!(
            (owner.kind, owner.name.as_str()),
            (NodeKind::Function, "owner")
        );
    }
}

#[test]
fn excessive_macro_nesting_leaves_result_unchanged() {
    let mut result =
        extract_kernel::extract_file("clean.rs", "fn clean() { existing(); }", Language::Rust).unwrap();
    assert!(!result.unresolved_references.is_empty());
    let original = result.clone();
    let source = format!(
        "fn f() {{ m!({}g(){}); }}",
        "(".repeat(200_000),
        ")".repeat(200_000)
    );

    append_rust_macro_calls(&mut result, &source);

    assert_eq!(result.unresolved_references, original.unresolved_references);
    assert_eq!(result.nodes, original.nodes);
    assert_eq!(result.edges, original.edges);
}

#[test]
fn missing_file_node_prevents_all_appends() {
    let source = "fn owner() { m!(call()); }";
    let mut result = extract_kernel::extract_file("no_file.rs", source, Language::Rust).unwrap();
    result.nodes.retain(|node| node.kind != NodeKind::File);
    let original = result.clone();
    append_rust_macro_calls(&mut result, source);
    assert_eq!(result.unresolved_references, original.unresolved_references);
    assert_eq!(result.nodes, original.nodes);
    assert_eq!(result.edges, original.edges);
}

#[test]
fn call_already_held_as_calls_ref_is_not_appended_again() {
    let source = "fn owner() {\n    m!(first());\n}\n";
    let calls = ReferenceKind::Edge(EdgeKind::Calls);
    let references = ReferenceKind::Edge(EdgeKind::References);
    // Each row: the `first` refs (kind, column on line 2) the result holds before the pass, and the (line, column)
    // of every `first` ref after it.
    let rows: [(&str, &[(ReferenceKind, u32)], &[(u32, u32)]); 4] = [
        ("held at the call's place", &[(calls, 7)], &[(2, 7)]),
        ("not held", &[], &[(2, 7)]),
        ("held at another column", &[(calls, 8)], &[(2, 8), (2, 7)]),
        ("held as a non-call ref", &[(references, 7)], &[(2, 7), (2, 7)]),
    ];
    for (row, held, expected) in rows {
        let mut result = extract_kernel::extract_file("held.rs", source, Language::Rust).unwrap();
        result.unresolved_references.retain(|r| r.reference_name != "first");
        let owner = result
            .nodes
            .iter()
            .find(|node| node.name == "owner")
            .unwrap()
            .id
            .clone();
        for (kind, column) in held {
            result.unresolved_references.push(UnresolvedReference {
                from_node_id: owner.clone(),
                reference_name: "first".to_string(),
                reference_kind: *kind,
                line: 2,
                column: *column,
                file_path: None,
                language: None,
                candidates: None,
                row_id: None,
                ..Default::default()
            });
        }
        append_rust_macro_calls(&mut result, source);
        let found: Vec<(u32, u32)> = result
            .unresolved_references
            .iter()
            .filter(|r| r.reference_name == "first")
            .map(|r| (r.line, r.column))
            .collect();
        assert_eq!(found, expected, "{row}");
    }
}
