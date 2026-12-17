// codechi:test rit
//! JavaScript walker fallback contract, from fork 4fdda779.

use super::walker_fallback::walker_fallback;
use ::extract_base::{ExtractCancel, KernelError};
use ::shared::{EdgeKind, ExtractionResult, Language, NodeKind, ReferenceKind};

fn walk(path: &str, source: &str, language: Language) -> ExtractionResult {
    let result = walker_fallback(path, source, language, KernelError::Defer("defer: test".into()), &ExtractCancel::new());
    assert!(result.is_ok(), "deferred file must be walked: {result:?}");
    result.unwrap()
}

// extraction.test.ts:930
#[test]
fn walker_fallback_js_exported_arrow() {
    let r = walk("api.js", "export const fetchData = async () => { const response = await fetch('/api/data'); return response.json(); };", Language::Javascript);
    let f = r.nodes.iter().find(|n| n.kind == NodeKind::Function && n.name == "fetchData");
    assert!(f.is_some());
    assert_eq!(f.unwrap().is_exported, Some(true));
}

// extraction.test.ts:967,992
#[test]
fn walker_fallback_js_generators() {
    let r = walk("gens.js", "function plain() {} function* gen() {} async function asyncFn() {} async function* asyncGen() {} const g = function* () {}; const ag = async function* () {}; export const exportedGen = function* () {};", Language::Javascript);
    let mut names: Vec<_> = r.nodes.iter().filter(|n| n.kind == NodeKind::Function).map(|n| n.name.as_str()).collect();
    names.sort();
    assert_eq!(names, ["ag", "asyncFn", "asyncGen", "exportedGen", "g", "gen", "plain"]);
    assert_eq!(r.nodes.iter().find(|n| n.name == "exportedGen").unwrap().is_exported, Some(true));
}

// javascript.ts: class field_definition uses the property field; typescript.ts:18-52,213-240
#[test]
fn walker_fallback_js_fields_are_named_classified_and_own_calls() {
    let r = walk("fields.js", "class Box { arrow = () => arrowCall(); func = function() { funcCall(); }; wrapped = throttle(() => wrappedCall()); value = 1; }", Language::Javascript);
    for (name, call) in [("arrow", "arrowCall"), ("func", "funcCall"), ("wrapped", "wrappedCall")] {
        let m = r.nodes.iter().find(|n| n.kind == NodeKind::Method && n.name == name);
        assert!(m.is_some(), "missing method {name}");
        assert!(r.unresolved_references.iter().any(|x| x.from_node_id == m.unwrap().id && x.reference_kind == ReferenceKind::Edge(EdgeKind::Calls) && x.reference_name == call));
    }
    assert!(r.nodes.iter().any(|n| n.kind == NodeKind::Property && n.name == "value"));
}

// javascript.ts: getSignature; extraction.test.ts:2896
#[test]
fn walker_fallback_jsx_signature_and_import() {
    let r = walk("app.jsx", "import React from 'react';\nexport function greet(name) { return <div>{name}</div>; }", Language::Jsx);
    let f = r.nodes.iter().find(|n| n.kind == NodeKind::Function && n.name == "greet");
    assert!(f.is_some());
    assert_eq!(f.unwrap().signature.as_deref(), Some("(name)"));
    let i = r.nodes.iter().find(|n| n.kind == NodeKind::Import && n.name == "react");
    assert!(i.is_some());
    assert_eq!(i.unwrap().signature.as_deref(), Some("import React from 'react';"));
}
