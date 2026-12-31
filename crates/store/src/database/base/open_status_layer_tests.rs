// codechi:test zit
mod integration {
    use crate::database::test_store::writer;
    use crate::database::Store;

    #[test]
    fn open_status_layer_keeps_zero_busy_timeout() {
        let (dir, writer) = writer("status-zero-timeout");
        drop(writer);
        let store = Store::open_status_layer(&dir.join(".ccting/ccting.db"), false, None).unwrap();
        assert_eq!(store.busy_timeout_secs, 0.0);
    }
}
