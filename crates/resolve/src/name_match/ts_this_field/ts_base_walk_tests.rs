// codechi:test rit
use super::match_ts_this_field_call::match_ts_this_field_call;
use super::ts_field_memo::TsFieldMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::{ResolvedBy, ResolvedRef};
use ::shared::{EdgeKind, Language, NodeKind};

fn add(ctx: &mut MemoryContext, file: &str, kind: NodeKind, name: &str, qn: &str, start: u32, end: u32) {
    let mut n = node(qn, kind, name, qn, file, Language::Typescript, start);
    n.end_line = end;
    n.is_exported = Some(true);
    ctx.add_node(n);
}

fn same_file() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    let file = "src/same_file.ts";
    ctx.add_file(file, SAME_FILE);
    for (name, start, end, kind) in [
        ("Mailer", 1, 3, NodeKind::Class), ("Shipper", 5, 7, NodeKind::Class),
        ("Holder", 9, 14, NodeKind::Class), ("Child", 16, 23, NodeKind::Class),
        ("EngineBase", 25, 27, NodeKind::Class), ("Stoppable", 29, 31, NodeKind::Interface),
        ("Engine", 33, 35, NodeKind::Class), ("Garage", 37, 39, NodeKind::Class),
        ("Mechanic", 41, 45, NodeKind::Class),
    ] { add(&mut ctx, file, kind, name, name, start, end); }
    for (name, qn, start, end) in [
        ("send", "Mailer::send", 2, 2), ("ship", "Shipper::ship", 6, 6),
        ("notify", "Child::notify", 17, 19), ("deliver", "Child::deliver", 20, 22),
        ("start", "EngineBase::start", 26, 26), ("halt", "Stoppable::halt", 30, 30),
        ("halt", "Engine::halt", 34, 34), ("fix", "Mechanic::fix", 42, 44),
    ] { add(&mut ctx, file, NodeKind::Method, name, qn, start, end); }
    ctx
}

fn depth() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    let file = "src/depth.ts";
    ctx.add_file(file, DEPTH);
    add(&mut ctx, file, NodeKind::Class, "Probe", "Probe", 1, 3);
    add(&mut ctx, file, NodeKind::Method, "ping", "Probe::ping", 2, 2);
    add(&mut ctx, file, NodeKind::Class, "Decoy", "Decoy", 5, 7);
    add(&mut ctx, file, NodeKind::Method, "ping", "Decoy::ping", 6, 6);
    for i in 0..=11 {
        let name = format!("Tool{i}");
        let start = 9 + i * 3 + u32::from(i == 11);
        add(&mut ctx, file, NodeKind::Class, &name, &name, start, if i >= 10 { start + 2 } else { start + 1 });
    }
    add(&mut ctx, file, NodeKind::Method, "use10", "Tool10::use10", 40, 40);
    add(&mut ctx, file, NodeKind::Method, "use11", "Tool11::use11", 44, 44);
    for i in 0..=11 {
        let name = format!("Level{i}");
        let start = if i == 0 { 47 } else { 57 + (i - 1) * 3 + u32::from(i == 11) };
        let end = if i == 0 { 55 } else if i >= 10 { start + 2 } else { start + 1 };
        add(&mut ctx, file, NodeKind::Class, &name, &name, start, end);
    }
    add(&mut ctx, file, NodeKind::Method, "climb", "Level0::climb", 49, 54);
    ctx
}

