// codechi:test rit
//! TypeScript walker fallback contract, from fork 4fdda779.

use super::walker_fallback::walker_fallback;
use ::extract_base::{ExtractCancel, KernelError};
use ::shared::{ExtractionResult, Language, Node, NodeKind, ReferenceKind, Visibility};

fn walk(path: &str, source: &str, language: Language) -> ExtractionResult {
    let result = walker_fallback(path, source, language, KernelError::Defer("defer: test".into()), &ExtractCancel::new());
    assert!(result.is_ok(), "deferred file must be walked: {result:?}");
    result.unwrap()
}

fn node<'a>(result: &'a ExtractionResult, kind: NodeKind, name: &str) -> &'a Node {
    let found = result.nodes.iter().find(|n| n.kind == kind && n.name == name);
    assert!(found.is_some(), "missing {kind:?} {name}");
    found.unwrap()
}

// extraction.test.ts:470
#[test]
fn walker_fallback_ts_function_declaration() {
    let r = walk("payment.ts", "\nexport function processPayment(amount: number): Promise<Receipt> {\n  return stripe.charge(amount);\n}\n", Language::Typescript);
    let f = node(&r, NodeKind::Function, "processPayment");
    assert_eq!(f.language, Language::Typescript);
    assert_eq!(f.is_exported, Some(true));
    assert_eq!(f.signature.as_deref(), Some("(amount: number): Promise<Receipt>"));
}

// extraction.test.ts:493
#[test]
fn walker_fallback_ts_class() {
    let r = walk("service.ts", "export class PaymentService { private stripe: StripeClient; async charge(amount: number): Promise<Receipt> { return this.stripe.charge(amount); } }", Language::Typescript);
    assert_eq!(node(&r, NodeKind::Class, "PaymentService").is_exported, Some(true));
    assert_eq!(node(&r, NodeKind::Method, "charge").is_async, Some(true));
}

// extraction.test.ts:521
#[test]
fn walker_fallback_ts_wrapped_docstrings() {
    let r = walk("doc.ts", "// plain class control\nclass Ledger {}\n// exported class\nexport class Invoice {}\n// export default\nexport default function settle() { return true; }\n// exported arrow const\nexport const refund = (amount: number) => amount;\n// non-export arrow const\nconst audit = (amount: number) => amount;\n", Language::Typescript);
    for (kind, name, doc) in [(NodeKind::Class, "Ledger", "plain class control"), (NodeKind::Class, "Invoice", "exported class"), (NodeKind::Function, "settle", "export default"), (NodeKind::Function, "refund", "exported arrow const"), (NodeKind::Function, "audit", "non-export arrow const")] {
        assert_eq!(node(&r, kind, name).docstring.as_deref(), Some(doc));
    }
}

// extraction.test.ts:546
#[test]
fn walker_fallback_ts_member_docstrings_do_not_inherit_class_comment() {
    let r = walk("box.ts", "// Comment for Box\nexport class Box {\n noComment() {}\n // own comment\n withComment() {}\n}\n", Language::Typescript);
    assert_eq!(node(&r, NodeKind::Class, "Box").docstring.as_deref(), Some("Comment for Box"));
    assert_eq!(node(&r, NodeKind::Method, "noComment").docstring, None);
    assert_eq!(node(&r, NodeKind::Method, "withComment").docstring.as_deref(), Some("own comment"));
}

// extraction.test.ts:604,641
#[test]
fn walker_fallback_ts_interface_members_are_contained() {
    let r = walk("api.d.ts", "export interface PlatformApi { fetchPage(id: string): Promise<string>; version: string; }", Language::Typescript);
    let iface = node(&r, NodeKind::Interface, "PlatformApi");
    assert_eq!(iface.is_exported, Some(true));
    for member in [node(&r, NodeKind::Method, "fetchPage"), node(&r, NodeKind::Property, "version")] {
        assert!(r.edges.iter().any(|e| e.source == iface.id && e.target == member.id && e.kind == ::shared::EdgeKind::Contains));
    }
}

