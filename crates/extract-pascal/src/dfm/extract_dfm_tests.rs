// codechi:test rit
use super::extract_dfm;
use ::shared::{EdgeKind, NodeKind, ReferenceKind};

#[test]
fn extracts_components_and_type_signatures() {
    let result = extract_dfm("Form1.dfm", "object Form1: TForm1\n  Left = 0\n  Top = 0\n  Caption = 'My Form'\n  object Button1: TButton\n    Left = 10\n    Top = 10\n    Caption = 'Click Me'\n  end\nend");
    let components: Vec<_> = result.nodes.iter().filter(|n| n.kind == NodeKind::Component).collect();
    assert_eq!(components.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(), ["Form1", "Button1"]);
    assert_eq!(components[1].signature.as_deref(), Some("TButton"));
    assert_eq!(components[1].qualified_name, "Form1.dfm#Button1");
}

#[test]
fn nested_components_have_contains_edges() {
    let result = extract_dfm("Form1.dfm", "object Form1: TForm1\n  object Panel1: TPanel\n    object Label1: TLabel\n      Caption = 'Hello'\n    end\n  end\nend");
    let components: Vec<_> = result.nodes.iter().filter(|n| n.kind == NodeKind::Component).collect();
    assert_eq!(components.len(), 3);
    assert!(result.edges.iter().any(|e| e.source == components[1].id && e.target == components[2].id && e.kind == EdgeKind::Contains));
}

#[test]
fn event_handlers_are_references_from_their_components() {
    let result = extract_dfm("Form1.dfm", "object Form1: TForm1\n  OnCreate = FormCreate\n  OnDestroy = FormDestroy\n  object Button1: TButton\n    OnClick = Button1Click\n  end\nend");
    let refs = &result.unresolved_references;
    assert_eq!(refs.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["FormCreate", "FormDestroy", "Button1Click"]);
    assert!(refs.iter().all(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::References)));
    assert_eq!(refs.iter().map(|r| r.line).collect::<Vec<_>>(), [2, 3, 5]);
    assert_eq!(refs[2].from_node_id, result.nodes[2].id);
}

#[test]
fn skips_parenthesized_multiline_properties() {
    let result = extract_dfm("Form1.dfm", "object Form1: TForm1\n  SQL.Strings = (\n    'SELECT * FROM users'\n    'WHERE active = 1')\n  object Button1: TButton\n    OnClick = Button1Click\n  end\nend");
    assert_eq!(result.nodes.iter().filter(|n| n.kind == NodeKind::Component).count(), 2);
    assert_eq!(result.unresolved_references.len(), 1);
    assert_eq!(result.unresolved_references[0].reference_name, "Button1Click");
}

#[test]
fn inherited_objects_are_components() {
    let result = extract_dfm("Form1.dfm", "inherited Form1: TForm1\n  Caption = 'Inherited Form'\n  object Button1: TButton\n    OnClick = Button1Click\n  end\nend");
    assert_eq!(result.nodes.iter().filter(|n| n.kind == NodeKind::Component).map(|n| n.name.as_str()).collect::<Vec<_>>(), ["Form1", "Button1"]);
}

#[test]
fn skips_item_collection_end_lines() {
    let result = extract_dfm("Form1.dfm", "object Form1: TForm1\n  object StatusBar1: TStatusBar\n    Panels = <\n      item\n        Width = 200\n      end\n      item\n        Width = 200\n      end>\n  end\nend");
    let nodes: Vec<_> = result.nodes.iter().filter(|n| n.kind == NodeKind::Component).collect();
    assert_eq!(nodes.len(), 2);
    assert_eq!((nodes[0].end_line, nodes[1].end_line), (11, 10));
}

#[test]
fn nested_form_ranges_edges_and_events() {
    let source = "inherited Form1: TForm1\n  inline Frame1: TFrame\n    object Button1: TButton\n      Caption = 'Click'\n      Items.Strings = (\n        'First'\n        'Second')\n      Panels = <\n        item\n          Width = 100\n        end\n        item\n          Width = 200\n        end>\n      OnClick = Button1Click\n    end\n    OnEnter = FrameEnter\n  end\n  object Label1: TLabel\n    Caption = 'Sibling'\n  end\nend";
    for path in ["Form1.dfm", "Form1.fmx"] {
        let result = extract_dfm(path, source);
        let nodes = &result.nodes;
        assert_eq!(nodes.iter().filter(|n| n.kind == NodeKind::Component).map(|n| (n.name.as_str(), n.start_line, n.end_line, n.end_column)).collect::<Vec<_>>(), [("Form1", 1, 22, 3), ("Frame1", 2, 18, 5), ("Button1", 3, 16, 7), ("Label1", 19, 21, 5)]);
        assert_eq!(nodes[0].end_line, 22);
        for (parent, child) in [(0, 1), (1, 2), (2, 3), (1, 4)] {
            assert!(result.edges.iter().any(|e| e.source == nodes[parent].id && e.target == nodes[child].id && e.kind == EdgeKind::Contains));
        }
        assert_eq!(result.unresolved_references.iter().map(|r| (r.from_node_id.as_str(), r.reference_name.as_str())).collect::<Vec<_>>(), [(nodes[3].id.as_str(), "Button1Click"), (nodes[2].id.as_str(), "FrameEnter")]);
    }
}

#[test]
fn javascript_whitespace_matches_form_and_event_lines() {
    let result = extract_dfm("Form.dfm", "\u{feff}object Form: TForm\n\u{feff}OnClick = Go\u{feff}\nend");
    assert_eq!(result.nodes.iter().filter(|n| n.kind == NodeKind::Component).map(|n| n.name.as_str()).collect::<Vec<_>>(), ["Form"]);
    assert_eq!(result.unresolved_references.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["Go"]);
}

#[test]
fn file_end_column_counts_utf16_code_units() {
    let result = extract_dfm("Form.dfm", "😀");
    assert_eq!(result.nodes[0].end_column, 2);
}

#[test]
#[ignore = "reads fixtures from disk"]
fn full_main_form_extracts_nine_components() {
    let result = extract_dfm("MainForm.dfm", include_str!("../../fixtures/MainForm.dfm"));
    assert_eq!(result.nodes.iter().filter(|n| n.kind == NodeKind::Component).map(|n| n.name.as_str()).collect::<Vec<_>>(), ["frmMain", "pnlTop", "lblTitle", "btnLogin", "pnlContent", "edtUsername", "edtPassword", "mmoLog", "pnlStatus"]);
}

#[test]
#[ignore = "reads fixtures from disk"]
fn full_main_form_extracts_five_handlers() {
    let result = extract_dfm("MainForm.dfm", include_str!("../../fixtures/MainForm.dfm"));
    assert_eq!(result.unresolved_references.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["FormCreate", "FormDestroy", "btnLoginClick", "edtUsernameChange", "edtPasswordKeyPress"]);
}
