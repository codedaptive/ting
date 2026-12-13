use super::*;

#[test]
fn concurrent_readers_all_see_the_same_config() {
    let _guard = cache_lock();
    let dir = temp_tree("cache-readers");
    let root = dir.root.as_path();
    write_json(
        root,
        &json!({
            "include": ["Tools/"],
            "exclude": ["static/"],
            "includeIgnored": ["pkgs/"],
            "extensions": {".foo": "typescript"},
        }),
    );
    let expected = ScanConfig {
        include: strings(&["Tools/"]),
        exclude: strings(&["static/"]),
        include_ignored: strings(&["pkgs/"]),
        overrides: language_map(&[(".foo", Language::Typescript)]),
        ..Default::default()
    };
    std::thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| {
                for _ in 0..200 {
                    assert_eq!(load_scan_config(root), expected);
                }
            });
        }
    });
}

#[test]
fn a_reader_during_rewrites_sees_one_whole_config_never_a_mix() {
    let _guard = cache_lock();
    let dir = temp_tree("cache-mix");
    let root = dir.root.as_path();
    let first = r#"{"include": ["A/"], "exclude": ["a-out/"]}"#;
    let second = r#"{"include": ["B/"], "exclude": ["b-out/"], "extensions": {".bb": "rust"}}"#;
    write_config(root, first);
    let view_a = ScanConfig { include: strings(&["A/"]), exclude: strings(&["a-out/"]), ..Default::default() };
    let view_b = ScanConfig {
        include: strings(&["B/"]),
        exclude: strings(&["b-out/"]),
        overrides: language_map(&[(".bb", Language::Rust)]),
        ..Default::default()
    };
    let base = UNIX_EPOCH + Duration::from_secs(1_700_000_000);
    let temp = root.join("ccting-rewrite.tmp");
    std::thread::scope(|scope| {
        let readers: Vec<_> = (0..4)
            .map(|_| scope.spawn(|| (0..300).map(|_| load_scan_config(root)).collect::<Vec<ScanConfig>>()))
            .collect();
        for step in 1..=300u64 {
            let text = if step % 2 == 0 { first } else { second };
            fs::write(&temp, text).unwrap();
            set_mtime(&temp, base + Duration::from_secs(step));
            fs::rename(&temp, config_path(root)).unwrap();
        }
        for reader in readers {
            for seen in reader.join().unwrap() {
                assert!(seen == view_a || seen == view_b, "a mixed view: {seen:?}");
            }
        }
    });
    assert_eq!(load_scan_config(root), view_a);
}