// extraction.test.ts:673
#[test]
fn walker_fallback_ts_type_literal_method_is_not_free_function() {
    let r = walk("t.ts", "export type Handle = { stop(): void; label: string };", Language::Typescript);
    node(&r, NodeKind::TypeAlias, "Handle");
    node(&r, NodeKind::Method, "stop");
    assert!(!r.nodes.iter().any(|n| n.kind == NodeKind::Function && n.name == "stop"));
}

// extraction.test.ts:625,690
#[test]
fn walker_fallback_ts_interface_signature_type_references() {
    let r = walk("MethodForm.ts", "import type { IPage } from '../PromoterList';\nimport type { IOrderField } from '../types';\ninterface MethodForm { value?: Partial<IPage> & Partial<IOrderField>; fetchPage(arg: IPage): IOrderField; }", Language::Typescript);
    for name in ["IPage", "IOrderField"] {
        assert!(r.unresolved_references.iter().any(|x| x.reference_kind == ReferenceKind::Edge(::shared::EdgeKind::References) && x.reference_name == name));
    }
}

// extraction.test.ts:754
#[test]
fn walker_fallback_ts_function_calls() {
    let r = walk("main.ts", "function main() { const result = processData(); console.log(result); }", Language::Typescript);
    assert!(r.unresolved_references.iter().any(|x| x.reference_kind == ReferenceKind::Edge(::shared::EdgeKind::Calls) && x.reference_name == "processData"));
}

// extraction.test.ts:768
#[test]
fn walker_fallback_ts_and_tsx_awaited_generic_calls() {
    for (path, language) in [("user.ts", Language::Typescript), ("user.tsx", Language::Tsx)] {
        let r = walk(path, "export async function awaited() { return await fetchApi<User>(\"/me\"); }", language);
        let f = node(&r, NodeKind::Function, "awaited");
        let calls: Vec<_> = r.unresolved_references.iter().filter(|x| x.from_node_id == f.id && x.reference_kind == ReferenceKind::Edge(::shared::EdgeKind::Calls)).map(|x| x.reference_name.as_str()).collect();
        assert_eq!(calls, ["fetchApi"]);
    }
}

// extraction.test.ts:849,867,884,911
#[test]
fn walker_fallback_ts_arrow_and_function_expression_exports() {
    let r = walk("math.ts", "export const add = (a: number, b: number): number => a + b;\nexport const subtract = (a: number, b: number): number => a - b;\nconst internal = () => 'not exported';\nexport const processData = function(input: string): string { return input.trim(); };", Language::Typescript);
    for name in ["add", "subtract", "processData"] { assert_eq!(node(&r, NodeKind::Function, name).is_exported, Some(true)); }
    assert_ne!(node(&r, NodeKind::Function, "internal").is_exported, Some(true));
    assert!(!r.nodes.iter().any(|n| n.kind == NodeKind::Variable && n.name == "add"));
}

// extraction.test.ts:897
#[test]
fn walker_fallback_ts_anonymous_arrow_is_not_a_function_node() {
    let r = walk("anon.ts", "const items = [1, 2, 3].map((x) => x * 2);", Language::Typescript);
    assert!(!r.nodes.iter().any(|n| n.kind == NodeKind::Function && n.name == "<anonymous>"));
}

// extraction.test.ts:956,978
#[test]
fn walker_fallback_ts_generator_declarations_and_expressions() {
    let r = walk("gens.ts", "function plain() {} function* gen() { yield 2; } async function asyncFn() {} async function* asyncGen() {} const g = function* () {}; const ag = async function* () {}; export const exportedGen = function* () {};", Language::Typescript);
    let mut names: Vec<_> = r.nodes.iter().filter(|n| n.kind == NodeKind::Function).map(|n| n.name.as_str()).collect();
    names.sort();
    assert_eq!(names, ["ag", "asyncFn", "asyncGen", "exportedGen", "g", "gen", "plain"]);
    assert_eq!(node(&r, NodeKind::Function, "exportedGen").is_exported, Some(true));
    assert_ne!(node(&r, NodeKind::Function, "g").is_exported, Some(true));
}

