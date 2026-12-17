// codechi:test zit
use super::{read_dart_chain, DartChainHead};

#[test]
fn zut_read_dart_chain_reads_property_link() {
    let chain = read_dart_chain("FutureProvider.autoDispose", 25).unwrap();
    assert!(matches!(chain.head, DartChainHead::Name { ref name, call: false, at: 0, .. } if name == "FutureProvider"));
    assert_eq!(chain.links.len(), 1);
    assert_eq!(chain.links[0].name, "autoDispose");
    assert!(!chain.links[0].call);
    assert!(!chain.links[0].index);
}

#[test]
fn zut_read_dart_chain_reads_called_link() {
    let chain = read_dart_chain("events.map(mapper)", 17).unwrap();
    assert!(matches!(chain.head, DartChainHead::Name { ref name, call: false, .. } if name == "events"));
    assert_eq!(chain.links.len(), 1);
    assert_eq!(chain.links[0].name, "map");
    assert!(chain.links[0].call);
}

#[test]
fn zut_read_dart_chain_reads_generic_head_and_called_link() {
    let chain = read_dart_chain("BlocProvider<CounterCubit>.value()", 33).unwrap();
    match chain.head {
        DartChainHead::Name { name, type_args, call, .. } => {
            assert_eq!(name, "BlocProvider");
            assert_eq!(type_args, vec!["CounterCubit"]);
            assert!(!call);
        }
        _ => panic!("expected name head"),
    }
    assert_eq!(chain.links.len(), 1);
    assert_eq!(chain.links[0].name, "value");
    assert!(chain.links[0].call);
}

#[test]
fn zut_read_dart_chain_reads_null_assertion_link() {
    let chain = read_dart_chain("x!.y", 3).unwrap();
    assert!(matches!(chain.head, DartChainHead::Name { ref name, .. } if name == "x"));
    assert_eq!(chain.links[0].name, "y");
}

#[test]
fn zut_read_dart_chain_reads_null_aware_link() {
    let chain = read_dart_chain("a?.b", 3).unwrap();
    assert!(matches!(chain.head, DartChainHead::Name { ref name, .. } if name == "a"));
    assert_eq!(chain.links[0].name, "b");
}

#[test]
fn zut_read_dart_chain_rejects_cascade() {
    assert!(read_dart_chain("obj..a()", 7).is_none());
}

#[test]
fn zut_read_dart_chain_reads_string_head() {
    let chain = read_dart_chain("'x'.length", 9).unwrap();
    assert!(matches!(chain.head, DartChainHead::String));
    assert_eq!(chain.links[0].name, "length");
}

#[test]
fn zut_read_dart_chain_reads_parenthesized_head() {
    let chain = read_dart_chain("(x).value", 8).unwrap();
    assert!(matches!(chain.head, DartChainHead::Paren { open: 0, close: 2 }));
    assert_eq!(chain.links[0].name, "value");
}

#[test]
fn zut_read_dart_chain_rejects_call_of_call() {
    assert!(read_dart_chain("f()()", 4).is_none());
}

#[test]
fn zut_read_dart_chain_reads_index_link() {
    let chain = read_dart_chain("a[0].b", 5).unwrap();
    assert!(matches!(chain.head, DartChainHead::Name { ref name, .. } if name == "a"));
    assert_eq!(chain.links.len(), 2);
    assert!(chain.links[0].index);
    assert_eq!(chain.links[1].name, "b");
    assert!(!chain.links[1].index);
}

#[test]
fn zut_read_dart_chain_reads_keyword_before_head() {
    for (text, keyword, at, end) in [
        ("const Foo", "const", 6, 8),
        ("new Foo", "new", 4, 6),
        ("await Foo", "await", 6, 8),
        ("as Foo", "as", 3, 5),
    ] {
        let chain = read_dart_chain(text, end).unwrap();
        assert!(matches!(chain.head, DartChainHead::Name { keyword: ref actual, at: start, .. } if actual == keyword && start == at));
    }
}

#[test]
fn zut_read_dart_chain_rejects_more_than_32_steps() {
    let text = format!("a{}", ".b".repeat(32));
    assert!(read_dart_chain(&text, 64).is_none());
}
