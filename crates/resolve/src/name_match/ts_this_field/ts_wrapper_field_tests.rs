// codechi:test rit
use super::match_ts_this_field_call::match_ts_this_field_call;
use super::ts_field_memo::TsFieldMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::{ResolvedBy, ResolvedRef};
use ::shared::{EdgeKind, Language, NodeKind};

const FILE: &str = "src/wrapper.ts";

fn add(ctx: &mut MemoryContext, kind: NodeKind, name: &str, qn: &str, start: u32, end: u32, signature: Option<&str>) {
    let mut n = node(qn, kind, name, qn, FILE, Language::Typescript, start);
    n.end_line = end;
    n.signature = signature.map(str::to_string);
    ctx.add_node(n);
}

fn fixture(fields: &str, register_signature: &str, angular: bool) -> (MemoryContext, u32) {
    let store = if fields.contains("_store =") { "" } else { " _store: Store;" };
    let import = if angular { "import { inject } from '@angular/core';\n" } else { "" };
    let source = format!("class Emitter {{\n ping() {{}}\n}}\nclass Decoy {{\n ping() {{}}\n}}\nclass Store {{\n add<T>(o: T): T {{ return o; }}\n}}\nclass Base {{\n x: Decoy;\n _a: Decoy;\n a: Decoy;\n _register<T>(o: T): T {{ return o; }}\n}}\nclass Child extends Base {{\n{store}\n{fields}\n run() {{ this.x.ping(); }}\n}}\n{import}class Later {{\n ping() {{}}\n}}\n");
    let lines: Vec<&str> = source.lines().collect();
    let line = |text: &str| -> u32 { (lines.iter().position(|l| l.contains(text)).unwrap() + 1) as u32 };
    let mut ctx = MemoryContext::default();
    ctx.add_file(FILE, &source);
    for (name, start, end) in [
        ("Emitter", 1, 3), ("Decoy", 4, 6), ("Store", 7, 9),
        ("Base", 10, 15), ("Child", 16, line("run()") + 1),
        ("Later", line("class Later"), line("class Later") + 2),
    ] { add(&mut ctx, NodeKind::Class, name, name, start, end, None); }
    for (name, qn, start, sig) in [
        ("ping", "Emitter::ping", 2, None), ("ping", "Decoy::ping", 5, None),
        ("ping", "Later::ping", line("class Later") + 1, None),
        ("add", "Store::add", 8, Some("(o: T): T")),
        ("_register", "Base::_register", 14, Some(register_signature)),
        ("run", "Child::run", line("run()"), None),
    ] { add(&mut ctx, NodeKind::Method, name, qn, start, start, sig); }
    (ctx, line("run()"))
}

fn resolve(ctx: &MemoryContext, line: u32, field: &str) -> Option<ResolvedRef> {
    let r = uref("Child::run", &format!("this.{field}.ping"), EdgeKind::Calls.into(), FILE, Language::Typescript, line);
    match_ts_this_field_call(field, "ping", &r, ctx, &JsImportResolver::new(), &TsFieldMemo::default())
}

fn answer(fields: &str, signature: &str, field: &str) -> Option<ResolvedRef> {
    let (ctx, line) = fixture(fields, signature, false);
    resolve(&ctx, line, field)
}

fn angular_answer(fields: &str) -> Option<ResolvedRef> {
    let (ctx, line) = fixture(fields, "(o: T): T", true);
    resolve(&ctx, line, "x")
}

fn create_instance_answer(declaration: &str) -> Option<ResolvedRef> {
    let (mut ctx, line) = fixture(" x = this.service.createInstance(Emitter);", "(o: T): T", false);
    ctx.add_file("src/factory.ts", declaration);
    let mut factory = node("createInstance", NodeKind::Function, "createInstance", "createInstance", "src/factory.ts", Language::Typescript, 1);
    factory.end_line = 1;
    ctx.add_node(factory);
    resolve(&ctx, line, "x")
}

fn is_target(found: Option<ResolvedRef>, target: &str) {
    assert_eq!(found.map(|r| (r.target_node_id, r.confidence, r.resolved_by)),
        Some((target.to_string(), 0.85, ResolvedBy::InstanceMethod)));
}

// Fork name-matcher.ts:30371-30383,30455-30477,30495-30507,30720-30735.
#[test]
fn zut_wrapper_inherited_method_returns_argument() {
    is_target(answer(" x = this._register(new Emitter());", "(o: T): T", "x"), "Emitter::ping");
}