// extraction.test.ts:1007,1025,1042
#[test]
fn walker_fallback_ts_type_alias_exports() {
    let r = walk("config.ts", "export type UnitSystem = 'metric' | 'imperial'; export type DateFormat = 'ISO' | 'US' | 'EU'; type Internal = string;", Language::Typescript);
    let aliases: Vec<_> = r.nodes.iter().filter(|n| n.kind == NodeKind::TypeAlias).collect();
    assert_eq!(aliases.len(), 3);
    assert_eq!(node(&r, NodeKind::TypeAlias, "UnitSystem").is_exported, Some(true));
    assert_eq!(node(&r, NodeKind::TypeAlias, "DateFormat").is_exported, Some(true));
    assert_eq!(node(&r, NodeKind::TypeAlias, "Internal").is_exported, Some(false));
}

// extraction.test.ts:1123,1137,1151,1162,1189,1203,1218
#[test]
fn walker_fallback_ts_constant_initializers() {
    let r = walk("store.ts", "export const useUIStore = create<UIState>((set) => ({ isOpen: false }));\nexport const config = { timeout: 5000 };\nexport const SCREEN_NAMES = ['home'] as const;\nexport const MAX_RETRIES = 3;\nexport const API_VERSION = \"v2\";\nconst internalConfig = { debug: true };\nexport const userSchema = z.object({});\nexport const authMachine = createMachine({});", Language::Typescript);
    for name in ["useUIStore", "config", "SCREEN_NAMES", "MAX_RETRIES", "API_VERSION", "userSchema", "authMachine"] { assert_eq!(node(&r, NodeKind::Constant, name).is_exported, Some(true)); }
    assert_ne!(node(&r, NodeKind::Constant, "internalConfig").is_exported, Some(true));
}

// extraction.test.ts:1236,1267
#[test]
fn walker_fallback_ts_initializer_call_belongs_to_constant() {
    let r = walk("app.ts", "const eager = load();", Language::Typescript);
    let eager = node(&r, NodeKind::Constant, "eager");
    assert!(r.unresolved_references.iter().any(|x| x.from_node_id == eager.id && x.reference_kind == ReferenceKind::Edge(::shared::EdgeKind::Calls) && x.reference_name == "load"));
}

// extraction.test.ts:1325
#[test]
fn walker_fallback_ts_file_node() {
    let r = walk("greeter.ts", "\nexport function greet(name: string): string {\n return \"Hello \" + name;\n}\n", Language::Typescript);
    let f = node(&r, NodeKind::File, "greeter.ts");
    assert_eq!(f.file_path, "greeter.ts");
    assert_eq!(f.language, Language::Typescript);
    assert_eq!(f.start_line, 1);
}

// typescript.ts:18-52, 213-240
#[test]
fn walker_fallback_ts_class_fields_classification_and_call_owners() {
    let r = walk("fields.ts", "class Box { arrow = () => arrowCall(); func = function() { funcCall(); }; wrapped = throttle(() => wrappedCall()); value = 1; }", Language::Typescript);
    for (name, call) in [("arrow", "arrowCall"), ("func", "funcCall"), ("wrapped", "wrappedCall")] {
        let m = node(&r, NodeKind::Method, name);
        assert!(r.unresolved_references.iter().any(|x| x.from_node_id == m.id && x.reference_kind == ReferenceKind::Edge(::shared::EdgeKind::Calls) && x.reference_name == call));
    }
    node(&r, NodeKind::Property, "value");
}

