use resolve_base::types::{ResolvedBy, UnresolvedRef};
use resolve_base::test_support::{node, uref};
use ::resolve_base::context::MemoryContext;
use ::shared::{EdgeKind, Language, NodeKind};
use resolve_exact::match_by_exact_name;
use resolve_go_memo::GoMemo;
use resolve_name_memo::ExactNameMemo;
use resolve_rust_context::RustMemo;

fn add(ctx: &mut MemoryContext, id: &str, kind: NodeKind, name: &str, qn: &str, file: &str, lang: Language, line: u32, end: u32) {
    let mut n = node(id, kind, name, qn, file, lang, line);
    n.end_line = end;
    ctx.add_node(n);
}

fn result(ctx: &MemoryContext, r: &UnresolvedRef) -> Option<(String, f64, ResolvedBy)> {
    match_by_exact_name(r, ctx, &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default())
        .map(|m| (m.target_node_id, m.confidence, m.resolved_by))
}

fn call(file: &str, language: Language, line: u32, column: u32, name: &str) -> UnresolvedRef {
    let mut r = uref("caller", name, EdgeKind::Calls.into(), file, language, line);
    r.column = column;
    r
}

#[test]
fn js_this_call_finds_resolved_supertype_member() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("app/main.js", "class Jn { add(e){} }\nclass $s extends Lr {\n constructor(){ this.add(x); }\n}\n");
    ctx.add_file("lib/base.js", "class Lr { add(e){} }\n");
    add(&mut ctx, "jn-add", NodeKind::Method, "add", "Jn::add", "app/main.js", Language::Javascript, 1, 1);
    add(&mut ctx, "child", NodeKind::Class, "$s", "$s", "app/main.js", Language::Javascript, 2, 4);
    add(&mut ctx, "caller", NodeKind::Method, "constructor", "$s::constructor", "app/main.js", Language::Javascript, 3, 3);
    add(&mut ctx, "base", NodeKind::Class, "Lr", "Lr", "lib/base.js", Language::Javascript, 1, 1);
    add(&mut ctx, "base-add", NodeKind::Method, "add", "Lr::add", "lib/base.js", Language::Javascript, 1, 1);
    ctx.record_supertype("child", "base");
    assert_eq!(result(&ctx, &call("app/main.js", Language::Javascript, 3, 16, "add")), Some(("base-add".into(), 0.9, ResolvedBy::ExactMatch)));
}

#[test]
fn python_self_call_prefers_own_member() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("app.py", "class Other:\n    def save(self): pass\nclass Owner:\n    def run(self):\n        self.save()\n\n\n\n\n\n    def save(self): pass\n");
    add(&mut ctx, "owner", NodeKind::Class, "Owner", "Owner", "app.py", Language::Python, 3, 11);
    add(&mut ctx, "own", NodeKind::Method, "save", "Owner::save", "app.py", Language::Python, 11, 11);
    add(&mut ctx, "caller", NodeKind::Method, "run", "Owner::run", "app.py", Language::Python, 4, 5);
    add(&mut ctx, "wrong", NodeKind::Method, "save", "Other::save", "app.py", Language::Python, 2, 2);
    assert_eq!(result(&ctx, &call("app.py", Language::Python, 5, 8, "save")), Some(("own".into(), 0.9, ResolvedBy::ExactMatch)));
}

#[test]
fn java_concrete_ancestor_beats_interface_declaration() {
    // Fork name-matcher.ts:14326-14345, :14714-14730.
    let mut ctx = MemoryContext::default();
    ctx.add_file("app/Child.java", "class Child extends Mid implements I {\n void run() { this.save(); }\n}\n");
    ctx.add_file("app/I.java", "interface I { void save(); }\n");
    ctx.add_file("app/Mid.java", "class Mid extends Base {}\n");
    ctx.add_file("app/Base.java", "class Base { void save() {} }\n");
    add(&mut ctx, "child", NodeKind::Class, "Child", "Child", "app/Child.java", Language::Java, 1, 3);
    add(&mut ctx, "caller", NodeKind::Method, "run", "Child::run", "app/Child.java", Language::Java, 2, 2);
    add(&mut ctx, "iface", NodeKind::Interface, "I", "I", "app/I.java", Language::Java, 1, 1);
    add(&mut ctx, "iface-save", NodeKind::Method, "save", "I::save", "app/I.java", Language::Java, 1, 1);
    add(&mut ctx, "mid", NodeKind::Class, "Mid", "Mid", "app/Mid.java", Language::Java, 1, 1);
    add(&mut ctx, "base", NodeKind::Class, "Base", "Base", "app/Base.java", Language::Java, 1, 1);
    add(&mut ctx, "base-save", NodeKind::Method, "save", "Base::save", "app/Base.java", Language::Java, 1, 1);
    ctx.record_supertype("child", "iface");
    ctx.record_supertype("child", "mid");
    ctx.record_supertype("mid", "base");
    assert_eq!(result(&ctx, &call("app/Child.java", Language::Java, 2, 14, "save")), Some(("base-save".into(), 0.9, ResolvedBy::ExactMatch)));
}

#[test]
fn guard_js_super_skips_enclosing_member_selection() {
    // Guard: fork name-matcher.ts:14714-14719, js-super-calls.ts:36-43. The step skips a `super.` call site, so ordinary
    // ranking answers here. The driver places such a call earlier, through `match_js_super_call` (fork index.ts:1746),
    // so ordinary ranking is reached only for a call that step cannot place; this test calls the matcher directly.
    let mut ctx = MemoryContext::default();
    ctx.add_file("app.js", "class Other { add(){} }\nclass Owner extends Base {\n run(){ super.add(x); }\n\n\n\n\n\n\n\n add(){}\n}\n");
    add(&mut ctx, "owner", NodeKind::Class, "Owner", "Owner", "app.js", Language::Javascript, 2, 12);
    add(&mut ctx, "own", NodeKind::Method, "add", "Owner::add", "app.js", Language::Javascript, 11, 11);
    add(&mut ctx, "caller", NodeKind::Method, "run", "Owner::run", "app.js", Language::Javascript, 3, 3);
    add(&mut ctx, "near", NodeKind::Method, "add", "Other::add", "app.js", Language::Javascript, 1, 1);
    assert_eq!(result(&ctx, &call("app.js", Language::Javascript, 3, 8, "add")), Some(("near".into(), 0.4, ResolvedBy::ExactMatch)));
}
