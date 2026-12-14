//! Receiver visibility, inheritance and candidate order.
use super::*;

pub(super) fn check<C: ResolutionContext>(rule: &dyn LanguageResolver, lang: Language, build: Build<C>) {
    use Language::*;
    let run = method(lang, "run", "Box::run", "box", 2);
    let owner = class(lang, "Box", "box", 1);
    match lang {
        Objc => {
            let ctx = build(vec![owner, run.clone()], &[], &[]);
            assert!(rule.reaches("Box", &run, &ctx));
        }
        Php => {
            let mut child = class(lang, "Child", "child", 1);
            child.qualified_name = "App::Child".into();
            let accessor = method(lang, "accessor", "Bridge::getFacadeAccessor", "bridge", 2);
            let bridge = class(lang, "Bridge", "bridge", 1);
            let ctx = build(vec![owner.clone(), run.clone(), child.clone(), bridge.clone(), accessor], &[
                ("child", "class Child extends Box {\n}"),
                ("bridge", "class Bridge extends Vendor\\Facade {\nfunction getFacadeAccessor() { return Box::class; }\n}"),
            ], &[]);
            let r = call(lang, "run", "caller.php", 1);
            assert!(rule.reaches("$child", &run, &ctx));
            assert_eq!(rule.ancestor(&child, "run", &ctx, false), Some(Some(run.clone())));
            assert_eq!(rule.facade(&bridge, "run", &ctx), Some(run.clone()));
            assert_eq!(rule.unnamed(&child, "run", true, &r, &ctx), Some(Some(run)));
            assert_eq!(rule.unnamed(&child, "run", false, &r, &ctx), Some(None));
            assert_eq!(rule.classes(vec![child, owner.clone()], "Box", &r, &ctx, false)[0], owner);
        }
        Ruby => {
            let mut static_run = run.clone();
            static_run.id = "static".into();
            static_run.is_static = Some(true);
            let child = class(lang, "Child", "child.rb", 1);
            let mut other = owner.clone();
            other.id = "other".into();
            other.qualified_name = "Other::Box".into();
            let ctx = build(vec![owner.clone(), child.clone(), static_run.clone(), run.clone(), other.clone()],
                &[("child.rb", "class Child < Box\nend"), ("box", "class Box\ndef run; end\nend")], &[("Child", "Box")]);
            let r = call(lang, "run", "site.rb", 1);
            assert_eq!(rule.methods(vec![run.clone(), static_run.clone()], true)[0], static_run);
            assert_eq!(rule.typed_methods(vec![static_run.clone(), run.clone()], "Box", &ctx)[0], run);
            assert_eq!(rule.classes(vec![other, owner.clone()], "Box", &r, &ctx, true)[0], owner);
            assert_eq!(rule.ancestor(&child, "run", &ctx, true), Some(Some(static_run)));
            assert_eq!(rule.instance("Child", "run", &r, &ctx), Some(run));
        }
        Dart => {
            let file = node("file", NodeKind::File, "box", "box", "box.dart", lang, 1);
            let ctx = build(vec![owner.clone(), run.clone(), file],
                &[("box", "extension on String {\nvoid run() {}\n}"), ("box.dart", ""), ("main.dart", "")], &[]);
            assert!(!rule.fuzzy_target(&owner, &ctx));
            assert!(!rule.exported(&run, "main.dart", &ctx));
            let mut r = call(lang, "box.dart", "main.dart", 1);
            r.reference_kind = EdgeKind::Imports.into();
            assert!(matches!(rule.before_name(&r, &ctx), Decision::Answer(Some(hit)) if hit.target_node_id == "file"));
        }
        Vbnet => {
            let local = method(lang, "local", "Other::run", "main.vb", 1);
            let ctx = build(vec![run.clone(), local.clone()], &[], &[]);
            let r = call(lang, "run", "main.vb", 2);
            let here = class(lang, "Box", "main.vb", 1);
            assert_eq!(rule.classes(vec![owner, here.clone()], "Box", &r, &ctx, false)[0], here);
            assert_eq!(rule.tie(vec![run, local.clone()], &r, &ctx), Some(local));
        }
        Lua | Luau => {
            let ctx = build(vec![run], &[], &[]);
            let n = ctx.get_node_by_id("run").unwrap();
            assert!(rule.library("math", "run", &call(lang, "math.run", "main.lua", 1), &n));
        }
        Kotlin => {
            let op = method(lang, "op", "Int::and", "hidden.kt", 2);
            let r = call(lang, "and", "main.kt", 2);
            let ctx = build(vec![op.clone()], &[("hidden.kt", "package hidden\nfun Int.and() {}"),
                ("main.kt", "package app\nx.and()")], &[]);
            assert!(rule.primitive(&op, &r));
            assert!(!rule.in_scope(&op, &r, &ctx));
        }
        Csharp => {
            let extension = method(lang, "ext", "Helpers::run", "main.cs", 1);
            let ctx = build(vec![run.clone(), extension.clone()], &[("main.cs",
                "static void run(this string value) {\nstring s = value;\ns.run();\nlist.Select(e => e.run());\n}")], &[]);
            let mut pool = vec![run, extension.clone()];
            let mut r = call(lang, "s.run", "main.cs", 3);
            let mut hidden = owner.clone();
            hidden.qualified_name = "Hidden::Box".into();
            assert_eq!(rule.classes(vec![hidden, owner.clone()], "Box", &r, &ctx, false)[0], owner);
            rule.restrict(&mut pool, "s", &r, &ctx);
            assert_eq!(pool, [extension.clone()]);
            r.line = 4;
            r.column = 17;
            assert!(rule.recursive(&extension, "e", &r, &ctx));
        }
        _ => {}
    }
}