// typescript.ts:193-207,254-285
#[test]
fn walker_fallback_ts_modifiers_abstract_members_and_enum() {
    let r = walk("modifiers.ts", "export abstract class Box { private hidden() {} protected static async run() {} abstract open(): void; } enum Color { Red, Blue = 2 }", Language::Typescript);
    assert_eq!(node(&r, NodeKind::Method, "hidden").visibility, Some(Visibility::Private));
    let run = node(&r, NodeKind::Method, "run");
    assert_eq!(run.visibility, Some(Visibility::Protected));
    assert_eq!(run.is_static, Some(true));
    assert_eq!(run.is_async, Some(true));
    node(&r, NodeKind::Method, "open");
    node(&r, NodeKind::Enum, "Color");
    node(&r, NodeKind::EnumMember, "Red");
    node(&r, NodeKind::EnumMember, "Blue");
}

// typescript.ts:108-183
#[test]
fn walker_fallback_ts_ambient_export_and_function_signatures() {
    let r = walk("ambient.d.ts", "declare module 'x' { interface X {} function fromModule(): void; }\ndeclare global { interface Window {} function globalFn(): void; }\nfunction declared(x: number): string;", Language::Typescript);
    for name in ["X", "Window"] { assert_eq!(node(&r, NodeKind::Interface, name).is_exported, Some(true)); }
    for name in ["fromModule", "globalFn", "declared"] { node(&r, NodeKind::Function, name); }
    let r = walk("overload.ts", "function f(x: number): string; function f(x: number) { return String(x); }", Language::Typescript);
    assert_eq!(r.nodes.iter().filter(|n| n.kind == NodeKind::Function && n.name == "f").count(), 1);
}

// typescript.ts:286-295
#[test]
fn walker_fallback_ts_const_and_let_kinds() {
    let r = walk("vars.ts", "const a = 1; let b = 2;", Language::Typescript);
    node(&r, NodeKind::Constant, "a");
    node(&r, NodeKind::Variable, "b");
}

// extraction.test.ts:2896-2995
#[test]
fn walker_fallback_tsx_import_names_and_signatures() {
    let r = walk("app.tsx", "import React from 'react';\nimport { Bug, Database } from '@phosphor-icons/react';\nimport * as Icons from '@phosphor-icons/react';\nimport './styles.css';\nimport React2, { useState, useEffect } from 'react';\nimport type { FC, ReactNode } from 'react';\nimport { useState as useStateAlias } from 'react';\nimport { helper } from '../utils/helper';", Language::Tsx);
    let imports: Vec<_> = r.nodes.iter().filter(|n| n.kind == NodeKind::Import).map(|n| (n.name.as_str(), n.signature.as_deref().unwrap_or(""))).collect();
    for pair in [("react", "import React from 'react';"), ("@phosphor-icons/react", "import { Bug, Database } from '@phosphor-icons/react';"), ("@phosphor-icons/react", "import * as Icons from '@phosphor-icons/react';"), ("./styles.css", "import './styles.css';"), ("react", "import React2, { useState, useEffect } from 'react';"), ("react", "import type { FC, ReactNode } from 'react';"), ("react", "import { useState as useStateAlias } from 'react';"), ("../utils/helper", "import { helper } from '../utils/helper';")] { assert!(imports.contains(&pair), "missing {pair:?}"); }
    assert_eq!(imports.len(), 8);
}

fn sample(path: &str, language: Language, expected: &[(&str, &str, u32, u32)]) {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/extract/fixtures/walker_tsjs");
    let source = std::fs::read_to_string(root.join(path)).unwrap();
    let r = walk(path, &source, language);
    let mut actual: Vec<_> = r.nodes.iter().filter(|n| n.kind != NodeKind::File).map(|n| (n.kind.as_str(), n.name.as_str(), n.start_line, n.end_line)).collect();
    actual.sort();
    let mut expected = expected.to_vec();
    expected.sort();
    assert_eq!(actual, expected);
}