// Fork :30371-30383,30455-30477,30720-30735.
#[test]
fn zut_wrapper_holder_type_method_returns_argument() {
    is_target(answer(" x = this._store.add(new Emitter());", "(o: T): T", "x"), "Emitter::ping");
}

// Fork :30336-30342,30378-30380,30474-30475,30729-30731.
#[test]
fn zut_unvouched_wrapper_reads_later_line() {
    is_target(answer(" x = this._register(new Emitter());\n x: Later;", "(o: T): Box", "x"), "Later::ping");
}

// Fork :30378-30380,30474-30475,30892-30910.
#[test]
fn zut_unvouched_wrapper_reads_base() {
    is_target(answer(" x = this._register(new Emitter());", "(o: T): Box", "x"), "Decoy::ping");
}

// Fork :30378-30380,30420-30438.
#[test]
fn zut_wrapper_member_same_line_reads_on() {
    is_target(answer(" x = this._register(new Emitter()).event;\n x: Later;", "(o: T): T", "x"), "Later::ping");
}

// Fork :30378-30380,30420-30438.
#[test]
fn zut_wrapper_member_next_line_reads_on() {
    is_target(answer(" x = this._register(new Emitter())\n  .event;\n x: Later;", "(o: T): T", "x"), "Later::ping");
}

// Fork :30378-30382,30396-30399: an unimported injector reads on.
#[test]
fn zut_unvouched_injector_reads_base() {
    is_target(answer(" x = inject(Emitter);", "(o: T): T", "x"), "Decoy::ping");
}

// Fork :30378-30382,30400-30408: the inner unvouched createInstance reads on.
#[test]
fn zut_wrapper_unvouched_create_instance_reads_base() {
    is_target(answer(" x = this._register(this.service.createInstance(Emitter));", "(o: T): T", "x"), "Decoy::ping");
}

// Fork :30378-30382,30396-30399: Angular's imported injector returns its argument type.
#[test]
fn zut_angular_injector_reads_argument_type() {
    is_target(angular_answer(" x = inject(Emitter);"), "Emitter::ping");
}

// Fork :30146-30147,30396-30399: a type argument wins over the token argument.
#[test]
fn zut_angular_injector_reads_type_argument() {
    is_target(angular_answer(" x = inject<Emitter>(Decoy);"), "Emitter::ping");
}

// Fork :30396-30408: an InstanceType-returning declaration vouches for createInstance.
#[test]
fn zut_create_instance_vouched_by_instance_type() {
    is_target(create_instance_answer("function createInstance<T>(c: T): InstanceType<T> {}\n"), "Emitter::ping");
}

// Fork :30400-30408: a declaration without InstanceType does not vouch for createInstance.
#[test]
fn zut_create_instance_without_instance_type_reads_base() {
    is_target(create_instance_answer("function createInstance<T>(c: T): Box<T> {}\n"), "Decoy::ping");
}

// Fork :30396-30399,30470-30475: an injected Store can own the add wrapper.
#[test]
fn zut_injected_holder_vouches_for_wrapper() {
    is_target(angular_answer(" _store = inject(Store);\n x = this._store.add(new Emitter());"), "Emitter::ping");
}

// Fork :30324-30326,30336-30342,30469-30475.
#[test]
fn zut_wrapper_self_cycle_reads_on() {
    is_target(answer(" _a = this._a.add(new Emitter());", "(o: T): T", "_a"), "Decoy::ping");
}

// Fork :30324-30326,30336-30342,30469-30475.
#[test]
fn zut_wrapper_two_field_cycle_reads_on() {
    is_target(answer(" a = this.b.add(new Emitter());\n b = this.a.add(new Emitter());", "(o: T): T", "a"), "Decoy::ping");
}

// Fork :30276-30279,30371-30378: typeof remains unhandled and stops.
#[test]
fn zut_typeof_stops_before_base_decoy() {
    assert!(answer(" x: typeof Emitter;", "(o: T): T", "x").is_none());
}

// Fork :30378-30379,30420-30438: an injector member access is not a declaration.
#[test]
fn zut_injector_member_reads_on() {
    is_target(angular_answer(" x = inject(Emitter).event;\n x: Decoy;"), "Decoy::ping");
}
