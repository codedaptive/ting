//! Scope, export and name policy on indexed source.
use super::*;

pub(super) fn check<C: ResolutionContext>(rule: &dyn LanguageResolver, lang: Language, build: Build<C>) {
    use Language::*;
    let file = match lang {
        Cfml | Cfscript => "site.cfc", Php => "site.php", Python => "site.py", Objc => "site.m",
        Java => "Site.java", Rust => "site.rs", Typescript => "use.ts", _ => "site",
    };
    let r = call(lang, "run", file, 1);
    let n = method(lang, "away", "Other::run", "other", 1);
    let source = if lang == Php { "$this->run();" } else { "run()" };
    let ctx = build(vec![n.clone()], &[(file, source)], &[]);
    let rules = rule.name_rules(&r, &ctx, false);
    match lang {
        Cfml | Cfscript | Csharp | Razor | Python | Rust | Php | Objc | Typescript | Java => {
            let accepts = rules.admits.expect("exact lookup needs a declaration filter");
            if matches!(lang, Objc | Python | Cfml | Cfscript | Java) {
                assert!(!accepts(&n), "{lang:?} accepted an unrelated method");
            }
        }
        Swift | Dart | Ruby => assert!(rules.order.is_some()),
        _ => {}
    }
    match lang {
        Typescript => scripts(rule, build),
        Unknown => local_names(rule, build),
        _ => {}
    }
}

fn scripts<C: ResolutionContext>(rule: &dyn LanguageResolver, build: Build<C>) {
    let lang = Language::Typescript;
    let n = node("private", NodeKind::Function, "run", "run", "other.ts", lang, 2);
    let ctx = build(vec![n.clone()], &[
        ("other.ts", "import x from 'external';\nfunction run() {}"),
        ("site.ts", "import * as ns from './other';\nimport {run} from 'external';\nrun()"),
        ("local.ts", "const run = make();\nrun()"),
        ("package.json", r#"{"dependencies":{"external":"1"}}"#),
    ], &[]);
    let r = call(lang, "run", "site.ts", 3);
    assert!(!rule.importable(&n, &ctx));
    assert!(!rule.reachable(&n, &r, &ctx));
    assert!(rule.imported("ns", &r, &ctx));
    assert!(rule.binds("ns", &r, &ctx));
    assert_eq!(rule.type_site("s", "string", &r, &ctx), Some((None, true)));
    assert_eq!(rule.scope(&r, &ctx), Some(vec![]));
    let local = call(lang, "run", "local.ts", 2);
    assert!(!rule.name_rules(&local, &ctx, false).admits.unwrap()(&n));
}

fn local_names<C: ResolutionContext>(rule: &dyn LanguageResolver, build: Build<C>) {
    let lang = Language::Unknown;
    let local = method(lang, "local", "Box::run", "file", 1);
    let mut hidden = method(lang, "hidden", "Other::hide", "other", 1);
    hidden.is_exported = Some(false);
    hidden.is_abstract = Some(true);
    let ctx = build(vec![local.clone(), hidden.clone()], &[], &[("local", "Parent")]);
    assert_eq!(rule.conformances(&local, &ctx), ["Parent"]);
    let r = |name| call(lang, name, "file", 1);
    assert!(matches!(rule.before_name(&r(".run"), &ctx), Decision::Answer(Some(hit)) if hit.target_node_id == "local"));
    assert_eq!(rule.priority(&r("run!"), &ctx).flatten().unwrap().target_node_id, "local");
    assert_eq!(rule.scope(&r("@run"), &ctx), Some(vec!["local".into()]));
    assert!(!rule.importable(&hidden, &ctx));
    assert!(!rule.reachable(&hidden, &r("hide"), &ctx));
    assert!(!rule.fuzzy_target(&hidden, &ctx));
    assert!(!rule.name_rules(&r("hide"), &ctx, false).admits.unwrap()(&hidden));
    assert_eq!(rule.typed_methods(vec![hidden, local.clone()], "Box", &ctx), [local]);
}