// extraction.test.ts:706
#[test]
fn walker_fallback_ts_in_body_annotation_reference_owners() {
    let source = "\nimport { Foo } from './types';\n\nexport function build(): void {\n  const items: Foo[] = [];\n  void items;\n}\n\nexport class K {\n  run(): void {\n    const a: Foo = { x: 1 };\n    void a;\n  }\n}\n\nexport const handler = {\n  handle(): void {\n    const b: Foo = { x: 1 };\n    void b;\n  },\n};\n";
    let r = walk("inbody.ts", source, Language::Typescript);
    let refs: Vec<_> = r.unresolved_references.iter().filter(|x| x.reference_kind == ReferenceKind::Edge(::shared::EdgeKind::References) && x.reference_name == "Foo").collect();
    assert!(refs.len() >= 3);
    for reference in refs {
        let owner = r.nodes.iter().find(|n| n.id == reference.from_node_id);
        assert!(owner.is_some());
        assert!(matches!(owner.unwrap().kind, NodeKind::Function | NodeKind::Method));
    }
    assert!(!r.nodes.iter().any(|n| ["items", "a", "b"].contains(&n.name.as_str())));
}

// extraction.test.ts:768
#[test]
fn walker_fallback_ts_awaited_generic_call_names_and_columns() {
    let source = concat!(
        "export async function awaited() { return await fetchApi<User>(\"/me\"); }\n",
        "export async function assigned() { const u = await fetchApi<User>(\"/me\"); return u; }\n",
        "export async function viaNamespace() { return await api.fetchApi<User>(\"/me\"); }\n",
        "export async function viaThis() { return await this.load<User>(\"/me\"); }\n",
    );
    for (path, language) in [("user.ts", Language::Typescript), ("user.tsx", Language::Tsx)] {
        let r = walk(path, source, language);
        let calls: Vec<_> = r.unresolved_references.iter().filter(|x| x.reference_kind == ReferenceKind::Edge(::shared::EdgeKind::Calls)).collect();
        for (name, expected) in [("awaited", "fetchApi"), ("assigned", "fetchApi"), ("viaNamespace", "api.fetchApi"), ("viaThis", "load")] {
            let f = node(&r, NodeKind::Function, name);
            let names: Vec<_> = calls.iter().filter(|x| x.from_node_id == f.id).map(|x| x.reference_name.as_str()).collect();
            assert_eq!(names, [expected]);
        }
        assert!(!calls.iter().any(|x| x.reference_name.starts_with("await")));
        let awaited = node(&r, NodeKind::Function, "awaited");
        let namespace = node(&r, NodeKind::Function, "viaNamespace");
        assert_eq!(calls.iter().find(|x| x.from_node_id == awaited.id).unwrap().column, 47);
        assert_eq!(calls.iter().find(|x| x.from_node_id == namespace.id).unwrap().column, 52);
    }
}

// extraction.test.ts:822
#[test]
fn walker_fallback_ts_awaited_generic_call_chains_and_comments() {
    let source = concat!(
        "export async function chainedParen() { return (await fetchApi<User>(\"/me\")).json(); }\n",
        "export async function chainedThen() { return await api.get<User>(\"/me\").then(r => r); }\n",
        "export async function commented() { return await /* typed */ fetchApi<User>(\"/me\"); }\n",
        "export async function lineCommented() { return await // typed\n fetchApi<User>(\"/me\"); }\n",
        "export async function doubled() { return await await fetchApi<User>(\"/me\"); }\n",
    );
    for (path, language) in [("user.ts", Language::Typescript), ("user.tsx", Language::Tsx)] {
        let r = walk(path, source, language);
        let calls: Vec<_> = r.unresolved_references.iter().filter(|x| x.reference_kind == ReferenceKind::Edge(::shared::EdgeKind::Calls)).collect();
        for (name, expected) in [("commented", &["fetchApi"][..]), ("lineCommented", &["fetchApi"][..]), ("doubled", &["fetchApi"][..]), ("chainedParen", &["fetchApi", "fetchApi().json"][..]), ("chainedThen", &["api.get", "api.get().then"][..])] {
            let f = node(&r, NodeKind::Function, name);
            let mut names: Vec<_> = calls.iter().filter(|x| x.from_node_id == f.id).map(|x| x.reference_name.as_str()).collect();
            names.sort();
            assert_eq!(names, expected);
        }
        assert!(!calls.iter().any(|x| x.reference_name.starts_with("await") || x.reference_name.starts_with("/*") || x.reference_name.starts_with("//")));
    }
}

