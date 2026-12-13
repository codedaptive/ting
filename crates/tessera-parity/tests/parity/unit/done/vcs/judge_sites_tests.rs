use crate::done::vcs::{judge_sites, Site, SiteClass, SiteJudgement, SiteKind};
use crate::done::Assertion;

fn site(path: &str, line: usize, text: &str, kind: SiteKind) -> Site {
    Site { path: path.into(), line, text: text.into(), kind }
}

fn class(path: &str, needle: &str, class: &str) -> SiteClass {
    SiteClass { path: path.into(), needle: needle.into(), class: class.into(), why: "skips .git".into() }
}

fn strings(lines: &[&str]) -> Vec<String> {
    lines.iter().map(|s| s.to_string()).collect()
}

fn zut_judge_sites() {
    let walk = "crates/source-files/src/walk.rs";
    let spawn = site("crates/vcs/src/run.rs", 42, "Command::new(\"git\")", SiteKind::Spawn);
    let stat = site("crates/shared/src/root.rs", 11, "dir.join(\".git\").exists()", SiteKind::DotGit);
    let filter = site(walk, 96, "if name == \".git\" {", SiteKind::DotGit);
    let test = site("crates/store/tests/a.rs", 3, "p.join(\".git\")", SiteKind::DotGit);
    let build = site("crates/cli-index/build.rs", 26, "|root| vcs.head_watch_paths(root),", SiteKind::GitState);
    let build_module = site("crates/cli-index/build/head_watch_lines.rs", 14, "watch_paths_of: impl Fn(&Path) -> Result<Vec<PathBuf>, E>,", SiteKind::GitState);
    let lib = site("crates/brand-new/src/a.rs", 2, "use gix::open;", SiteKind::Gix);
    for (case, sites, classes, want) in [
        ("a name filter, a test and two build sites pass",
            vec![filter.clone(), test.clone(), build.clone(), build_module.clone()],
            vec![class(walk, "name == \".git\"", "name-filter")],
            SiteJudgement {
                assertion: Assertion { id: "9a".into(), pass: true, evidence: "0 failures".into(), owner: "".into(), site: "".into() },
                name_filters: strings(&["crates/source-files/src/walk.rs:96: if name == \".git\" { (a name test on a path: \
                    reads no version-control file or state; skips .git)"]),
                tests: strings(&["crates/store/tests/a.rs:3 test code: listed apart, not judged (server spec rule 19 \
                    exempts the test helpers that build real repos): p.join(\".git\")"]),
                builds: strings(&[
                    "crates/cli-index/build.rs:26 build script: not production code, not judged: \
                        |root| vcs.head_watch_paths(root),",
                    "crates/cli-index/build/head_watch_lines.rs:14 build script: not production code, not judged: \
                        watch_paths_of: impl Fn(&Path) -> Result<Vec<PathBuf>, E>,",
                ]),
                stale: vec![],
            }),
        ("spawn, read and library failures; owners distinct; lane notes; unmatched rows stale",
            vec![spawn.clone(), stat.clone(), lib.clone(), site("crates/vcs/src/b.rs", 7, "Command::new(\"git\")", SiteKind::Spawn)],
            vec![class("crates/shared/src/root.rs", "name == \".git\"", "name-filter"), class(walk, "x", "name-filter")],
            SiteJudgement {
                assertion: Assertion {
                    id: "9a".into(),
                    pass: false,
                    evidence: "4 failures: crates/vcs/src/run.rs:42 [sync] a question to version control: a git spawn: \
                        Command::new(\"git\") (product.md lists no lane for crates/vcs; the zone guard places it with sync); \
                        crates/shared/src/root.rs:11 [store] a question to version control: reads \
                        version control's files or state: dir.join(\".git\").exists() (product.md lists crates/shared with \
                        the orchestrator; the zone guard places it with store); crates/brand-new/src/a.rs:2 \
                        [orchestrator] a question to version control: a git spawn: use gix::open;; crates/vcs/src/b.rs:7 \
                        [sync] a question to version control: a git spawn: Command::new(\"git\") (product.md lists no lane \
                        for crates/vcs; the zone guard places it with sync)".into(),
                    owner: "sync, store, orchestrator".into(),
                    site: "crates/vcs/src/run.rs:42".into(),
                },
                name_filters: vec![],
                tests: vec![],
                builds: vec![],
                stale: strings(&["crates/shared/src/root.rs name == \".git\"", "crates/source-files/src/walk.rs x"]),
            }),
        ("a row of another class, or on a spawn line, does not list a site",
            vec![filter.clone(), site(walk, 5, "Command::new(\"git\") name == \".git\"", SiteKind::Spawn)],
            vec![class(walk, "name == \".git\"", "other")],
            SiteJudgement {
                assertion: Assertion {
                    id: "9a".into(),
                    pass: false,
                    evidence: "2 failures: crates/source-files/src/walk.rs:96 [extract] a question to version control: \
                        reads version control's files or state: if name == \".git\" {; crates/source-files/src/walk.rs:5 \
                        [extract] a question to version control: a git spawn: Command::new(\"git\") name == \".git\"".into(),
                    owner: "extract".into(),
                    site: "crates/source-files/src/walk.rs:96".into(),
                },
                name_filters: vec![],
                tests: vec![],
                builds: vec![],
                stale: strings(&["crates/source-files/src/walk.rs name == \".git\""]),
            }),
    ] {
        assert_eq!(judge_sites(&sites, &classes), want, "{case}");
    }
}

case_table! {
    zut_judge_sites,
}
