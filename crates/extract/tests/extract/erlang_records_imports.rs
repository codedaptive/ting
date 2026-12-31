// codechi:test rit
//! `extraction.test.ts` "Record and type extraction" (three cases) and "Import extraction" (one case): records as
//! structs with their fields, `-type`/`-opaque` as aliases with no calls to the type names inside them, `-define` as
//! constants, and the include and import attributes.

use ::shared::NodeKind;

use crate::erlang_support::{extract_erlang, names, CALLS, IMPORTS};

fn names_of(result: &::shared::ExtractionResult, kind: NodeKind) -> Vec<&str> {
    result.nodes.iter().filter(|n| n.kind == kind).map(|n| n.name.as_str()).collect()
}

#[test]
fn records_are_structs_with_their_fields() {
    let code = "-module(m).\n\n-record(state, {\n    store = #{} :: map(),\n    counter = 0 :: non_neg_integer()\n}).\n";
    let result = extract_erlang("src/m.erl", code);
    assert_eq!(names_of(&result, NodeKind::Struct), ["state"]);
    let fields = names_of(&result, NodeKind::Field);
    assert!(fields.contains(&"store"), "{fields:?}");
    assert!(fields.contains(&"counter"), "{fields:?}");
}

#[test]
fn types_and_opaques_are_aliases_and_their_type_expressions_make_no_call_refs() {
    // Type-position expressions parse as `call` nodes: the spec and type subtrees must not leak `calls` refs, not
    // to the bare type names and not to them with an arity (`atom/0`).
    let code = "-module(m).\n\n-type key() :: atom() | binary().\n-opaque handle() :: reference().\n-spec noop(key()) -> ok.\nnoop(_K) -> ok.\n";
    let result = extract_erlang("src/m.erl", code);
    let aliases = names_of(&result, NodeKind::TypeAlias);
    assert!(aliases.contains(&"key"), "{aliases:?}");
    assert!(aliases.contains(&"handle"), "{aliases:?}");
    let typed = ["atom", "binary", "reference", "key"];
    let bogus: Vec<&str> = names(&result, CALLS)
        .into_iter()
        .filter(|name| typed.iter().any(|t| *name == *t || name.starts_with(&format!("{t}/"))))
        .collect();
    assert!(bogus.is_empty(), "type-position calls leaked: {bogus:?}");
}

#[test]
fn define_macros_are_constants() {
    let code = "-module(m).\n\n-define(TIMEOUT, 5000).\n-define(WRAP(X), {ok, X}).\n";
    let result = extract_erlang("src/m.erl", code);
    let consts = names_of(&result, NodeKind::Constant);
    assert!(consts.contains(&"TIMEOUT"), "{consts:?}");
    assert!(consts.contains(&"WRAP"), "{consts:?}");
}

#[test]
fn include_include_lib_and_import_attributes_are_imports() {
    let code = "-module(m).\n\n-include(\"records.hrl\").\n-include_lib(\"kernel/include/logger.hrl\").\n-import(lists, [map/2]).\n";
    let result = extract_erlang("src/m.erl", code);
    let imports = names_of(&result, NodeKind::Import);
    assert!(imports.contains(&"records.hrl"), "{imports:?}");
    assert!(imports.contains(&"kernel/include/logger.hrl"), "{imports:?}");
    assert!(imports.contains(&"lists"), "{imports:?}");
    assert!(names(&result, IMPORTS).contains(&"records.hrl"), "{:?}", names(&result, IMPORTS));
}