// extraction.test.ts:1061
#[test]
fn walker_fallback_ts_generic_tuple_contract_names() {
    let source = "\ninterface Service<Name extends string, Req, Resp> { name: Name; }\nexport type MyServiceList = [\n  Service<'query_apply_record', { pageNo: number }, { ok: boolean }>,\n  Service<'apply_confirm', { code: string }, { ok: boolean }>\n];\n";
    let r = walk("services/api.ts", source, Language::Typescript);
    let mut names: Vec<_> = r.nodes.iter().filter(|n| n.kind == NodeKind::Method && n.qualified_name.starts_with("MyServiceList::")).map(|n| n.name.as_str()).collect();
    names.sort();
    assert_eq!(names, ["apply_confirm", "query_apply_record"]);
    let query = node(&r, NodeKind::Method, "query_apply_record");
    assert_eq!(query.qualified_name, "MyServiceList::query_apply_record");
    assert!(query.signature.as_deref().unwrap_or("").contains("Service<'query_apply_record'"));
    let alias = node(&r, NodeKind::TypeAlias, "MyServiceList");
    assert!(r.edges.iter().any(|e| e.kind == ::shared::EdgeKind::Contains && e.source == alias.id && e.target == query.id));
}

// extraction.test.ts:1089
#[test]
fn walker_fallback_ts_generic_type_literal_noise_is_not_indexed() {
    let source = "\ninterface User { id: string; name: string; }\ninterface Service<Name extends string, Req, Resp> { name: Name; }\nexport type Picked = Pick<User, 'id' | 'name'>;\nexport type Rec = Record<'foo' | 'bar', number>;\nexport type Routes = [Service<'/api/users', Pick<User, 'id'>, {}>];\nexport type Names = ['alpha', 'beta'];\n";
    let r = walk("noise.ts", source, Language::Typescript);
    let iface_ids: Vec<_> = r.nodes.iter().filter(|n| n.kind == NodeKind::Interface).map(|n| n.id.as_str()).collect();
    let declared: Vec<_> = r.edges.iter().filter(|e| e.kind == ::shared::EdgeKind::Contains && iface_ids.contains(&e.source.as_str())).map(|e| e.target.as_str()).collect();
    let leaked: Vec<_> = r.nodes.iter().filter(|n| matches!(n.kind, NodeKind::Method | NodeKind::Property) && ["id", "name", "foo", "bar", "alpha", "beta"].contains(&n.name.as_str()) && !declared.contains(&n.id.as_str())).collect();
    assert!(leaked.is_empty(), "unexpected nodes: {leaked:?}");
}

// extraction.test.ts:1273
#[test]
fn walker_fallback_ts_object_initializer_call_owners() {
    let source = "\nconst eager = load();\nconst obj = { handler: () => target(), plain: target() };\nconst list = [() => target()];\nexport const exported = { handler: () => target() };\n";
    let r = walk("app.ts", source, Language::Typescript);
    let mut owners: Vec<_> = r.unresolved_references.iter().filter(|x| x.reference_kind == ReferenceKind::Edge(::shared::EdgeKind::Calls) && x.reference_name == "target").map(|x| {
        let owner = r.nodes.iter().find(|n| n.id == x.from_node_id);
        assert!(owner.is_some());
        let owner = owner.unwrap();
        format!("{}:{}", owner.kind.as_str(), owner.qualified_name)
    }).collect();
    owners.sort();
    assert_eq!(owners, ["constant:list", "constant:obj", "function:exported::handler", "function:obj::handler"]);
}

