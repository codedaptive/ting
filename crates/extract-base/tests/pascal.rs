//! A hook-free Pascal configuration and assertions for walker tests.

use ::shared_model::{EdgeKind, ExtractionResult, Node, NodeKind, ReferenceKind};
use extract_base::tree_sitter::LanguageExtractor;
use extract_base::tree_sitter::extract_tree_sitter;

#[path = "support/checked.rs"]
mod checked;
use extract_probes::PascalTestExtractor;
fn node<'a>(result: &'a ExtractionResult, kind: NodeKind, qn: &str, start: u32, end: u32) -> &'a Node {
    let matching: Vec<_> = result
        .nodes
        .iter()
        .filter(|n| n.kind == kind && n.qualified_name == qn)
        .collect();
    assert_eq!(matching.len(), 1, "expected one {kind:?} {qn}: {:?}", result.nodes);
    let found = matching[0];
    assert_eq!((found.start_line, found.end_line), (start, end));
    found
}

fn contains(result: &ExtractionResult, parent: &Node, child: &Node) {
    assert!(result
        .edges
        .iter()
        .any(|e| e.kind == EdgeKind::Contains && e.source == parent.id && e.target == child.id));
}

fn reference(result: &ExtractionResult, parent: &Node, name: &str, kind: EdgeKind, line: u32) {
    assert!(
        result.unresolved_references.iter().any(|r| r.from_node_id == parent.id
            && r.reference_name == name
            && r.reference_kind == ReferenceKind::Edge(kind)
            && r.line == line),
        "missing {kind:?} {name} at {line}: {:?}",
        result.unresolved_references
    );
}
#[test]
fn pascal_qualified_implementation_calls_belong_to_matching_method_not_namesake() {
    let result = checked::extract("Test.pas", "unit Test;\ninterface\ntype\n  TFoo = class\n    procedure Bar;\n  end;\n  TOther = class\n    procedure Bar;\n  end;\nimplementation\nprocedure TOther.Bar;\nbegin\n  WriteLn('hello');\nend;\nend.", PascalTestExtractor);
    let owner = node(&result, NodeKind::Class, "TOther", 7, 9);
    let method = node(&result, NodeKind::Method, "TOther::Bar", 8, 8);
    let namesake = node(&result, NodeKind::Method, "TFoo::Bar", 5, 5);
    assert_eq!(method.name, "Bar");
    contains(&result, owner, method);
    reference(&result, method, "WriteLn", EdgeKind::Calls, 13);
    assert!(!result
        .unresolved_references
        .iter()
        .any(|r| r.from_node_id == namesake.id && r.reference_name == "WriteLn"));
    assert_eq!(
        result
            .nodes
            .iter()
            .filter(|n| n.kind == NodeKind::Method && n.name == "Bar")
            .count(),
        2
    );
}

use std::collections::HashMap;

/// Each reference as `from name kind line:column`, its source node written `kind:qualified_name`, sorted.
fn reference_rows(result: &ExtractionResult) -> Vec<String> {
    let names: HashMap<&str, String> = result
        .nodes
        .iter()
        .map(|n| (n.id.as_str(), format!("{}:{}", n.kind.as_str(), n.qualified_name)))
        .collect();
    let mut rows: Vec<String> = result
        .unresolved_references
        .iter()
        .map(|r| {
            let from = names.get(r.from_node_id.as_str()).map_or("?", String::as_str);
            format!(
                "{from} {} {} {}:{}",
                r.reference_name,
                r.reference_kind.as_str(),
                r.line,
                r.column
            )
        })
        .collect();
    rows.sort();
    rows
}

/// `expected` sorted, to compare with `reference_rows`.
fn sorted(expected: &[&str]) -> Vec<String> {
    let mut rows: Vec<String> = expected.iter().map(|row| row.to_string()).collect();
    rows.sort();
    rows
}
#[test]
fn pascal_name_reads_respect_routine_and_with_scopes() {
    let source = "unit Test;\ninterface\ntype\n  TFoo = class\n    FCount: Integer;\n    procedure Run;\n  end;\n\
                  implementation\nprocedure TFoo.Run;\nvar Local: TFoo;\nbegin\n  Before;\n  if Ready then Work(Local.Value);\n  \
                  FCount := Compute + Local.Value;\n  OnClick := ButtonClick;\n  X := GetList.Count;\n  y := counter;\nend;\nend.";
    let expected = [
        "method:TFoo::Run {call@TFoo}.Before references 12:2",
        "method:TFoo::Run Work calls 13:16",
        "method:TFoo::Run {read@TFoo}.:TFoo.Value references 13:21",
        "method:TFoo::Run {read@TFoo}.:TFoo.Value references 14:22",
        "method:TFoo::Run {read=X@TFoo}.GetList.Count references 16:7",
        "method:TFoo::Run {read@TFoo}.Ready references 13:5",
        "method:TFoo::Run {read@TFoo}.Compute references 14:12",
        "method:TFoo::Run {ref=OnClick@TFoo}.ButtonClick references 15:13",
        "method:TFoo::Run {recv@TFoo}.GetList references 16:7",
    ];
    assert_eq!(reference_rows(&checked::extract("Test.pas", source, PascalTestExtractor)), sorted(&expected));

    let source = "program P;\nvar Obj: TObj;\nbegin\n  with Obj do\n  begin\n    Ready;\n    OnClick := Handler;\n    \
                  Self.Panel.Clear;\n    Panel.Items.Clear;\n    Total := Count;\n  end;\nend.";
    let expected = [
        "file:Test.pas {call}.Self.Panel.Clear references 8:4",
        "file:Test.pas {ref}.Handler references 7:15",
    ];
    assert_eq!(reference_rows(&checked::extract("Test.pas", source, PascalTestExtractor)), sorted(&expected));
}

#[test]
fn a_broken_body_recovers_the_class_from_its_header_and_releases_it_at_the_next_routine() {
    let source="unit Test;\ninterface\nimplementation\nprocedure TFoo.Bar(A: TList);\nvar B: TPanel;\nbegin\n  A.Items.Clear;\n  Ready;\n  X := ) ;\nend;\nprocedure Free;\nbegin\n  Done;\nend;\nend.";
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&PascalTestExtractor.grammar()).unwrap();
    assert!(parser.parse(source, None).unwrap().root_node().has_error());
    let result = extract_tree_sitter("Test.pas", source, &PascalTestExtractor);
    let rows = reference_rows(&result);
    assert!(rows.iter().any(|r| r.contains("{call@TFoo}.Ready")), "{rows:?}");
    assert!(rows.iter().any(|r| r.contains("{call}.Done")), "{rows:?}");
    assert!(!rows.iter().any(|r| r.contains(".Bar ") || r.contains(".Free ")), "{rows:?}");
}
