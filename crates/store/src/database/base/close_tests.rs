// codechi:test zit
//! `Store::close`: closing a store reports the Kit's success.

mod integration {
    use crate::database::test_store::writer;

    #[test]
    fn zit_closes_cleanly() {
        let (_dir, store) = writer("close");
        assert!(store.close().is_ok());
    }
}