fn more() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    let file = "src/more.ts";
    ctx.add_file(file, MORE);
    for (name, start, end, kind) in [
        ("Runner", 1, 3, NodeKind::Interface), ("Motor", 5, 7, NodeKind::Class),
        ("Bay", 9, 11, NodeKind::Class), ("Pilot", 13, 17, NodeKind::Class),
        ("Radio", 19, 21, NodeKind::Class), ("Phone", 23, 25, NodeKind::Class),
        ("Desk", 27, 29, NodeKind::Class), ("Clerk", 31, 36, NodeKind::Class),
        ("Widget", 38, 40, NodeKind::Class), ("WidgetBase", 42, 44, NodeKind::Class),
        ("Button", 46, 48, NodeKind::Class), ("Panel", 50, 52, NodeKind::Class),
        ("Screen", 54, 58, NodeKind::Class),
    ] { add(&mut ctx, file, kind, name, name, start, end); }
    for (name, qn, start, end, kind) in [
        ("go", "Runner::go", 2, 2, NodeKind::Method), ("spin", "Motor::spin", 6, 6, NodeKind::Method),
        ("drive", "Pilot::drive", 14, 16, NodeKind::Method), ("tune", "Radio::tune", 20, 20, NodeKind::Method),
        ("tune", "Phone::tune", 24, 24, NodeKind::Method), ("work", "Clerk::work", 33, 35, NodeKind::Method),
        ("click", "Widget::click", 39, 39, NodeKind::Property), ("press", "WidgetBase::press", 43, 43, NodeKind::Method),
        ("press", "Button::press", 47, 47, NodeKind::Property), ("tap", "Screen::tap", 55, 57, NodeKind::Method),
    ] { add(&mut ctx, file, kind, name, qn, start, end); }
    add(&mut ctx, file, NodeKind::Method, "press", "Decoy::press", 60, 60);
    ctx.record_supertype("Button", "WidgetBase");
    ctx
}

fn answer(ctx: &MemoryContext, file: &str, caller: &str, line: u32, field: &str, method: &str) -> Option<ResolvedRef> {
    let r = uref(caller, &format!("this.{field}.{method}"), EdgeKind::Calls.into(), file, Language::Typescript, line);
    match_ts_this_field_call(field, method, &r, ctx, &JsImportResolver::new(), &TsFieldMemo::default())
}

fn is_target(found: Option<ResolvedRef>, target: &str) {
    assert_eq!(
        found.map(|r| (r.target_node_id, r.confidence, r.resolved_by)),
        Some((target.to_string(), 0.85, ResolvedBy::InstanceMethod)),
    );
}

// Fork :30892-30910, :31028-31030, :31041.
#[test] fn zut_base_walk_typed_inherited_field() {
    is_target(answer(&same_file(), "src/same_file.ts", "Child::notify", 18, "mailer", "send"), "Mailer::send");
}
// Fork :30892-30910, constructor parameter property.
#[test] fn zut_base_walk_constructor_field() {
    is_target(answer(&same_file(), "src/same_file.ts", "Child::deliver", 21, "shipper", "ship"), "Shipper::ship");
}
// Fork :30892-30910 finds the field on the base; :30600-30627 finds the method on the type's base.
#[test] fn zut_base_walk_inherited_field_and_type_method() {
    is_target(answer(&same_file(), "src/same_file.ts", "Mechanic::fix", 43, "engine", "start"), "EngineBase::start");
}
// Fork :30488, :30892-30910, depth 10 is included.
#[test] fn zut_base_walk_field_depth_ten() {
    is_target(answer(&depth(), "src/depth.ts", "Level0::climb", 50, "p10", "ping"), "Probe::ping");
}
// Fork :30488, :30892-30910, depth 11 is excluded.
#[test] fn zut_base_walk_field_depth_eleven() {
    assert!(answer(&depth(), "src/depth.ts", "Level0::climb", 51, "p11", "ping").is_none());
}
// Fork :30488, :30600-30627, depth 10 is included.
#[test] fn zut_base_walk_method_depth_ten() {
    is_target(answer(&depth(), "src/depth.ts", "Level0::climb", 52, "tool", "use10"), "Tool10::use10");
}
// Fork :30488, :30600-30627, depth 11 is excluded.
#[test] fn zut_base_walk_method_depth_eleven() {
    assert!(answer(&depth(), "src/depth.ts", "Level0::climb", 53, "tool", "use11").is_none());
}
// Fork :30600-30627 follows implements after extends.
#[test] fn zut_base_walk_implemented_interface() {
    is_target(answer(&more(), "src/more.ts", "Pilot::drive", 15, "motor", "go"), "Runner::go");
}
// Fork :30892-30910 picks the nearest declaration.
#[test] fn zut_base_walk_nearest_field_shadows_base() {
    is_target(answer(&more(), "src/more.ts", "Clerk::work", 34, "gadget", "tune"), "Phone::tune");
}
// Fork :31068: past Button's `press` property, resolveMethodOnType answers WidgetBase::press.
#[test]
fn zut_base_walk_property_on_type_falls_back_to_base_method() {
    is_target(answer(&more(), "src/more.ts", "Screen::tap", 56, "button", "press"), "WidgetBase::press");
}
// Fork :30378-30382 reads Child's unvouched `this._register(...)` wrapper as null, so tsFieldDeclaration and
// tsFieldThroughBases read on to Base's `x: Decoy`.
#[test]
fn zut_base_walk_unvouched_wrapper_reads_on_to_base() {
    let mut ctx = MemoryContext::default();
    let file = "src/unhandled.ts";
    ctx.add_file(file, "class Tool {\n use() {}\n}\nclass Base {\n x: Decoy;\n}\nclass Child extends Base {\n x = this._register(new Tool());\n run() { this.x.use(); }\n}\nclass Decoy {\n use() {}\n}\n");
    for (name, start, end) in [("Tool", 1, 3), ("Base", 4, 6), ("Child", 7, 10), ("Decoy", 11, 13)] {
        add(&mut ctx, file, NodeKind::Class, name, name, start, end);
    }
    add(&mut ctx, file, NodeKind::Method, "use", "Tool::use", 2, 2);
    add(&mut ctx, file, NodeKind::Method, "use", "Decoy::use", 12, 12);
    add(&mut ctx, file, NodeKind::Method, "run", "Child::run", 9, 9);
    is_target(answer(&ctx, file, "Child::run", 9, "x", "use"), "Decoy::use");
}

