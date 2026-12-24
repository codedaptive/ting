// codechi:test zut
use std::path::Path;

use crate::discover::build_default_ignore_with;
use crate::test_support::NamesRuleFile;
use shared::test_support::{FileSourceFixture, MemoryFileSource};

fn tree(root: &Path, files: &[(&str, &[u8])], dirs: &[&str], others: &[&str]) -> MemoryFileSource {
    let fixture = FileSourceFixture {
        files: files.iter().map(|(name, bytes)| (name.to_string(), bytes.to_vec())).collect(),
        links: vec![],
        dirs: dirs.iter().map(|name| name.to_string()).collect(),
        others: others.iter().map(|name| name.to_string()).collect(),
        unnamed: vec![],
        unnamed_links: vec![],
    };
    MemoryFileSource::from_fixture(root, &fixture, None, false)
}

#[test]
fn build_default_ignore_with_reads_the_root_cctingignore() {
    let root = Path::new("/nonexistent-tessera-cctingignore/root");
    let rows = [
        (
            "a .cctingignore file",
            tree(root, &[(".cctingignore", b"generated/\n*.gen.ts\n")], &[], &[]),
            vec![("generated/a.ts", true, true), ("src/a.gen.ts", true, true), ("src/a.ts", false, false)],
        ),
        (
            "after git's exclude file",
            tree(root, &[("exclude", b"built/\n"), (".cctingignore", b"!built/\n")], &[], &[]),
            vec![("built/x.ts", false, false)],
        ),
        (
            "after the root .gitignore",
            tree(root, &[(".gitignore", b"a.ts\n"), (".cctingignore", b"!a.ts\n")], &[], &[]),
            vec![("a.ts", false, false)],
        ),
        ("no .cctingignore", tree(root, &[], &[], &[]), vec![("generated/a.ts", false, false)]),
        ("a .cctingignore folder", tree(root, &[], &[".cctingignore"], &[]), vec![("generated/a.ts", false, false)]),
        ("a .cctingignore fifo", tree(root, &[], &[], &[".cctingignore"]), vec![("generated/a.ts", false, false)]),
        (
            "a .cctingignore with a NUL byte",
            tree(root, &[(".cctingignore", b"generated/\n\0")], &[], &[]),
            vec![("generated/a.ts", false, false)],
        ),
        (
            "a .cctingignore not UTF-8",
            tree(root, &[(".cctingignore", b"generated/\n\xff")], &[], &[]),
            vec![("generated/a.ts", false, false)],
        ),
    ];
    for (label, files, probes) in rows {
        let ig = build_default_ignore_with(&NamesRuleFile(root.join("exclude")), &files, root);
        let project = ig.project_rules.as_ref().expect("project rules");
        for (path, ignored, in_project) in probes {
            assert_eq!(ig.ignores(path), ignored, "{label}: {path}");
            assert_eq!(project.ignores(path), in_project, "{label}: {path} in the project rules");
        }
    }
}
