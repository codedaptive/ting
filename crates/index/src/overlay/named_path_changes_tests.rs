// codechi:test zut
use super::named_path_changes::named_path_changes;
use ::watcher::ChangeSet;

#[test]
fn named_paths_limit_changes_and_update_only_their_checkpoint_entries() {
    let paths = |list: &str| list.split_whitespace().map(String::from).collect::<Vec<_>>();
    for (case, named, previous, dirty, held, changed, removed, kept) in [
        ("exists", "a", "", "", "a", "a", "", ""),
        ("gone", "a", "", "", "", "", "a", ""),
        ("unnamed", "a", "b", "c", "a b c", "a", "", "b"),
        ("dirty", "a", "b", "a", "", "", "a", "a b"),
        ("clean", "a", "a b", "", "a", "a", "", "b"),
        ("repeats", "d c b a d c b a", "e e", "d d a", "b d", "b d", "a c", "a d e"),
    ] {
        let actual = named_path_changes(&paths(named), &paths(previous), &paths(dirty), &|path| {
            held.split_whitespace().any(|item| item == path)
        });
        let expected = ChangeSet {
            added: vec![],
            changed: paths(changed),
            removed: paths(removed),
            full_rescan: false,
        };
        assert_eq!(actual, (expected, paths(kept)), "{case}");
    }
}
