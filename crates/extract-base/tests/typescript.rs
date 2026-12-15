use extract_base::tree_sitter::named_children;
use extract_base_positions::WalkSource;
use extract_base::typescript::*;
use shared_model::{NodeKind, Visibility};
#[path = "support/parse.rs"]
mod parse;
#[path = "support/lookup.rs"]
mod lookup;

#[test]
fn members_use_written_modifiers_and_callable_bodies() {
    let text = "class A { private static async f(x: T):  U {} protected g() {} public n = 1; static() {} h = () => 2; }";
    parse::with_syntax("typescript", text, |root| {
        assert!(!root.has_error());
        let source = WalkSource::utf8(text);
        let class = root.named_child(0).unwrap();
        let children = named_children(class.child_by_field_name("body").unwrap());
        let [f, g, n, plain, h] = children[..] else { panic!("{children:?}") };
        assert_eq!(visibility(f, &source), Some(Visibility::Private));
        assert_eq!(visibility(g, &source), Some(Visibility::Protected));
        assert_eq!(visibility(n, &source), Some(Visibility::Public));
        assert_eq!(visibility(plain, &source), None);
        assert!(has_static_modifier(f) && has_async_child(f));
        assert!(!has_static_modifier(plain) && !has_async_child(plain));
        assert_eq!(signature(f, &source).as_deref(), Some("(x: T): U"));
        assert_eq!(signature(g, &source).as_deref(), Some("()"));
        assert_eq!(signature(n, &source), None);
        assert_eq!(classify_ts_class_member(g), NodeKind::Method);
        assert_eq!(classify_ts_class_member(n), NodeKind::Property);
        assert_eq!(classify_ts_class_member(h), NodeKind::Method);
        assert!(resolve_field_body(n, "body").is_none());
        assert_eq!(source.node_text(resolve_field_body(h, "body").unwrap()), "2");
    });
}

#[test]
fn declarations_follow_keywords_and_module_boundaries() {
    let text = "const x = 1; let y = 2; var z = 3; export function f() {} declare module 'x' { function g(): void; }";
    parse::with_syntax("typescript", text, |root| {
        assert!(!root.has_error());
        let children = named_children(root);
        assert_eq!(children.len(), 5);
        assert!(is_const_declaration(children[0]));
        assert!(!is_const_declaration(children[1]));
        assert!(!is_const_declaration(children[2]));
        assert!(!explicit_or_ambient_export(children[0]));
        assert!(explicit_or_ambient_export(children[3].named_child(0).unwrap()));
        let g = lookup::find_text(root, "function_signature", "function g(): void;", text).unwrap();
        assert!(explicit_or_ambient_export(g));
        assert!(is_ambient_function_signature(g, "a.d.ts"));
        assert!(!is_ambient_function_signature(g, "a.ts"));
        assert!(!is_ambient_function_signature(children[0], "a.d.ts"));
    });
}
