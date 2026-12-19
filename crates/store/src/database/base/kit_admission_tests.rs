// codechi:test zit

mod integration {
    use crate::database::base::kit_admission::kit_admission;
    use crate::test_dir::TestDir;

    #[test]
    fn zit_a_missing_file_is_none_and_nothing_is_created() {
        let dir = TestDir::new("kit-admission-missing");
        let path = dir.join("x.db");
        assert!(kit_admission(&path, 1.0).unwrap().is_none());
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
    }
}
