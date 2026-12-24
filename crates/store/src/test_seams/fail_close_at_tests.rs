// codechi:test zit
mod integration {
    use super::super::fail_close_at;
    use crate::test_dir::TestDir;
    use crate::Store;

    #[test]
    fn zit_close_fails_only_at_the_guarded_path_while_the_guard_is_held() {
        let dir = TestDir::new("fail-close-at");
        let path = dir.join("ccting.db");

        let guard = fail_close_at(&path);
        let error = Store::open_writer(&path).unwrap().close().unwrap_err();
        assert!(error.to_string().contains("test seam"), "{error}");
        drop(guard);
        assert!(Store::open_writer(&path).unwrap().close().is_ok(), "guard dropped");

        let _other = fail_close_at(&dir.join("other.db"));
        assert!(Store::open_writer(&path).unwrap().close().is_ok(), "guard on another path");
    }
}
