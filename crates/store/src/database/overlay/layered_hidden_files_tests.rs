// codechi:test zit
mod integration {
    use super::super::overlay_fixture_tests::fixture;

    #[test]
    fn zit_hidden_files() {
        let f = fixture("hidden-files");
        let shadow = f.layer.shadowed_reads().unwrap();
        let files = f.layer.hidden_files(&shadow).unwrap();
        let mut paths: Vec<_> = files.iter().map(|file| file.path.as_str()).collect();
        paths.sort();
        assert_eq!(paths, ["a.ts", "d.ts"]);
    }
}
