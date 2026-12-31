// codechi:test zit
//! `Store::metadata`: an unset key is `None`.

mod integration {
    use crate::database::test_store::writer;

    #[test]
    fn zit_an_unset_key_is_none() {
        let (_dir, store) = writer("metadata");
        assert_eq!(store.metadata("missing").expect("read"), None);
    }
}