const SAME_FILE: &str = r#"export class Mailer {
  send(): void {}
}

export class Shipper {
  ship(): void {}
}

class Holder {
  private mailer: Mailer;
  constructor(private shipper: Shipper) {
    this.mailer = new Mailer();
  }
}

export class Child extends Holder {
  notify(): void {
    this.mailer.send();
  }
  deliver(): void {
    this.shipper.ship();
  }
}

export class EngineBase {
  start(): void {}
}

export interface Stoppable {
  halt(): void;
}

export class Engine extends EngineBase implements Stoppable {
  halt(): void {}
}

class Garage {
  private engine: Engine;
}

export class Mechanic extends Garage {
  fix(): void {
    this.engine.start();
  }
}
"#;

const DEPTH: &str = r#"export class Probe {
  ping(): void {}
}

export class Decoy {
  ping(): void {}
}

class Tool0 extends Tool1 {
}

class Tool1 extends Tool2 {
}

class Tool2 extends Tool3 {
}

class Tool3 extends Tool4 {
}

class Tool4 extends Tool5 {
}

class Tool5 extends Tool6 {
}

class Tool6 extends Tool7 {
}

class Tool7 extends Tool8 {
}

class Tool8 extends Tool9 {
}

class Tool9 extends Tool10 {
}

class Tool10 extends Tool11 {
  use10(): void {}
}

class Tool11 {
  use11(): void {}
}

export class Level0 extends Level1 {
  private tool: Tool0;
  climb(): void {
    this.p10.ping();
    this.p11.ping();
    this.tool.use10();
    this.tool.use11();
  }
}

export class Level1 extends Level2 {
}

export class Level2 extends Level3 {
}

export class Level3 extends Level4 {
}

export class Level4 extends Level5 {
}

export class Level5 extends Level6 {
}

export class Level6 extends Level7 {
}

export class Level7 extends Level8 {
}

export class Level8 extends Level9 {
}

export class Level9 extends Level10 {
}

export class Level10 extends Level11 {
  protected p10: Probe;
}

export class Level11 {
  protected p11: Probe;
}
"#;

const MORE: &str = r#"export interface Runner {
  go(): void;
}

export class Motor implements Runner {
  spin(): void {}
}

class Bay {
  private motor: Motor;
}

export class Pilot extends Bay {
  drive(): void {
    this.motor.go();
  }
}

export class Radio {
  tune(): void {}
}

export class Phone {
  tune(): void {}
}

class Desk {
  protected gadget: Radio;
}

export class Clerk extends Desk {
  private gadget: Phone;
  work(): void {
    this.gadget.tune();
  }
}

export class Widget {
  click: () => void;
}

export class WidgetBase {
  press(): void {}
}

export class Button extends WidgetBase {
  press: () => void;
}

class Panel {
  private button: Button;
}

export class Screen extends Panel {
  tap(): void {
    this.button.press();
  }
}
"#;