// extraction.test.ts:1289
fn destructuring_calls(path: &str, language: Language) {
    let source = concat!(
        "const { a } = useFoo(1)\n",
        "let [b, c] = pair()\n",
        "var { d: { e } } = nested()\n",
        "const { f = fallback() } = withDefault()\n",
        "const [g = other(), ...rest] = list()\n",
        "export const { h } = exported()\n",
        "const { i } = await load(() => inArrow())\n",
        "export function probe() { const { j } = inner(); return j }\n",
    );
    let r = walk(path, source, language);
    let mut calls: Vec<_> = r.unresolved_references.iter().filter(|x| x.reference_kind == ReferenceKind::Edge(::shared::EdgeKind::Calls)).map(|x| {
        let owner = r.nodes.iter().find(|n| n.id == x.from_node_id);
        assert!(owner.is_some());
        format!("{}:{}@{}", owner.unwrap().kind.as_str(), x.reference_name, x.line)
    }).collect();
    calls.sort();
    assert_eq!(calls, ["file:exported@6", "file:fallback@4", "file:inArrow@7", "file:list@5", "file:load@7", "file:nested@3", "file:other@5", "file:pair@2", "file:useFoo@1", "file:withDefault@4", "function:inner@8"]);
    assert!(!r.nodes.iter().any(|n| matches!(n.kind, NodeKind::Constant | NodeKind::Variable)));
}

// extraction.test.ts:1289
#[test]
fn walker_fallback_ts_destructuring_calls() { destructuring_calls("app.ts", Language::Typescript); }

// extraction.test.ts:1289
#[test]
fn walker_fallback_tsx_destructuring_calls() { destructuring_calls("app.tsx", Language::Tsx); }

// extraction.test.ts:1289
#[test]
fn walker_fallback_js_destructuring_calls() { destructuring_calls("app.js", Language::Javascript); }

// extraction.test.ts:1289
#[test]
fn walker_fallback_jsx_destructuring_calls() { destructuring_calls("app.jsx", Language::Jsx); }

// extraction.test.ts:1355
#[test]
fn walker_fallback_ts_file_contains_top_level_declarations() {
    let r = walk("fns.ts", "\nexport function foo() {}\nexport function bar() {}\n", Language::Typescript);
    let file = node(&r, NodeKind::File, "fns.ts");
    assert!(r.edges.iter().filter(|e| e.kind == ::shared::EdgeKind::Contains && e.source == file.id).count() >= 2);
}

// Fork 4fdda779 database, src/vanilla.ts.
#[test]
#[ignore = "reads fixtures from disk"]
fn walker_fallback_ts_sample_vanilla() {
    sample("src/vanilla.ts", Language::Typescript, &[
        ("type_alias", "SetStateInternal", 1, 7),
        ("interface", "StoreApi", 9, 14),
        ("property", "setState", 10, 10),
        ("property", "getState", 11, 11),
        ("property", "getInitialState", 12, 12),
        ("property", "subscribe", 13, 13),
        ("type_alias", "ExtractState", 16, 16),
        ("type_alias", "Get", 18, 18),
        ("type_alias", "Mutate", 20, 26),
        ("type_alias", "StateCreator", 28, 37),
        ("property", "$$storeMutators", 37, 37),
        ("interface", "StoreMutators", 40, 40),
        ("type_alias", "StoreMutatorIdentifier", 41, 41),
        ("type_alias", "CreateStore", 43, 51),
        ("type_alias", "CreateStoreImpl", 53, 58),
        ("function", "createStoreImpl", 60, 97),
        ("function", "setState", 66, 81),
        ("function", "getState", 83, 83),
        ("function", "getInitialState", 85, 86),
        ("function", "subscribe", 88, 92),
        ("constant", "createStore", 99, 100),
    ]);
}

