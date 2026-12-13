//! TypeScript walker fallback contract, from fork 4fdda779.

use extract_fallback::walker_fallback;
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
// extraction.test.ts:768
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
// typescript.ts:18-52, 213-240

mod fields;
mod calls;
mod projects;
