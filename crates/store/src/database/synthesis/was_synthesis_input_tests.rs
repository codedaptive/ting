// codechi:test zit
mod integration {
    use crate::database::test_store::{seeded, writer};

    #[test]
    fn zit_synthesis_input_is_false_on_a_fresh_store() {
        let (_dir, store) = writer("synthesis-input-fresh");
        assert!(!store.was_synthesis_input("a.ts").unwrap());
    }

    #[test]
    fn zit_synthesis_input_reflects_only_the_last_replacement() {
        let (_dir, store) = seeded("synthesis-input-last");
        store.replace_synthesized_edges(&[], &["a.ts"]).unwrap();
        assert!(store.was_synthesis_input("a.ts").unwrap());
        assert!(!store.was_synthesis_input("b.ts").unwrap());
        store.replace_synthesized_edges(&[], &["b.ts"]).unwrap();
        assert!(!store.was_synthesis_input("a.ts").unwrap());
        assert!(store.was_synthesis_input("b.ts").unwrap());
    }
}