// Fork 4fdda779 database, src/react.ts.
#[test]
#[ignore = "reads fixtures from disk"]
fn walker_fallback_ts_sample_react() {
    sample("src/react.ts", Language::Typescript, &[
        ("import", "react", 1, 1),
        ("import", "./vanilla.ts", 2, 2),
        ("import", "./vanilla.ts", 3, 9),
        ("type_alias", "ReadonlyStoreApi", 11, 14),
        ("function", "identity", 16, 16),
        ("function", "useStore", 26, 37),
        ("type_alias", "UseBoundStore", 39, 42),
        ("type_alias", "Create", 44, 51),
        ("function", "createImpl", 53, 61),
        ("function", "useBoundStore", 56, 56),
        ("constant", "create", 63, 64),
    ]);
}

// Fork 4fdda779 database, src/traditional.ts.
#[test]
#[ignore = "reads fixtures from disk"]
fn walker_fallback_ts_sample_traditional() {
    sample("src/traditional.ts", Language::Typescript, &[
        ("import", "react", 1, 1),
        ("import", "use-sync-external-store/shim/with-selector", 2, 2),
        ("import", "./vanilla.ts", 3, 3),
        ("import", "./vanilla.ts", 4, 10),
        ("type_alias", "ReadonlyStoreApi", 14, 17),
        ("function", "identity", 19, 19),
        ("function", "useStoreWithEqualityFn", 31, 45),
        ("type_alias", "UseBoundStoreWithEqualityFn", 47, 53),
        ("type_alias", "CreateWithEqualityFn", 55, 64),
        ("function", "createWithEqualityFnImpl", 66, 80),
        ("function", "useBoundStoreWithEqualityFn", 72, 75),
        ("constant", "createWithEqualityFn", 82, 88),
    ]);
}

// Fork 4fdda779 database, src/middleware/subscribeWithSelector.ts.
#[test]
#[ignore = "reads fixtures from disk"]
fn walker_fallback_ts_sample_subscribe_with_selector() {
    sample("src/middleware/subscribeWithSelector.ts", Language::Typescript, &[
        ("import", "../vanilla.ts", 1, 1),
        ("type_alias", "SubscribeWithSelector", 3, 13),
        ("type_alias", "Write", 15, 15),
        ("type_alias", "WithSelectorSubscribe", 17, 19),
        ("interface", "StoreMutators", 23, 25),
        ("property", "['zustand/subscribeWithSelector']", 24, 24),
        ("type_alias", "StoreSubscribeWithSelector", 28, 40),
        ("property", "subscribe", 29, 39),
        ("type_alias", "SubscribeWithSelectorImpl", 42, 44),
        ("function", "subscribeWithSelectorImpl", 47, 71),
        ("constant", "subscribeWithSelector", 72, 73),
    ]);
}

// Fork 4fdda779 database, tests/ssr.test.tsx.
#[test]
#[ignore = "reads fixtures from disk"]
fn walker_fallback_ts_sample_ssr() {
    sample("tests/ssr.test.tsx", Language::Tsx, &[
        ("import", "react", 1, 1),
        ("import", "@testing-library/react", 2, 2),
        ("import", "react-dom/server", 3, 3),
        ("import", "vitest", 4, 4),
        ("import", "zustand", 5, 5),
        ("interface", "BearStoreState", 7, 9),
        ("property", "bears", 8, 8),
        ("interface", "BearStoreAction", 11, 13),
        ("property", "increasePopulation", 12, 12),
        ("constant", "initialState", 15, 15),
        ("constant", "useBearStore", 16, 19),
        ("function", "Counter", 21, 32),
        ("function", "Component", 75, 78),
    ]);
}
