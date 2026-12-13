use crate::done::overlay::judge_overlay_bound;

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

fn zut_judge_overlay_bound() {
    let changed: Vec<(char, String)> =
        [('A', "src/added.rs"), ('M', "src/m1.rs"), ('D', "src/m3.rs"), ('M', "src/m5.rs")]
            .into_iter()
            .map(|(kind, path)| (kind, path.to_string()))
            .collect();
    for (case, files, tombstones, base, overlay, pass, evidence) in [
        ("the changed paths, in another order, and smaller", strings(&["src/m5.rs", "src/added.rs", "src/m1.rs"]),
            strings(&["src/m3.rs"]), 675840, 229376, true,
            "files {\"src/added.rs\", \"src/m1.rs\", \"src/m5.rs\"} for added/modified {\"src/added.rs\", \"src/m1.rs\", \
             \"src/m5.rs\"}; tombstones {\"src/m3.rs\"} for deleted {\"src/m3.rs\"}; overlay 229376 bytes, bound 337920 (half the base's 675840)"),
        ("an unchanged path's file row", strings(&["src/added.rs", "src/m1.rs", "src/m5.rs", "src/m9.rs"]),
            strings(&["src/m3.rs"]), 675840, 229376, false,
            "files {\"src/added.rs\", \"src/m1.rs\", \"src/m5.rs\", \"src/m9.rs\"} for added/modified {\"src/added.rs\", \
             \"src/m1.rs\", \"src/m5.rs\"}; tombstones {\"src/m3.rs\"} for deleted {\"src/m3.rs\"}; overlay 229376 bytes, \
             bound 337920 (half the base's 675840)"),
        ("no tombstone for the deleted path", strings(&["src/added.rs", "src/m1.rs", "src/m5.rs"]), strings(&[]),
            675840, 229376, false,
            "files {\"src/added.rs\", \"src/m1.rs\", \"src/m5.rs\"} for added/modified {\"src/added.rs\", \"src/m1.rs\", \
             \"src/m5.rs\"}; tombstones {} for deleted {\"src/m3.rs\"}; overlay 229376 bytes, bound 337920 (half the base's 675840)"),
        ("as large as the base", strings(&["src/added.rs", "src/m1.rs", "src/m5.rs"]), strings(&["src/m3.rs"]),
            675840, 675840, false,
            "files {\"src/added.rs\", \"src/m1.rs\", \"src/m5.rs\"} for added/modified {\"src/added.rs\", \"src/m1.rs\", \
             \"src/m5.rs\"}; tombstones {\"src/m3.rs\"} for deleted {\"src/m3.rs\"}; overlay 675840 bytes, bound 337920 \
             (half the base's 675840)"),
        ("one byte under the base", strings(&["src/added.rs", "src/m1.rs", "src/m5.rs"]), strings(&["src/m3.rs"]),
            675840, 675839, false,
            "files {\"src/added.rs\", \"src/m1.rs\", \"src/m5.rs\"} for added/modified {\"src/added.rs\", \"src/m1.rs\", \
             \"src/m5.rs\"}; tombstones {\"src/m3.rs\"} for deleted {\"src/m3.rs\"}; overlay 675839 bytes, bound 337920 \
             (half the base's 675840)"),
        ("exactly half the base", strings(&["src/added.rs", "src/m1.rs", "src/m5.rs"]), strings(&["src/m3.rs"]),
            675840, 337920, true,
            "files {\"src/added.rs\", \"src/m1.rs\", \"src/m5.rs\"} for added/modified {\"src/added.rs\", \"src/m1.rs\", \
             \"src/m5.rs\"}; tombstones {\"src/m3.rs\"} for deleted {\"src/m3.rs\"}; overlay 337920 bytes, bound 337920 \
             (half the base's 675840)"),
        ("one byte over half the base", strings(&["src/added.rs", "src/m1.rs", "src/m5.rs"]), strings(&["src/m3.rs"]),
            675840, 337921, false,
            "files {\"src/added.rs\", \"src/m1.rs\", \"src/m5.rs\"} for added/modified {\"src/added.rs\", \"src/m1.rs\", \
             \"src/m5.rs\"}; tombstones {\"src/m3.rs\"} for deleted {\"src/m3.rs\"}; overlay 337921 bytes, bound 337920 \
             (half the base's 675840)"),
    ] {
        let got = judge_overlay_bound(&changed, &files, &tombstones, base, overlay);
        assert_eq!((got.id.as_str(), got.pass, got.evidence.as_str()), ("6a2", pass, evidence), "{case}");
        assert_eq!((got.owner.as_str(), got.site.as_str()), ("sync", "crates/index/src/overlay/build_overlay.rs:35"), "{case}");
    }
}

case_table! {
    zut_judge_overlay_bound,
}
