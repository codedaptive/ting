//! VB.NET extraction cases from fork extraction.test.ts.
use ::shared_model::NodeKind;
use super::vbnet_support::{extract, node, reference, SAMPLE};

// extraction.test.ts:12350-12358
#[test]
fn types_and_members_ignore_keyword_case() {
    let r = extract(SAMPLE);
    for name in ["EntityBase", "Invoice", "Helpers"] { node(&r, NodeKind::Class, name); }
    node(&r, NodeKind::Interface, "IRepository");
    node(&r, NodeKind::Struct, "Money");
    node(&r, NodeKind::Enum, "InvoiceState");
    for name in ["Draft", "Sent", "Paid"] { node(&r, NodeKind::EnumMember, name); }
    for name in ["GetById", "AddLine", "Validate", "Twice", "Run"] { node(&r, NodeKind::Method, name); }
    for name in ["Id", "State"] { node(&r, NodeKind::Property, name); }
    for name in ["_lines", "MaxLines", "Paid"] {
        assert!(r.nodes.iter().any(|n| (n.kind == NodeKind::Field || n.kind == NodeKind::Constant) && n.name == name), "missing field {name}");
    }
}

// extraction.test.ts:12372-12376
#[test]
fn zit_vbnet_namespace_qualification() {
    assert!(node(&extract(SAMPLE), NodeKind::Class, "Invoice").qualified_name.contains("Acme.Billing"));
}

// extraction.test.ts:12378-12384
#[test]
fn references_keep_their_kinds_and_names() {
    let r = extract(SAMPLE);
    reference(&r, "extends", "EntityBase");
    reference(&r, "implements", "IRepository");
    for name in ["_lines.Add", "Validate", "Helpers.Twice"] { reference(&r, "calls", name); }
    reference(&r, "instantiates", "Invoice");
    for r in r.unresolved_references.iter().filter(|r| r.reference_kind.as_str() == "instantiates") {
        assert!(!r.reference_name.contains('(') && !r.reference_name.split_whitespace().any(|w| w == "Of"), "{:?}", r);
    }
    for name in ["System", "System.Collections.Generic"] { node(&r, NodeKind::Import, name); }
}

// extraction.test.ts:12411-12416
#[test]
fn zit_vbnet_no_trailing_newline() {
    let r = extract("Class Tail\n    Sub Go()\n        Log(\"x\")\n    End Sub\nEnd Class");
    node(&r, NodeKind::Class, "Tail");
    node(&r, NodeKind::Method, "Go");
}

#[test]
fn zut_an_alias_is_skipped_for_the_namespace_it_names() {
    let result = extract("Imports Gen = System.Collections.Generic\n");
    let imports: Vec<_> = result.nodes.iter()
        .filter(|n| n.kind == NodeKind::Import)
        .map(|n| n.name.as_str())
        .collect();
    assert_eq!(imports, ["System.Collections.Generic"]);
}
