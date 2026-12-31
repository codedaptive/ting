// codechi:test zut
use crate::discover::has_git_or_index_part;

#[test]
fn has_git_or_index_part_matches_whole_path_parts() {
    for (path, folder, expected) in [
        (".git/x", ".ccting", true),
        ("a/.git/b", ".ccting", true),
        (".ccting/ccting.db", ".idx", true),
        ("sub/.ccting-wsl/c.ts", ".idx", true),
        (".codegraph/ccting.db", ".idx", true),
        ("sub/.codegraph-wsl/c.ts", ".idx", true),
        (".idx/c.ts", ".idx", true),
        (".idx/c.ts", ".ccting", false),
        ("src/a.ts", ".idx", false),
        (".gitignore", ".idx", false),
        ("my.git/x", ".idx", false),
        (".cctingx/a", ".idx", false),
        (".codegraphx/a", ".idx", false),
    ] {
        assert_eq!(has_git_or_index_part(path, folder), expected, "path {path}, folder {folder}");
    }
}
