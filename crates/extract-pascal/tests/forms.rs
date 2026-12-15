use extract_pascal::dfm::{extract_dfm, is_form_path};
use shared_model::{EdgeKind, NodeKind, ReferenceKind};

#[test]
fn form_extensions_in_any_case() {
    for path in ["Form.dfm", "src/Main.FMX", "a.b/Form.DfM", "x/a.b.Fmx", "..dfm"] {
        assert!(is_form_path(path), "{path}");
    }
}

#[test]
fn other_extensions_and_dot_files_are_source() {
    // `path.extname('.dfm')` is '' and `path.extname('dir.dfm/Unit')` is ''.
    for path in ["Unit.pas", ".dfm", "src/.fmx", "dir.dfm/Unit", "Form.dfm.bak", "Formdfm", "Form."] {
        assert!(!is_form_path(path), "{path}");
    }
}

#[test]
fn nested_form_ranges_edges_and_events() {
    let source = "inherited Form1: TForm1\n  inline Frame1: TFrame\n    object Button1: TButton\n      Caption = 'Click'\n      Items.Strings = (\n        'First'\n        'Second')\n      Panels = <\n        item\n          Width = 100\n        end\n        item\n          Width = 200\n        end>\n      OnClick = Button1Click\n    end\n    OnEnter = FrameEnter\n  end\n  object Label1: TLabel\n    Caption = 'Sibling'\n  end\nend";
    for path in ["Form1.dfm", "Form1.fmx"] {
        let result = extract_dfm(path, source);
        let nodes = &result.nodes;
        assert_eq!(
            nodes
                .iter()
                .filter(|n| n.kind == NodeKind::Component)
                .map(|n| (n.name.as_str(), n.start_line, n.end_line, n.end_column))
                .collect::<Vec<_>>(),
            [("Form1", 1, 22, 3), ("Frame1", 2, 18, 5), ("Button1", 3, 16, 7), ("Label1", 19, 21, 5)]
        );
        assert_eq!(nodes[0].end_line, 22);
        assert_eq!(nodes[3].signature.as_deref(), Some("TButton"));
        assert_eq!(nodes[3].qualified_name, format!("{path}#Button1"));
        assert!(result
            .unresolved_references
            .iter()
            .all(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::References) && r.column == 0));
        assert_eq!(result.unresolved_references[0].line, 15);
        for (parent, child) in [(0, 1), (1, 2), (2, 3), (1, 4)] {
            assert!(result
                .edges
                .iter()
                .any(|e| e.source == nodes[parent].id && e.target == nodes[child].id && e.kind == EdgeKind::Contains));
        }
        assert_eq!(
            result
                .unresolved_references
                .iter()
                .map(|r| (r.from_node_id.as_str(), r.reference_name.as_str()))
                .collect::<Vec<_>>(),
            [(nodes[3].id.as_str(), "Button1Click"), (nodes[2].id.as_str(), "FrameEnter")]
        );
    }
}

#[test]
fn javascript_whitespace_matches_form_and_event_lines() {
    let result = extract_dfm("Form.dfm", "\u{feff}object Form: TForm\n\u{feff}OnClick = Go\u{feff}\nend");
    assert_eq!(
        result.nodes.iter().filter(|n| n.kind == NodeKind::Component).map(|n| n.name.as_str()).collect::<Vec<_>>(),
        ["Form"]
    );
    assert_eq!(result.unresolved_references.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["Go"]);
}

#[test]
fn an_unclosed_component_ends_at_its_declaration_in_utf16_units() {
    let result = extract_dfm("Form.dfm", "object Root: TForm 😀");
    assert_eq!(result.nodes[0].end_column, 21);
    assert_eq!(result.nodes[1].end_column, 21);
    assert_eq!(result.nodes[1].end_line, 1);
}

#[test]
fn unmatched_ends_and_invalid_handlers_leave_the_file_scope_intact() {
    let result = extract_dfm(
        "Broken.dfm",
        "end\nobject MissingType:\nOn = Invalid\nOnClick = Form.Go\nOnClick = Go;\nOnCreate = Start\n",
    );
    assert!(result.errors.is_empty());
    assert_eq!(result.nodes.len(), 1);
    assert_eq!(result.unresolved_references.len(), 1);
    let handler = &result.unresolved_references[0];
    assert_eq!(handler.from_node_id, result.nodes[0].id);
    assert_eq!(handler.reference_name, "Start");
}
