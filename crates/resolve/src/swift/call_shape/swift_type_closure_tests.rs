// codechi:test zut
use super::swift_type_closure::swift_type_closure;
use ::resolve_base::context::MemoryContext;

#[test]
fn an_unknown_type_is_its_own_closure_and_a_std_one_walks_the_table() {
    let ctx = MemoryContext::default();
    assert_eq!(swift_type_closure("Nothing", &ctx), ["Nothing"]);
    assert_eq!(
        swift_type_closure("RandomAccessCollection", &ctx),
        [
            "RandomAccessCollection",
            "BidirectionalCollection",
            "Collection",
            "Sequence"
        ]
    );
}
