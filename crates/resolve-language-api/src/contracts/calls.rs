//! Calls where declining, keeping the first overload or accepting a namesake would be wrong.
use super::*;

pub(super) fn check<C: ResolutionContext>(rule: &dyn LanguageResolver, lang: Language, build: Build<C>) {
    use Language::*;
    match lang {
        Erlang => {
            let mut fun = node("two", NodeKind::Function, "run", "m::run/2", "m.erl", lang, 1);
            let r = call(lang, "run/2", "m.erl", 2);
            let ctx = build(vec![fun.clone()], &[], &[]);
            assert_eq!(rule.direct(&r, &ctx).flatten().unwrap().target_node_id, "two");
            fun.qualified_name = "m::run/12".into();
            assert_eq!(rule.direct(&r, &build(vec![fun], &[], &[])), Some(None));
        }
        Cpp => {
            let mut ctor = method(lang, "ctor", "Box::Box", "a.cpp", 2);
            ctor.signature = Some("(int value)".into());
            let ctx = build(vec![class(lang, "Box", "a.cpp", 1), ctor], &[], &[]);
            let r = call(lang, "Box::Box/1", "a.cpp", 3);
            assert_eq!(rule.direct(&r, &ctx).flatten().unwrap().target_node_id, "ctor");
        }
        Swift => swift(rule, build),
        Kotlin | Scala => {
            let a = method(lang, "zero", "Box::run", "overloads", 1);
            let b = method(lang, "one", "Box::run", "overloads", 2);
            let ctx = build(vec![a, b], &[("overloads", "fun run() {}\nfun run(x: Int) {}\nrun(1)")], &[]);
            let r = call(lang, "run", "overloads", 3);
            let found = ResolvedRef::new(&r, "zero", 0.9, ResolvedBy::ExactMatch);
            assert_eq!(rule.retarget(found, &r, &ctx).target_node_id, "one");
        }
        Go | Typescript => {
            let ctx = build(vec![method(lang, "other", "Other::run", "other", 1)], &[], &[]);
            let name = if lang == Go { "box.field.run" } else { "this.field.run" };
            assert_eq!(rule.priority(&call(lang, name, "site", 1), &ctx), Some(None));
        }
        Java => {
            let r = call(lang, "box.run", "Call.java", 2);
            let ctx = build(vec![class(lang, "Box", "Box.java", 1), method(lang, "run", "Box::run", "Box.java", 2)],
                &[("Call.java", "void f(Box box) {\nbox.run();\n}")], &[]);
            assert_eq!(rule.priority(&r, &ctx).flatten().unwrap().target_node_id, "run");
        }
        Arkts => {
            let mut f = node("style", NodeKind::Function, "run", "run", "a.ets", lang, 2);
            f.decorators = Some(vec!["Styles".into()]);
            let ctx = build(vec![f], &[], &[]);
            let r = call(lang, ".run", "a.ets", 4);
            assert!(matches!(rule.before_name(&r, &ctx), Decision::Answer(Some(hit)) if hit.target_node_id == "style"));
        }
        Rust => {
            let a = method(lang, "trait", "Box::run", "lib.rs", 2);
            let b = method(lang, "own", "Box::run", "lib.rs", 5);
            let ctx = build(vec![a.clone(), b.clone()], &[("lib.rs",
                "impl Work for Box {\nfn run(&self) {}\n}\nimpl Box {\nfn run(&self) {}\n}")], &[]);
            let r = call(lang, "self.run", "other.rs", 1);
            assert_eq!(rule.before_name(&r, &ctx), Decision::Answer(None));
            assert_eq!(rule.typed_methods(vec![a, b.clone()], "Box", &ctx), [b]);
        }
        _ => {}
    }
}

fn swift<C: ResolutionContext>(rule: &dyn LanguageResolver, build: Build<C>) {
    let lang = Language::Swift;
    let file = "View.swift";
    let a = method(lang, "first", "Array::sorted", file, 2);
    let b = method(lang, "second", "Array::sorted", file, 3);
    let mut home = class(lang, "Home", file, 6);
    home.kind = NodeKind::Struct;
    let ctx = build(vec![a, b.clone(), home.clone(), class(lang, "View", file, 7)], &[(file,
        "extension Array {\nfunc sorted(by: Int) {}\nfunc sorted(limit: Int) {}\n}\nxs.sorted(limit: 1)\nstruct Home: View {}\nextension View {}")], &[]);
    let r = call(lang, "xs.sorted", file, 5);
    let found = ResolvedRef::new(&r, "first", 0.9, ResolvedBy::ExactMatch);
    assert_eq!(rule.finish(found, &r, &ctx).target_node_id, "second");
    assert!(rule.extension(&b, &r, &ctx));
    assert_eq!(rule.conformances(&home, &ctx), ["View"]);
    assert_eq!(rule.direct(&call(lang, "Other.Nested.sorted", file, 5), &ctx), Some(None));
}
