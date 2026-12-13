use crate::done::vcs::{find_sites_in_text, Site, SiteKind};

fn site(path: &str, line: usize, text: &str, kind: SiteKind) -> Site {
    Site { path: path.into(), line, text: text.into(), kind }
}

fn zut_find_sites_in_text() {
    let rs = "a/x.rs";
    let toml = "a/Cargo.toml";
    let state = |line: usize, text: &str| site(rs, line, text, SiteKind::GitState);
    for (case, path, text, want) in [
        ("a git spawn, trimmed, 1-based", rs, "fn f() {\n    let c = Command::new(\"git\");\n}",
            vec![site(rs, 2, "let c = Command::new(\"git\");", SiteKind::Spawn)]),
        ("a comment line is skipped", rs, "  // Command::new(\"git\") and \".git\"\n/// git2::Repository\n// p.join(\"HEAD\")", vec![]),
        ("git2 and gix paths", rs, "use git2::Repository;\nlet r = gix::open(p);",
            vec![site(rs, 1, "use git2::Repository;", SiteKind::Git2), site(rs, 2, "let r = gix::open(p);", SiteKind::Gix)]),
        ("manifest dependency lines", toml, "git2 = \"0.18\"\ngix.workspace = true\ngix-features = \"1\"\ngit2-x = 1",
            vec![site(toml, 1, "git2 = \"0.18\"", SiteKind::Git2), site(toml, 2, "gix.workspace = true", SiteKind::Gix)]),
        ("a manifest-style line outside a manifest is no site", rs, "git2 = 1", vec![]),
        ("bounded .git tokens", rs, "p.join(\".git\")\nread(\".git/HEAD\")\nlet q = \"x/.git/y\";\nlet w = \"a\\\\.git\\\\b\";",
            vec![
                site(rs, 1, "p.join(\".git\")", SiteKind::DotGit),
                site(rs, 2, "read(\".git/HEAD\")", SiteKind::DotGit),
                site(rs, 3, "let q = \"x/.git/y\";", SiteKind::DotGit),
                site(rs, 4, "let w = \"a\\\\.git\\\\b\";", SiteKind::DotGit),
            ]),
        ("unbounded .git tokens are no site", rs, "\".gitignore\"\n\"foo.git\"\nsee `.git` here\ny.git/ and /.gitx", vec![]),
        ("one site per kind on a line", rs, "Command::new(\"git\").arg(\".git/x\").arg(\".git/y\")",
            vec![
                site(rs, 1, "Command::new(\"git\").arg(\".git/x\").arg(\".git/y\")", SiteKind::Spawn),
                site(rs, 1, "Command::new(\"git\").arg(\".git/x\").arg(\".git/y\")", SiteKind::DotGit),
            ]),
        ("git state files joined to a path", rs,
            "admin.join(\"commondir\")\ngit_dir.join(\"HEAD\")\ncommon.join(\"packed-refs\")\ncommon.join(\"refs\")\ncommon.join(\"refs/tags\")",
            vec![
                state(1, "admin.join(\"commondir\")"),
                state(2, "git_dir.join(\"HEAD\")"),
                state(3, "common.join(\"packed-refs\")"),
                state(4, "common.join(\"refs\")"),
                state(5, "common.join(\"refs/tags\")"),
            ]),
        ("a .git pointer's content", rs, "read_line(&p, \"gitdir: \")\nlet t = s.strip_prefix(\"gitdir:\");",
            vec![state(1, "read_line(&p, \"gitdir: \")"), state(2, "let t = s.strip_prefix(\"gitdir:\");")]),
        ("state names outside a join are no site", rs,
            "if name == \"HEAD\" {\nresolve_revision(root, \"HEAD\")\nconst M: [&str; 2] = [\"GET\", \"HEAD\"];\n\
             line.strip_prefix(\"refs/tags/\")\ndb.table(\"refs\")\np.join(\"HEADS\")\np.join(\"refsx\")\nlet g = \"gitdir\";",
            vec![]),
        ("a .git join and a state join on one line", rs, "dir.join(\".git\").join(\"HEAD\")",
            vec![
                site(rs, 1, "dir.join(\".git\").join(\"HEAD\")", SiteKind::DotGit),
                state(1, "dir.join(\".git\").join(\"HEAD\")"),
            ]),
    ] {
        assert_eq!(find_sites_in_text(path, text), want, "{case}");
    }
}

case_table! {
    zut_find_sites_in_text,
}
