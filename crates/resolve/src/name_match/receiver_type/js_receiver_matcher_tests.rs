// codechi:test zut
//! JavaScript and TypeScript receiver declarations, before type normalization.

use super::js_receiver_matcher::js_receiver_matcher;

// Fork name-matcher.ts:22754-22760: constructors retain the written qualified name.
#[test]
fn zut_js_matcher_captures_constructed_qualified_types() {
    let read = js_receiver_matcher("r").unwrap();
    assert_eq!(read("const r = new foo.Bar(1)"), vec!["foo.Bar"]);
    assert_eq!(read("r = new $Thing()"), vec!["$Thing"]);
}

// Fork name-matcher.ts:22767-22769: DI type arguments and class arguments identify the type.
#[test]
fn zut_js_matcher_captures_dependency_injection_types() {
    let read = js_receiver_matcher("r").unwrap();
    for (line, expected) in [
        ("r = inject<Logger>(TOKEN)", "Logger"),
        ("r = this.svc.createInstance<Repository>(TOKEN)", "Repository"),
        ("r = inject(Logger)", "Logger"),
        ("r = this.svc.createInstance(Service, arg)", "Service"),
    ] {
        assert_eq!(read(line), vec![expected], "{line}");
    }
}

// Fork name-matcher.ts:22768-22769: a member or subscript after a DI call invalidates its capture.
#[test]
fn zut_js_matcher_rejects_chained_dependency_injection() {
    let read = js_receiver_matcher("r").unwrap();
    for line in ["r = inject<Foo>(token).bar", "r = inject(Foo)?.bar", "r = createInstance(Foo) [0]"] {
        assert_eq!(read(line), Vec::<String>::new(), "{line}");
    }
    assert_eq!(read("r = inject(Foo); other().bar"), vec!["Foo"]);
}

// Fork name-matcher.ts:22735,22770-22781: an annotation's type stops before its type arguments unless brackets
// follow, which are captured whole with them (TS_ANNOTATED_TYPE).
#[test]
fn zut_js_matcher_captures_raw_annotations() {
    let read = js_receiver_matcher("r").unwrap();
    for (line, expected) in [
        ("r: Logger", "Logger"),
        ("r: Repository<User>", "Repository"),
        ("r: Item[]", "Item[]"),
        ("r: Item<K>[]", "Item<K>[]"),
        ("r: Element[\"ids\"]", "Element[\"ids\"]"),
    ] {
        assert_eq!(read(line), vec![expected], "{line}");
    }
}

// Fork name-matcher.ts:22760-22781: captures are ordered by pattern, not by position in the line.
#[test]
fn zut_js_matcher_returns_one_capture_per_pattern_in_fork_order() {
    let read = js_receiver_matcher("r").unwrap();
    assert_eq!(read("r: Annotated; r = inject(Injected); r = inject<Generic>(key); r = new Constructed()"),
        vec!["Constructed", "Generic", "Injected", "Annotated"]);
}

#[test]
fn regex_once_js_boundaries_literal_unicode_and_dollars() {
    for (receiver, line, expected) in [
        ("foo", "myfoo = new Bar()", None),
        ("foo", "foo2: Bar", None),
        ("foo", "foo.x = new Bar()", None),
        ("a+b", "aaab = new Bar()", None),
        ("a+b", "a+b = new Bar()", Some("Bar")),
        ("café", "café: Bar", None),
        ("café", "xcafé: Bar", None),
        ("café", "cafée: Bar", None),
        ("$scope", "$scope = new Bar()", None),
        ("$scope", "x$scope = new Bar()", Some("Bar")),
        ("_svc", "_svc: Bar", Some("Bar")),
        ("a$b", "a$b: Bar", Some("Bar")),
        ("$", "$: Bar", None),
        ("foo", "other\nfoo = new Bar()", Some("Bar")),
        ("", " = new Bar()", None),
    ] {
        let result = js_receiver_matcher(receiver).unwrap()(line);
        assert_eq!(result.first().map(String::as_str), expected, "{receiver:?} {line:?}");
        assert!(result.len() <= 1);
    }
}

// Fork name-matcher.ts:22760-22781: JS word boundaries are ASCII, and the receiver is literal.
#[test]
fn zut_js_matcher_uses_ascii_boundaries_and_escapes_the_receiver() {
    let read = js_receiver_matcher("x.y").unwrap();
    assert_eq!(read("éx.y = new Logger()"), vec!["Logger"]);
    assert_eq!(read("xAy = new Logger()"), Vec::<String>::new());
    assert_eq!(read("prefixx.y = new Logger()"), Vec::<String>::new());
}
